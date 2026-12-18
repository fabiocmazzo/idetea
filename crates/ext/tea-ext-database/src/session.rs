//! Um `idetea db-host` vivo: pedidos pela entrada dele, respostas como mensagens.

use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

use iced::futures::channel::mpsc::{UnboundedReceiver, unbounded};
use serde::Deserialize;
use serde_json::Value;

use crate::client::Problem;

/// O id do `connect`, o primeiro pedido de toda sessão.
pub const CONNECT: u64 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Column {
    pub name: String,
    #[serde(default, rename = "type")]
    pub kind: Option<String>,
}

pub type Row = Vec<Option<String>>;

/// Uma página de um resultado.
#[derive(Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Page {
    /// Só na primeira, e só se a instrução devolve linhas.
    pub columns: Option<Vec<Column>>,
    pub rows: Vec<Row>,
    pub more: bool,
    /// Células cortadas: linha, coluna e o tamanho inteiro.
    pub cut: Vec<(usize, usize, usize)>,
    pub affected: Option<u64>,
}

#[derive(Debug, Clone)]
pub enum Reply {
    Page(Arc<Page>),
    /// A resposta de qualquer outro pedido.
    Other(Arc<Value>),
    Failed(Problem),
}

#[derive(Debug, Clone)]
pub enum Event {
    Reply(u64, Reply),
    /// O processo terminou.
    Ended,
}

#[derive(Debug)]
pub struct Session {
    child: Option<Child>,
    stdin: Option<ChildStdin>,
    next: u64,
}

fn read(line: &str) -> Option<Event> {
    #[derive(Deserialize)]
    struct Head {
        id: u64,
        ok: bool,
        error: Option<String>,
        code: Option<String>,
        rows: Option<serde::de::IgnoredAny>,
    }
    let head: Head = serde_json::from_str(line).ok()?;
    let reply = if !head.ok {
        Reply::Failed(head.code.map_or_else(|| Problem::Raw(head.error.unwrap_or_default()), Problem::Code))
    } else if head.rows.is_some() {
        Reply::Page(Arc::new(serde_json::from_str(line).ok()?))
    } else {
        Reply::Other(Arc::new(serde_json::from_str(line).ok()?))
    };
    Some(Event::Reply(head.id, reply))
}

impl Session {
    /// Sobe o processo e manda o `connect`. As respostas chegam pelo canal, que fecha com ele.
    pub fn open(mut host: Command, connect: &Value) -> Result<(Self, UnboundedReceiver<Event>), Problem> {
        let failed = |e: std::io::Error| Problem::Host(e.to_string());
        tea_core::os::hide_console(&mut host);
        let mut child = host.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(failed)?;
        let (tx, rx) = unbounded();
        let stdout = child.stdout.take();
        let mut session = Self { stdin: child.stdin.take(), child: Some(child), next: CONNECT };
        std::thread::spawn(move || {
            // Uma linha que não dá para ler não é um erro do banco: segue com as outras.
            for line in stdout.into_iter().flat_map(|out| BufReader::new(out).lines()).map_while(Result::ok) {
                if let Some(event) = read(&line)
                    && tx.unbounded_send(event).is_err()
                {
                    return;
                }
            }
            let _ = tx.unbounded_send(Event::Ended);
        });
        session.send(connect.clone());
        Ok((session, rx))
    }

    /// Manda um pedido e devolve o `id` dele. Com o processo morto, quem conta é o [`Event::Ended`].
    pub fn send(&mut self, mut request: Value) -> u64 {
        let id = self.next;
        self.next += 1;
        request["id"] = id.into();
        if let Some(stdin) = &mut self.stdin {
            let _ = writeln!(stdin, "{request}").and_then(|()| stdin.flush());
        }
        id
    }

    /// Encerra sem esperar o banco.
    pub fn kill(&mut self) {
        if let Some(child) = &mut self.child {
            let _ = child.kill();
        }
    }
}

impl Drop for Session {
    /// Fechar a entrada faz o host cancelar o que roda no servidor e sair; matá-lo deixaria a consulta rodando lá.
    fn drop(&mut self) {
        drop(self.stdin.take());
        let Some(mut child) = self.child.take() else { return };
        std::thread::spawn(move || {
            let start = Instant::now();
            while start.elapsed() < Duration::from_secs(5) {
                if !matches!(child.try_wait(), Ok(None)) {
                    return;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            let _ = child.kill();
            let _ = child.wait();
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replies_are_read() {
        let page = read(r#"{"id":3,"ok":true,"rows":[["1",null]],"more":true,"columns":[{"name":"a","type":null}],"cut":[[0,1,70000]]}"#);
        let Some(Event::Reply(3, Reply::Page(p))) = page else { panic!("{page:?}") };
        assert_eq!((p.rows[0].clone(), p.more, p.cut[0].2, p.affected), (vec![Some("1".into()), None], true, 70000, None));
        assert!(matches!(read(r#"{"id":1,"ok":true,"version":"X"}"#), Some(Event::Reply(1, Reply::Other(_)))));
        let code = read(r#"{"id":2,"ok":false,"code":"cancelled","error":"cancelled"}"#);
        assert!(matches!(code, Some(Event::Reply(2, Reply::Failed(Problem::Code(c)))) if c == "cancelled"));
        assert!(read("lixo").is_none());
    }

    #[cfg(unix)]
    #[test]
    fn a_process_that_dies_says_so() {
        use iced::futures::StreamExt;
        let mut cmd = Command::new("/bin/sh");
        cmd.args(["-c", r#"read l; printf '{"id":1,"ok":true,"version":"X"}\n'"#]);
        let (_session, rx) = Session::open(cmd, &serde_json::json!({ "op": "connect" })).unwrap();
        let events: Vec<Event> = iced::futures::executor::block_on(rx.collect());
        assert!(matches!(events[..], [Event::Reply(1, _), Event::Ended]), "{events:?}");
    }
}
