//! `idetea db-host` (RFC 0032): uma conexão de banco por processo, para um driver que trava não derrubar a IDE.
//!
//! Protótipo, para testar o protocolo, as páginas, o cancelamento e a memória. A IDE ainda não o usa, e ele só fala
//! com PostgreSQL nesta máquina, porque ainda não tem TLS.
//!
//! Uma linha JSON por pedido (stdin) e por resposta (stdout), com o mesmo `id`. A senha vem no `connect`, nunca nos
//! argumentos do processo, que qualquer um vê no `ps`.
//!
//! | `op` | campos | resposta |
//! | --- | --- | --- |
//! | `connect` | `kind`, `path` ou `host`/`port`/`user`/`password`/`database`, `read_only` (padrão: sim) | `version` |
//! | `tables` | | `tables`: `schema`, `name`, `kind` |
//! | `columns` | `schema`, `table` | `columns`: `name`, `type`, `nullable`, `key` |
//! | `query` | `sql`, `page` (500) | `columns`, `rows`, `more`, `cut`, `affected` |
//! | `more` | `query` (o `id` dela) | a próxima página, que pode vir vazia |
//! | `close` | `query` | desiste do resto do resultado |
//! | `cancel` | `query` | interrompe; a consulta responde com `cancelled: true` |
//!
//! Cada célula é um texto ou `null`: um `bigint` ou um `numeric` não perde dígitos virando número de JSON. O resultado
//! fica aberto entre as páginas, e as linhas seguintes ficam no banco. Outro pedido com um resultado aberto o fecha.
//! O fim do stdin (a IDE fechou) cancela o que estiver rodando e encerra.

mod pager;
mod postgres;
mod sqlite;

use std::io::BufRead;
use std::sync::mpsc;
use std::time::Duration;

use serde::Deserialize;
use serde_json::{Value, json};

pub(crate) use pager::{Control, Pager, send};

#[derive(Debug, Deserialize)]
pub(crate) struct Request {
    id: u64,
    #[serde(flatten)]
    op: Op,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "op", rename_all = "lowercase")]
enum Op {
    Connect(Connect),
    Tables,
    Columns { schema: String, table: String },
    Query { sql: String, page: Option<usize> },
    More { query: u64 },
    Close { query: u64 },
    Cancel { query: u64 },
}

#[derive(Deserialize)]
pub(crate) struct Connect {
    kind: String,
    path: Option<String>,
    host: Option<String>,
    port: Option<u16>,
    user: Option<String>,
    password: Option<String>,
    database: Option<String>,
    #[serde(default = "yes")]
    read_only: bool,
}

/// Sem a senha, para ela nunca sair num log.
impl std::fmt::Debug for Connect {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Connect").field("kind", &self.kind).field("read_only", &self.read_only).finish_non_exhaustive()
    }
}

fn yes() -> bool {
    true
}

#[derive(Debug)]
pub(crate) struct Failure {
    message: String,
    cancelled: bool,
}

impl<T: Into<String>> From<T> for Failure {
    fn from(message: T) -> Self {
        Self { message: message.into(), cancelled: false }
    }
}

/// O que cada banco sabe fazer.
pub(crate) trait Driver {
    fn version(&mut self) -> Result<String, Failure>;
    fn tables(&mut self) -> Result<Value, Failure>;
    fn columns(&mut self, schema: &str, table: &str) -> Result<Value, Failure>;
    /// Roda uma instrução só e entrega as linhas ao `pager` até acabarem ou ele não querer mais. Devolve quantas
    /// linhas mudaram, se a instrução muda linhas.
    fn query(&mut self, sql: &str, pager: &mut Pager<'_>) -> Result<Option<u64>, Failure>;
}

fn connect(c: &Connect, control: &Control) -> Result<Box<dyn Driver>, Failure> {
    match c.kind.as_str() {
        "sqlite" => Ok(Box::new(sqlite::Sqlite::open(c, control)?)),
        "postgres" => Ok(Box::new(postgres::Postgres::open(c, control)?)),
        other => Err(format!("banco desconhecido: \"{other}\"").into()),
    }
}

fn work(rx: &mpsc::Receiver<Request>, control: &Control) {
    let mut driver: Option<Box<dyn Driver>> = None;
    let mut next = None;
    while let Some(Request { id, op }) = next.take().or_else(|| rx.recv().ok()) {
        let done = match (op, driver.as_mut()) {
            (Op::Connect(c), _) => {
                // A conexão anterior fecha antes: um processo tem uma só.
                driver = None;
                connect(&c, control).and_then(|mut d| {
                    let version = d.version()?;
                    driver = Some(d);
                    Ok(json!({ "version": version }))
                })
            }
            (Op::More { .. } | Op::Close { .. }, _) => Err("esse resultado já fechou".into()),
            (Op::Cancel { .. }, _) => continue,
            (_, None) => Err("sem conexão".into()),
            (Op::Tables, Some(d)) => d.tables().map(|t| json!({ "tables": t })),
            (Op::Columns { schema, table }, Some(d)) => d.columns(&schema, &table).map(|c| json!({ "columns": c })),
            (Op::Query { sql, page }, Some(d)) => {
                let mut pager = Pager::new(id, page.unwrap_or(500), rx, control);
                let result = if control.start(id) {
                    d.query(&sql, &mut pager)
                } else {
                    Err(Failure { message: "cancelada antes de começar".into(), cancelled: true })
                };
                control.stop();
                next = pager.finish(result);
                continue;
            }
        };
        send(id, done);
    }
}

/// Atende os pedidos do stdin até ele fechar.
pub fn run() -> i32 {
    let (tx, rx) = mpsc::channel();
    let control = Control::default();
    let worker = std::thread::spawn({
        let control = control.clone();
        move || work(&rx, &control)
    });
    for line in std::io::stdin().lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        match serde_json::from_str::<Request>(&line) {
            // Aqui, e não na fila: quem atende a fila está ocupado com a consulta.
            Ok(Request { id, op: Op::Cancel { query } }) => {
                control.cancel(query);
                send(id, Ok(json!({})));
            }
            Ok(request) => {
                if tx.send(request).is_err() {
                    return 1;
                }
            }
            // Sem repetir a linha: ela pode ter a senha.
            Err(e) => send(0, Err(format!("pedido inválido (coluna {})", e.column()).into())),
        }
    }
    drop(tx);
    control.shut_down();
    // O cancelamento leva a thread ao fim; um driver que não obedece não segura o processo.
    for _ in 0..60 {
        if worker.is_finished() {
            return 0;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    1
}
