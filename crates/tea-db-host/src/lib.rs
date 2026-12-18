//! `idetea db-host` (RFC 0032): uma conexão de banco por processo, para um driver que trava não derrubar a IDE.
//!
//! Uma linha JSON por pedido (stdin) e por resposta (stdout), com o mesmo `id`. A senha vem no `connect`, nunca nos
//! argumentos do processo, que qualquer um vê no `ps`.
//!
//! | `op` | campos | resposta |
//! | --- | --- | --- |
//! | `connect` | `kind` (`sqlite`, `postgres`, `mysql`), `path` ou `host`/`port`/`user`/`password`/`database`, `tls` (`verify`, `unverified` ou `off`; padrão: `verify`), `ca`, `read_only` (padrão: sim), `idle_secs` (300) | `version` |
//! | `tables` | | `tables`: `schema`, `name`, `kind` |
//! | `columns` | `schema`, `table` | `columns`: `name`, `type`, `nullable`, `key` (faz parte da chave primária), `references` (`tabela.coluna`, se é chave estrangeira); `indexes`: `name`, `unique`, `columns` |
//! | `query` | `sql`, `page` (500) | `columns`, `rows`, `more`, `cut`, `affected` |
//! | `more` | `query` (o `id` dela) | a próxima página, que pode vir vazia |
//! | `close` | `query` | desiste do resto do resultado |
//! | `cancel` | `query` | interrompe; a consulta responde com `cancelled: true` |
//!
//! Cada célula é um texto ou `null`: um `bigint` ou um `numeric` não perde dígitos virando número de JSON. O resultado
//! fica aberto entre as páginas, e as linhas seguintes ficam no banco. Outro pedido com um resultado aberto o fecha, e
//! `idle_secs` sem pedir mais também: aberto, ele segura uma transação no servidor.
//!
//! Um erro tem `error` (a mensagem do banco) e, quando é do próprio host, `code`, que a IDE traduz ([`codes`]).
//! O fim do stdin (a IDE fechou) cancela o que estiver rodando e encerra.

pub mod codes;
mod mysql;
mod pager;
mod postgres;
mod sqlite;
mod tls;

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
    #[serde(default)]
    tls: tls::Mode,
    /// Certificados a mais em que confiar (PEM), para um servidor com uma autoridade própria.
    ca: Option<std::path::PathBuf>,
    #[serde(default = "yes")]
    read_only: bool,
    idle_secs: Option<u64>,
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
    code: Option<&'static str>,
}

impl Failure {
    /// Um erro do host, por um dos [`codes`].
    pub(crate) fn code(code: &'static str) -> Self {
        Self { message: code.into(), code: Some(code) }
    }

    /// Um erro do banco ou do driver, na língua dele.
    pub(crate) fn raw(message: impl Into<String>) -> Self {
        Self { message: message.into(), code: None }
    }

    pub(crate) fn cancelled() -> Self {
        Self::code(codes::CANCELLED)
    }
}

/// O que cada banco sabe fazer.
pub(crate) trait Driver {
    fn version(&mut self) -> Result<String, Failure>;
    fn tables(&mut self) -> Result<Value, Failure>;
    /// `{ "columns": […], "indexes": […] }`.
    fn columns(&mut self, schema: &str, table: &str) -> Result<Value, Failure>;
    /// Roda uma instrução só e entrega as linhas ao `pager` até acabarem ou ele não querer mais. Devolve quantas
    /// linhas mudaram, se a instrução muda linhas.
    fn query(&mut self, sql: &str, pager: &mut Pager<'_>) -> Result<Option<u64>, Failure>;
    /// A conexão caiu? Perguntado só depois de um erro.
    fn lost(&mut self) -> bool {
        false
    }
}

/// Um erro que veio de a conexão ter caído vira um código: a IDE conecta de novo, em vez de repetir o erro para sempre.
fn check_lost<T>(d: &mut dyn Driver, result: Result<T, Failure>) -> Result<T, Failure> {
    result.map_err(|e| if e.code.is_none() && d.lost() { Failure::code(codes::LOST) } else { e })
}

fn connect(c: &Connect, control: &Control) -> Result<Box<dyn Driver>, Failure> {
    match c.kind.as_str() {
        "sqlite" => Ok(Box::new(sqlite::Sqlite::open(c, control)?)),
        "postgres" => Ok(Box::new(postgres::Postgres::open(c, control)?)),
        "mysql" => Ok(Box::new(mysql::Mysql::open(c, control)?)),
        _ => Err(Failure::code(codes::UNKNOWN_KIND)),
    }
}

fn work(rx: &mpsc::Receiver<Request>, control: &Control) {
    let mut driver: Option<Box<dyn Driver>> = None;
    let mut next = None;
    let mut idle = Duration::from_secs(300);
    while let Some(Request { id, op }) = next.take().or_else(|| rx.recv().ok()) {
        let done = match (op, driver.as_mut()) {
            (Op::Connect(c), _) => {
                // A conexão anterior fecha antes: um processo tem uma só.
                driver = None;
                idle = c.idle_secs.map_or(idle, Duration::from_secs);
                connect(&c, control).and_then(|mut d| {
                    let version = d.version()?;
                    driver = Some(d);
                    Ok(json!({ "version": version }))
                })
            }
            (Op::More { .. } | Op::Close { .. }, _) => Err(Failure::code(codes::CLOSED)),
            (Op::Cancel { .. }, _) => continue,
            (_, None) => Err(Failure::code(codes::NO_CONNECTION)),
            (Op::Tables, Some(d)) => {
                let tables = d.tables().map(|t| json!({ "tables": t }));
                check_lost(d.as_mut(), tables)
            }
            (Op::Columns { schema, table }, Some(d)) => {
                let columns = d.columns(&schema, &table);
                check_lost(d.as_mut(), columns)
            }
            (Op::Query { sql, page }, Some(d)) => {
                let mut pager = Pager::new(id, page.unwrap_or(500), idle, rx, control);
                let result = if control.start(id) {
                    let result = d.query(&sql, &mut pager);
                    check_lost(d.as_mut(), result)
                } else {
                    Err(Failure::cancelled())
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
    // Só falha se já houver um provedor, e aí ele serve.
    let _ = tls::provider().install_default();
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
            Err(_) => send(0, Err(Failure::code(codes::BAD_REQUEST))),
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
