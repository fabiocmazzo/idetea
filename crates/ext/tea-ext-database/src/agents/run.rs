//! Roda o pedido de um agente, do começo ao fim, num processo só dele. Fora da thread da interface.

use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use iced::futures::channel::mpsc::UnboundedReceiver;
use serde::Deserialize;
use serde_json::{Value, json};
use tea_db_host::codes;

use super::{Answer, Ask, FAILED};
use crate::client::Problem;
use crate::connection::{Connection, Kind};
use crate::results::{Format, is_numeric, unique_names};
use crate::session::{Event, Page, Reply, Session};
use crate::tree::Table;

/// Quanto texto vai para o agente, no máximo.
const MAX_BYTES: usize = 8 * 1024 * 1024;
/// Para conectar e ler o schema.
const SCHEMA_TIME: Duration = Duration::from_secs(60);

/// Por que parou.
enum Stop {
    Problem(Problem),
    /// Uma explicação já escrita.
    Said(String),
}

impl From<Problem> for Stop {
    fn from(p: Problem) -> Self {
        Stop::Problem(p)
    }
}

struct Talk {
    session: Session,
    events: UnboundedReceiver<Event>,
    cancel: Arc<AtomicBool>,
    end: Instant,
    limit: Duration,
}

impl Talk {
    /// A resposta do pedido `id`. Parar no meio solta a sessão, e o host cancela o que roda no servidor.
    fn wait(&mut self, id: u64) -> Result<Reply, Stop> {
        loop {
            match self.events.try_recv() {
                Ok(Event::Reply(i, Reply::Failed(p))) if i == id => return Err(p.into()),
                Ok(Event::Reply(i, reply)) if i == id => return Ok(reply),
                Ok(Event::Reply(..)) => {}
                Ok(Event::Ended) => return Err(Problem::Host(String::new()).into()),
                Err(_) => {
                    if self.cancel.load(Ordering::Relaxed) {
                        return Err(Problem::Code(codes::CANCELLED.into()).into());
                    }
                    if Instant::now() >= self.end {
                        return Err(Stop::Said(fl!("database-agent-too-long", seconds = self.limit.as_secs())));
                    }
                    std::thread::sleep(Duration::from_millis(5));
                }
            }
        }
    }

    fn ask(&mut self, request: Value) -> Result<Reply, Stop> {
        let id = self.session.send(request);
        self.wait(id)
    }

    fn value(&mut self, request: Value) -> Result<Arc<Value>, Stop> {
        match self.ask(request)? {
            Reply::Other(v) => Ok(v),
            _ => Err(Problem::Host("json".into()).into()),
        }
    }

    fn page(&mut self, request: Value) -> Result<(u64, Arc<Page>), Stop> {
        let id = self.session.send(request);
        match self.wait(id)? {
            Reply::Page(p) => Ok((id, p)),
            _ => Err(Problem::Host("json".into()).into()),
        }
    }

    fn query(&mut self, sql: &str, limit: usize, format: Format) -> Result<Answer, Stop> {
        let (query, mut page) = self.page(json!({ "op": "query", "sql": sql, "page": limit }))?;
        let names = page.columns.as_deref().map(unique_names);
        let Some(names) = names else { return Ok(Answer { affected: page.affected, ..Answer::default() }) };
        let numeric: Vec<bool> = page.columns.iter().flatten().map(|c| c.kind.as_deref().is_some_and(is_numeric)).collect();
        let mut out = Answer { affected: page.affected, ..Answer::default() };
        format.header(&names, &mut out.text);
        let mut rows = 0;
        loop {
            out.cut += page.cut.len();
            for row in &page.rows {
                if rows == limit || out.text.len() >= MAX_BYTES {
                    out.more = true;
                    break;
                }
                format.line(&names, &numeric, row, &mut out.text);
                rows += 1;
            }
            out.more |= page.more;
            if !page.more || rows >= limit || out.text.len() >= MAX_BYTES {
                break;
            }
            out.more = false;
            // Uma página fecha antes do limite quando as linhas são grandes.
            page = self.page(json!({ "op": "more", "query": query }))?.1;
        }
        out.rows = Some(rows);
        Ok(out)
    }

    fn schema(&mut self, table: Option<&str>) -> Result<Answer, Stop> {
        let answer = self.value(json!({ "op": "tables" }))?;
        let tables = Vec::<Table>::deserialize(&answer["tables"]).map_err(|_| Problem::Host("json".into()))?;
        let Some(wanted) = table else {
            let text = tables.iter().map(|t| format!("{}\n", json!({ "schema": t.schema, "name": t.name, "kind": t.kind }))).collect::<String>();
            return Ok(Answer::text(text));
        };
        let full = |t: &Table| format!("{}.{}", t.schema, t.name);
        let exact: Vec<&Table> = tables.iter().filter(|t| t.name == wanted || full(t) == wanted).collect();
        let found = if exact.is_empty() {
            tables.iter().filter(|t| t.name.eq_ignore_ascii_case(wanted) || full(t).eq_ignore_ascii_case(wanted)).collect()
        } else {
            exact
        };
        let t = match found[..] {
            [t] => t,
            [] => return Err(Stop::Said(fl!("database-agent-no-table", table = wanted.to_string()))),
            _ => return Err(Stop::Said(fl!("database-agent-many-tables", tables = found.iter().map(|t| full(t)).collect::<Vec<_>>().join(", ")))),
        };
        let v = self.value(json!({ "op": "columns", "schema": t.schema, "table": t.name }))?;
        let all = json!({ "schema": t.schema, "table": t.name, "columns": v["columns"], "indexes": v["indexes"] });
        Ok(Answer::text(format!("{all}\n")))
    }
}

