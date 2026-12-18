//! MySQL e MariaDB, pelo protocolo de texto, que já entrega as células como o cliente `mysql` mostra.

use std::borrow::Cow;
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr};
use std::time::Duration;

use mysql::consts::{ColumnFlags, ColumnType};
use mysql::prelude::Queryable;
use mysql::{Conn, DriverError, Opts, OptsBuilder, Row, SslOpts};
use serde_json::{Value, json};

use crate::sqlite::hex;
use crate::{Connect, Control, Driver, Failure, Pager, codes, tls};

const TIMEOUT: Duration = Duration::from_secs(5);
/// O conjunto de caracteres "binary".
const BINARY: u16 = 63;
const INTERRUPTED: u16 = 1317;
/// "Esta instrução não pode ser preparada".
const NOT_PREPARABLE: u16 = 1295;

pub(crate) struct Mysql {
    conn: Conn,
    kill: Opts,
    read_only: bool,
}

fn fail(e: mysql::Error) -> Failure {
    match e {
        mysql::Error::MySqlError(e) if e.code == INTERRUPTED => Failure::cancelled(),
        mysql::Error::MySqlError(e) => Failure::raw(format!("{} ({})", e.message, e.code)),
        mysql::Error::DriverError(DriverError::TlsNotSupported) => Failure::code(codes::NO_TLS),
        mysql::Error::DriverError(DriverError::ConnectTimeout) => Failure::code(codes::TIMEOUT),
        // Sem o `DriverError { … }` em volta.
        mysql::Error::DriverError(e) => Failure::raw(e.to_string()),
        e => {
            // O erro do certificado vem embrulhado de jeitos diferentes conforme a etapa em que aparece.
            let text = e.to_string();
            if text.contains("invalid peer certificate") { Failure::code(codes::CERTIFICATE) } else { Failure::raw(text) }
        }
    }
}

fn kill(opts: &Opts, id: u32) {
    if let Ok(mut other) = Conn::new(opts.clone()) {
        let _ = other.query_drop(format!("kill query {id}"));
    }
}

/// Conecta, e devolve as opções que deram certo, para o cancelamento ir pelo mesmo caminho.
///
/// O driver desiste no primeiro endereço que recusa, mesmo com outros no mesmo nome: `localhost` costuma ser `::1` e
/// `127.0.0.1`, e um servidor em contêiner só atende no segundo. Pedir uma família de endereço o faz tentar os dela.
fn connect(opts: OptsBuilder) -> Result<(Conn, Opts), mysql::Error> {
    let first = Opts::from(opts.clone());
    let result = Conn::new(first.clone()).map(|c| (c, first));
    if !matches!(result, Err(mysql::Error::DriverError(DriverError::CouldNotConnect(_) | DriverError::ConnectTimeout))) {
        return result;
    }
    for family in [SocketAddr::from((Ipv4Addr::UNSPECIFIED, 0)), SocketAddr::from((Ipv6Addr::UNSPECIFIED, 0))] {
        let other = Opts::from(opts.clone().bind_address(Some(family)));
        match Conn::new(other.clone()) {
            Err(mysql::Error::DriverError(DriverError::CouldNotConnect(_) | DriverError::ConnectTimeout)) => {}
            Err(mysql::Error::IoError(_)) => {}
            // Conectou, ou chegou ao servidor e ele recusou (senha, certificado): é a resposta que vale.
            done => return done.map(|c| (c, other)),
        }
    }
    result
}

impl Mysql {
    pub(crate) fn open(c: &Connect, control: &Control) -> Result<Self, Failure> {
        tls::check_ca(c)?;
        let host = c.host.as_deref().unwrap_or("localhost");
        let mut opts = OptsBuilder::new()
            .user(Some(c.user.as_deref().filter(|u| !u.is_empty()).ok_or(Failure::code(codes::NO_USER))?))
            .pass(c.password.as_deref())
            .db_name(c.database.as_deref().filter(|d| !d.is_empty()))
            .tcp_connect_timeout(Some(TIMEOUT))
            .prefer_socket(false)
            .stmt_cache_size(0);
        opts = if host.starts_with('/') {
            opts.socket(Some(host))
        } else {
            opts.ip_or_hostname(Some(host)).tcp_port(c.port.unwrap_or(3306))
        };
        if c.tls != tls::Mode::Off {
            opts = opts.ssl_opts(
                SslOpts::default()
                    .with_root_cert_path(c.ca.clone())
                    .with_danger_accept_invalid_certs(c.tls == tls::Mode::Unverified),
            );
        }
        let (conn, kill_opts) = connect(opts).map_err(fail)?;
        let id = conn.connection_id();
        control.set_interrupt({
            let opts = kill_opts.clone();
            move || kill(&opts, id)
        });
        Ok(Self { conn, kill: kill_opts, read_only: c.read_only })
    }

