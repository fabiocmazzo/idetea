use std::borrow::Cow;

use rusqlite::types::ValueRef;
use rusqlite::{Connection, ErrorCode, OpenFlags};
use serde_json::{Value, json};

use crate::{codes, Connect, Control, Driver, Failure, Pager};

pub(crate) struct Sqlite(Connection);

fn fail(e: rusqlite::Error) -> Failure {
    if e.sqlite_error_code() == Some(ErrorCode::OperationInterrupted) {
        return Failure::cancelled();
    }
    Failure::raw(e.to_string())
}

impl Sqlite {
    pub(crate) fn open(c: &Connect, control: &Control) -> Result<Self, Failure> {
        let path = c.path.as_deref().filter(|p| !p.is_empty()).ok_or(Failure::code(codes::NO_PATH))?;
        // Sem CREATE: um caminho errado é um erro, não um banco novo e vazio. Sem URI: um `?mode=` não muda o acesso.
        let access = if c.read_only { OpenFlags::SQLITE_OPEN_READ_ONLY } else { OpenFlags::SQLITE_OPEN_READ_WRITE };
        let db = Connection::open_with_flags(path, access | OpenFlags::SQLITE_OPEN_NO_MUTEX).map_err(fail)?;
        let handle = db.get_interrupt_handle();
        control.set_interrupt(move || handle.interrupt());
        Ok(Self(db))
    }
}

impl Driver for Sqlite {
    fn version(&mut self) -> Result<String, Failure> {
        // Lê o arquivo também: abrir não confere se ele é um banco.
        self.0.query_row("select count(*) from sqlite_schema", [], |_| Ok(())).map_err(fail)?;
        Ok(format!("SQLite {}", rusqlite::version()))
    }

    fn tables(&mut self) -> Result<Value, Failure> {
        let mut st = self
            .0
            .prepare("select schema, name, type from pragma_table_list where name not like 'sqlite\\_%' escape '\\' order by 1, 2")
            .map_err(fail)?;
        let rows = st
            .query_map([], |r| {
                Ok(json!({ "schema": r.get::<_, String>(0)?, "name": r.get::<_, String>(1)?, "kind": r.get::<_, String>(2)? }))
            })
            .map_err(fail)?;
        rows.collect::<Result<Vec<_>, _>>().map(Value::from).map_err(fail)
    }

    fn columns(&mut self, schema: &str, table: &str) -> Result<Value, Failure> {
        let mut st = self
            .0
            .prepare(
                // A coluna de destino vem nula quando a chave aponta para a chave primária da outra tabela.
                "select c.name, c.type, c.\"notnull\", c.pk,
                        (select f.\"table\" || coalesce('.' || f.\"to\", '') from pragma_foreign_key_list(?1, ?2) f
                         where f.\"from\" = c.name collate nocase limit 1)
                 from pragma_table_info(?1, ?2) c",
            )
            .map_err(fail)?;
        let rows = st
            .query_map([table, schema], |r| {
                Ok(json!({
                    "name": r.get::<_, String>(0)?,
                    "type": r.get::<_, String>(1)?,
                    "nullable": !r.get::<_, bool>(2)?,
                    "key": r.get::<_, i64>(3)? > 0,
                    "references": r.get::<_, Option<String>>(4)?,
                }))
            })
            .map_err(fail)?;
        let columns = rows.collect::<Result<Vec<_>, _>>().map_err(fail)?;
        // Uma expressão indexada não tem nome de coluna.
        let mut st = self
            .0
            .prepare(
                "select i.name, i.\"unique\", (select json_group_array(coalesce(x.name, '…')) from pragma_index_info(i.name, ?2) x)
                 from pragma_index_list(?1, ?2) i order by 1",
            )
            .map_err(fail)?;
        let rows = st
            .query_map([table, schema], |r| {
                let columns: Value = serde_json::from_str(&r.get::<_, String>(2)?).unwrap_or_default();
                Ok(json!({ "name": r.get::<_, String>(0)?, "unique": r.get::<_, bool>(1)?, "columns": columns }))
            })
            .map_err(fail)?;
        let indexes = rows.collect::<Result<Vec<_>, _>>().map_err(fail)?;
        Ok(json!({ "columns": columns, "indexes": indexes }))
    }

    fn query(&mut self, sql: &str, pager: &mut Pager<'_>) -> Result<Option<u64>, Failure> {
        // `prepare` recusa uma segunda instrução depois da primeira.
        let mut st = self.0.prepare(sql).map_err(fail)?;
        let n = st.column_count();
        if n > 0 {
            pager.columns(st.columns().map(|c| json!({ "name": c.name(), "type": c.decl_type() })).collect());
        }
        let writes = !st.readonly();
        let mut rows = st.query([]).map_err(fail)?;
        while let Some(row) = rows.next().map_err(fail)? {
            let mut cells = Vec::with_capacity(n);
            for i in 0..n {
                cells.push(match row.get_ref(i).map_err(fail)? {
                    ValueRef::Null => None,
                    ValueRef::Integer(v) => Some(Cow::Owned(v.to_string())),
                    ValueRef::Real(v) => Some(Cow::Owned(format!("{v:?}"))),
                    ValueRef::Text(t) => Some(String::from_utf8_lossy(t)),
                    ValueRef::Blob(b) => Some(Cow::Owned(hex(b))),
                });
            }
            if !pager.row(cells.into_iter()) {
                return Ok(None);
            }
        }
        drop(rows);
        drop(st);
        Ok(writes.then(|| self.0.changes()))
    }
}

/// `\x` e os bytes em hexadecimal, como o PostgreSQL mostra um `bytea`.
pub(crate) fn hex(b: &[u8]) -> String {
    use std::fmt::Write;
    let mut s = String::with_capacity(2 + b.len() * 2);
    s.push_str("\\x");
    for x in b {
        let _ = write!(s, "{x:02x}");
    }
    s
}