#[derive(Debug, Clone)]
pub struct Done {
    pub answer: Answer,
    pub cancelled: bool,
    /// Nem conectou: uma senha digitada pode estar errada.
    pub connected: bool,
}

/// `c` já vem em somente leitura, a não ser que a pessoa tenha aprovado uma escrita.
pub fn run(host: Result<Command, Problem>, c: &Connection, password: Result<Option<crate::secret::Secret>, Problem>, ask: &Ask, cancel: Arc<AtomicBool>) -> Done {
    let limit = if let Ask::Query { max_time, .. } = ask { Duration::from_secs((*max_time).clamp(1, 3600)) } else { SCHEMA_TIME };
    let mut connected = false;
    let go = || -> Result<Answer, Stop> {
        let (session, events) = Session::open(host?, &c.request(password?.as_ref()))?;
        let mut talk = Talk { session, events, cancel, end: Instant::now() + limit, limit };
        talk.wait(crate::session::CONNECT)?;
        connected = true;
        match ask {
            Ask::Schema { table, .. } => talk.schema(table.as_deref()),
            Ask::Query { sql, limit, output, .. } => talk.query(sql, (*limit).clamp(1, super::cli::MAX_LIMIT), *output),
            Ask::List | Ask::Add { .. } => Ok(Answer::default()),
        }
    };
    let result = go();
    let cancelled = matches!(&result, Err(Stop::Problem(Problem::Code(code))) if code == codes::CANCELLED);
    let answer = match result {
        Ok(a) => a,
        Err(_) if cancelled => Answer::error(super::REFUSED, fl!("database-agent-cancelled")),
        Err(Stop::Said(s)) => Answer::error(FAILED, s),
        Err(Stop::Problem(p)) => Answer::error(FAILED, crate::problem_text(&p)),
    };
    Done { answer, cancelled, connected: connected || c.kind == Kind::Sqlite }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    /// Um host de mentira, que dá a cada pedido a resposta da vez.
    fn fake(answers: &[&str]) -> Result<Command, Problem> {
        let mut script = r#"read l; printf '{"id":1,"ok":true,"version":"X"}\n'; "#.to_string();
        for a in answers {
            script.push_str(&format!("read l; printf '%s\\n' '{a}'; "));
        }
        let mut cmd = Command::new("/bin/sh");
        cmd.args(["-c", &(script + "cat >/dev/null")]);
        Ok(cmd)
    }

    fn query(limit: usize, max_time: u64) -> Ask {
        Ask::Query { connection: "dev".into(), sql: "select 1".into(), write: false, limit, output: Format::Jsonl, max_time }
    }

    fn go(answers: &[&str], ask: &Ask) -> Answer {
        run(fake(answers), &Connection::default(), Ok(None), ask, Arc::default()).answer
    }

    const FIRST: &str = r#"{"id":2,"ok":true,"columns":[{"name":"n","type":"int4"}],"rows":[["1"],["2"]],"more":true}"#;

    #[test]
    fn rows_stop_at_the_limit() {
        let a = go(&[FIRST], &query(2, 5));
        assert_eq!((a.text.as_str(), a.rows, a.more, a.code), ("{\"n\":1}\n{\"n\":2}\n", Some(2), true, None));
        // A página veio menor que o limite: pede o resto.
        let rest = r#"{"id":3,"ok":true,"rows":[["3"],["4"]],"more":false}"#;
        let a = go(&[FIRST, rest], &query(3, 5));
        assert_eq!((a.rows, a.more), (Some(3), true));
        let a = go(&[FIRST, rest], &query(9, 5));
        assert_eq!((a.rows, a.more), (Some(4), false));
    }

    #[test]
    fn errors_time_and_cancelling() {
        let a = go(&[r#"{"id":2,"ok":false,"error":"não existe"}"#], &query(1, 5));
        assert_eq!((a.code.as_deref(), a.error.as_str()), (Some(FAILED), "não existe"));
        let a = go(&[], &query(1, 1));
        assert_eq!(a.error, "A consulta passou de 1 s e foi cancelada.");
        let done = run(fake(&[]), &Connection::default(), Ok(None), &query(1, 60), Arc::new(AtomicBool::new(true)));
        assert!(done.cancelled && done.answer.code.as_deref() == Some(super::super::REFUSED));
    }

    #[test]
    fn a_table_is_found_by_name() {
        let tables = r#"{"id":2,"ok":true,"tables":[{"schema":"public","name":"loja","kind":"table"},{"schema":"velho","name":"loja","kind":"table"}]}"#;
        let columns = r#"{"id":3,"ok":true,"columns":[],"indexes":[]}"#;
        let ask = |table: &str| Ask::Schema { connection: "dev".into(), table: Some(table.into()) };
        assert_eq!(go(&[tables, columns], &ask("public.LOJA")).text, "{\"columns\":[],\"indexes\":[],\"schema\":\"public\",\"table\":\"loja\"}\n");
        assert!(go(&[tables], &ask("loja")).error.contains("public.loja, velho.loja"));
        assert!(go(&[tables], &ask("nada")).code.is_some());
        let all = go(&[tables], &Ask::Schema { connection: "dev".into(), table: None });
        assert_eq!(all.text.lines().count(), 2);
    }
}