    fn run(&mut self, sql: &str, pager: &mut Pager<'_>) -> Result<Option<u64>, Failure> {
        // O protocolo de texto aceita várias instruções de uma vez; preparar antes recusa isso.
        match self.conn.prep(sql) {
            Ok(st) => {
                let params = st.num_params();
                self.conn.close(st).map_err(fail)?;
                if params > 0 {
                    return Err(Failure::code(codes::PARAMS));
                }
            }
            // Com escrita, vale rodar assim mesmo (`use`, `lock tables`).
            Err(mysql::Error::MySqlError(e)) if e.code == NOT_PREPARABLE && !self.read_only => {}
            Err(e) => return Err(fail(e)),
        }
        let id = self.conn.connection_id();
        let mut result = self.conn.query_iter(sql).map_err(fail)?;
        let binary: Vec<bool> = {
            let columns = result.columns();
            let columns = columns.as_ref();
            if !columns.is_empty() {
                let shown = columns.iter().map(|c| json!({ "name": c.name_str(), "type": type_name(c) }));
                pager.columns(shown.collect());
            }
            columns.iter().map(|c| c.character_set() == BINARY && is_bytes(c.column_type())).collect()
        };
        if binary.is_empty() {
            return Ok(Some(result.affected_rows()));
        }
        // Só o primeiro resultado: um `call` pode trazer outros, que são descartados.
        for row in result.by_ref() {
            let row: Row = row.map_err(fail)?;
            let cells = (0..row.len()).map(|i| match row.as_ref(i) {
                Some(mysql::Value::Bytes(b)) if binary[i] => Some(Cow::Owned(hex(b))),
                Some(mysql::Value::Bytes(b)) => Some(String::from_utf8_lossy(b)),
                _ => None,
            });
            if !pager.row(cells) {
                // Largar o resultado lê o resto dele; interrompido antes, o resto é pouco.
                kill(&self.kill, id);
                return Ok(None);
            }
        }
        Ok(None)
    }
}

fn is_bytes(t: ColumnType) -> bool {
    use ColumnType::*;
    matches!(
        t,
        MYSQL_TYPE_STRING
            | MYSQL_TYPE_VAR_STRING
            | MYSQL_TYPE_VARCHAR
            | MYSQL_TYPE_BLOB
            | MYSQL_TYPE_TINY_BLOB
            | MYSQL_TYPE_MEDIUM_BLOB
            | MYSQL_TYPE_LONG_BLOB
            | MYSQL_TYPE_GEOMETRY
            | MYSQL_TYPE_BIT
    )
}

fn type_name(c: &mysql::Column) -> String {
    use ColumnType::*;
    let binary = c.character_set() == BINARY;
    let name = match c.column_type() {
        MYSQL_TYPE_TINY => "tinyint",
        MYSQL_TYPE_SHORT => "smallint",
        MYSQL_TYPE_INT24 => "mediumint",
        MYSQL_TYPE_LONG => "int",
        MYSQL_TYPE_LONGLONG => "bigint",
        MYSQL_TYPE_DECIMAL | MYSQL_TYPE_NEWDECIMAL => "decimal",
        MYSQL_TYPE_VAR_STRING | MYSQL_TYPE_VARCHAR => if binary { "varbinary" } else { "varchar" },
        MYSQL_TYPE_STRING => if binary { "binary" } else { "char" },
        t if is_bytes(t) && t != MYSQL_TYPE_BIT && t != MYSQL_TYPE_GEOMETRY => if binary { "blob" } else { "text" },
        // `MYSQL_TYPE_DATETIME2` → `datetime`.
        t => return format!("{t:?}").trim_start_matches("MYSQL_TYPE_").trim_end_matches('2').to_lowercase(),
    };
    if c.flags().contains(ColumnFlags::UNSIGNED_FLAG) && !is_bytes(c.column_type()) { format!("{name} unsigned") } else { name.into() }
}

