//! PostgreSQL, pelo protocolo simples: as células chegam já como texto, do jeito que o `psql` mostra, para qualquer
//! tipo (o protocolo estendido manda binário, e cada tipo pediria um leitor aqui).
//!
//! As páginas saem do mesmo resultado, sem cursor nem `LIMIT`: enquanto ninguém pede mais, ninguém lê o socket, e o
//! servidor para de mandar.

use std::borrow::Cow;
use std::pin::pin;
use std::time::Duration;

use futures_util::StreamExt;
use serde_json::{Value, json};
use tokio::runtime::{Builder, Runtime};
use tokio_postgres::error::SqlState;
use tokio_postgres::{CancelToken, Client, Config, NoTls, SimpleQueryMessage};

use crate::{Connect, Control, Driver, Failure, Pager};

const TIMEOUT: Duration = Duration::from_secs(10);

pub(crate) struct Postgres {
    rt: Runtime,
    client: Client,
    cancel: CancelToken,
    read_only: bool,
}

fn fail(e: tokio_postgres::Error) -> Failure {
    let cancelled = e.code() == Some(&SqlState::QUERY_CANCELED);
    let message = match e.as_db_error() {
        Some(db) => {
            let mut m = format!("{} ({})", db.message(), db.code().code());
            for extra in [db.detail(), db.hint()].into_iter().flatten() {
                m.push('\n');
                m.push_str(extra);
            }
            m
        }
        None => match std::error::Error::source(&e) {
            Some(cause) => format!("{e}: {cause}"),
            None => e.to_string(),
        },
    };
    Failure { message, cancelled }
}

fn runtime() -> Result<Runtime, Failure> {
    Builder::new_current_thread().enable_all().build().map_err(|e| e.to_string().into())
}

impl Postgres {
    pub(crate) fn open(c: &Connect, control: &Control) -> Result<Self, Failure> {
        let host = c.host.as_deref().unwrap_or("localhost");
        if !matches!(host, "localhost" | "127.0.0.1" | "::1") {
            return Err("o protótipo ainda não tem TLS e só conecta nesta máquina".into());
        }
        let mut config = Config::new();
        config.host(host).port(c.port.unwrap_or(5432)).connect_timeout(TIMEOUT).application_name("idetea");
        config.user(c.user.as_deref().ok_or("falta o usuário")?);
        if let Some(p) = &c.password {
            config.password(p);
        }
        if let Some(d) = &c.database {
            config.dbname(d);
        }
        let rt = runtime()?;
        let client = rt.block_on(async {
            let (client, connection) = tokio::time::timeout(TIMEOUT, config.connect(NoTls))
                .await
                .map_err(|_| Failure::from("o servidor não respondeu em 10 s"))?
                .map_err(fail)?;
            tokio::spawn(connection);
            Ok::<_, Failure>(client)
        })?;
        let cancel = client.cancel_token();
        let token = cancel.clone();
        control.set_interrupt(move || {
            // Numa conexão à parte, como o protocolo pede.
            if let Ok(rt) = runtime() {
                let _ = rt.block_on(async { tokio::time::timeout(Duration::from_secs(2), token.cancel_query(NoTls)).await });
            }
        });
        Ok(Self { rt, client, cancel, read_only: c.read_only })
    }

    fn run(&self, sql: &str, pager: &mut Pager<'_>) -> Result<Option<u64>, Failure> {
        // O protocolo simples aceita várias instruções de uma vez; preparar antes recusa isso e dá nome e tipo das
        // colunas mesmo sem linhas.
        let st = self.rt.block_on(self.client.prepare(sql)).map_err(fail)?;
        if !st.params().is_empty() {
            return Err("a consulta tem parâmetros ($1); troque pelos valores".into());
        }
        if !st.columns().is_empty() {
            pager.columns(st.columns().iter().map(|c| json!({ "name": c.name(), "type": c.type_().name() })).collect());
        }
        let has_rows = !st.columns().is_empty();
        let mut stream = pin!(self.rt.block_on(self.client.simple_query_raw(sql)).map_err(fail)?);
        let mut affected = None;
        while let Some(message) = self.rt.block_on(stream.next()) {
            match message.map_err(fail)? {
                SimpleQueryMessage::Row(row) => {
                    if !pager.row((0..row.len()).map(|i| row.get(i).map(Cow::Borrowed))) {
                        // Sem cancelar, o servidor mandaria o resto antes de aceitar outro pedido.
                        self.rt.block_on(async {
                            let _ = tokio::time::timeout(Duration::from_secs(2), self.cancel.cancel_query(NoTls)).await;
                            while let Some(Ok(_)) = stream.next().await {}
                        });
                        return Ok(None);
                    }
                }
                SimpleQueryMessage::CommandComplete(n) if !has_rows => affected = Some(n),
                _ => {}
            }
        }
        Ok(affected)
    }

    fn list(&self, sql: &str, params: &[&(dyn tokio_postgres::types::ToSql + Sync)]) -> Result<Vec<tokio_postgres::Row>, Failure> {
        self.rt.block_on(self.client.query(sql, params)).map_err(fail)
    }
}

impl Driver for Postgres {
    fn version(&mut self) -> Result<String, Failure> {
        let rows = self.list("select current_setting('server_version')", &[])?;
        Ok(format!("PostgreSQL {}", rows[0].get::<_, String>(0)))
    }

    fn tables(&mut self) -> Result<Value, Failure> {
        let rows = self.list(
            "select n.nspname::text, c.relname::text, case c.relkind when 'v' then 'view' when 'm' then 'materialized view'
                    when 'f' then 'foreign table' else 'table' end
             from pg_class c join pg_namespace n on n.oid = c.relnamespace
             where c.relkind in ('r', 'p', 'v', 'm', 'f') and n.nspname <> 'information_schema' and n.nspname !~ '^pg_'
             order by 1, 2",
            &[],
        )?;
        Ok(rows
            .iter()
            .map(|r| json!({ "schema": r.get::<_, String>(0), "name": r.get::<_, String>(1), "kind": r.get::<_, String>(2) }))
            .collect())
    }

    fn columns(&mut self, schema: &str, table: &str) -> Result<Value, Failure> {
        let rows = self.list(
            "select a.attname::text, format_type(a.atttypid, a.atttypmod), not a.attnotnull, coalesce(a.attnum = any(i.indkey), false)
             from pg_attribute a join pg_class c on c.oid = a.attrelid join pg_namespace n on n.oid = c.relnamespace
             left join pg_index i on i.indrelid = c.oid and i.indisprimary
             where n.nspname = $1::text and c.relname = $2::text and a.attnum > 0 and not a.attisdropped
             order by a.attnum",
            &[&schema, &table],
        )?;
        Ok(rows
            .iter()
            .map(|r| {
                json!({
                    "name": r.get::<_, String>(0),
                    "type": r.get::<_, String>(1),
                    "nullable": r.get::<_, bool>(2),
                    "key": r.get::<_, bool>(3),
                })
            })
            .collect())
    }

    fn query(&mut self, sql: &str, pager: &mut Pager<'_>) -> Result<Option<u64>, Failure> {
        if !self.read_only {
            return self.run(sql, pager);
        }
        // Cada consulta na sua transação, sempre desfeita: um `SET` da consulta não vale para a seguinte.
        self.rt.block_on(self.client.batch_execute("begin read only")).map_err(fail)?;
        let result = self.run(sql, pager);
        let undo = self.rt.block_on(self.client.batch_execute("rollback")).map_err(fail);
        result.and_then(|n| undo.map(|()| n))
    }
}