impl Driver for Mysql {
    fn lost(&mut self) -> bool {
        self.conn.ping().is_err()
    }

    fn version(&mut self) -> Result<String, Failure> {
        let v: Option<String> = self.conn.query_first("select version()").map_err(fail)?;
        let v = v.unwrap_or_default();
        Ok(if v.contains("MariaDB") { format!("MariaDB {v}") } else { format!("MySQL {v}") })
    }

    fn tables(&mut self) -> Result<Value, Failure> {
        // `convert`: no MySQL 8, as colunas do `information_schema` podem vir como binárias.
        let rows: Vec<(String, String, String)> = self
            .conn
            .query(
                "select convert(table_schema using utf8mb4), convert(table_name using utf8mb4),
                        if(table_type like '%VIEW', 'view', 'table')
                 from information_schema.tables
                 where table_schema not in ('mysql', 'information_schema', 'performance_schema', 'sys') order by 1, 2",
            )
            .map_err(fail)?;
        Ok(rows.into_iter().map(|(s, n, k)| json!({ "schema": s, "name": n, "kind": k })).collect())
    }

    fn columns(&mut self, schema: &str, table: &str) -> Result<Value, Failure> {
        let rows: Vec<(String, String, bool, bool, Option<String>)> = self
            .conn
            .exec(
                "select convert(column_name using utf8mb4), convert(column_type using utf8mb4), is_nullable = 'YES',
                        column_key = 'PRI',
                        (select convert(concat(k.referenced_table_name, '.', k.referenced_column_name) using utf8mb4)
                         from information_schema.key_column_usage k
                         where k.table_schema = c.table_schema and k.table_name = c.table_name
                           and k.column_name = c.column_name and k.referenced_table_name is not null limit 1)
                 from information_schema.columns c where table_schema = ? and table_name = ? order by ordinal_position",
                (schema, table),
            )
            .map_err(fail)?;
        let columns: Vec<Value> = rows
            .into_iter()
            .map(|(n, t, u, k, r)| json!({ "name": n, "type": t, "nullable": u, "key": k, "references": r }))
            .collect();
        // Uma expressão indexada não tem nome de coluna.
        let rows: Vec<(String, bool, String)> = self
            .conn
            .exec(
                "select convert(index_name using utf8mb4), non_unique = 0, convert(coalesce(column_name, '…') using utf8mb4)
                 from information_schema.statistics where table_schema = ? and table_name = ? order by index_name, seq_in_index",
                (schema, table),
            )
            .map_err(fail)?;
        let mut indexes: Vec<(String, bool, Vec<String>)> = Vec::new();
        for (name, unique, column) in rows {
            match indexes.last_mut() {
                Some(last) if last.0 == name => last.2.push(column),
                _ => indexes.push((name, unique, vec![column])),
            }
        }
        let indexes: Vec<Value> = indexes.into_iter().map(|(n, u, c)| json!({ "name": n, "unique": u, "columns": c })).collect();
        Ok(json!({ "columns": columns, "indexes": indexes }))
    }

    fn query(&mut self, sql: &str, pager: &mut Pager<'_>) -> Result<Option<u64>, Failure> {
        if !self.read_only {
            return self.run(sql, pager);
        }
        // As duas coisas: a transação, para desfazer, e a sessão, para o caso de a consulta terminar a transação.
        // A sessão volta a cada consulta, porque um `set` da anterior pode tê-la mudado.
        self.conn.query_drop("set session transaction read only").map_err(fail)?;
        self.conn.query_drop("start transaction read only").map_err(fail)?;
        let result = self.run(sql, pager);
        let undo = self.conn.query_drop("rollback").map_err(fail);
        result.and_then(|n| undo.map(|()| n))
    }
}
