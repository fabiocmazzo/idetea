//! A árvore de uma conexão: schemas, tabelas, colunas e índices, cada nível pedido ao banco quando aberto.

use std::collections::{BTreeMap, BTreeSet};

use iced::widget::{Column, button, column, row, space, text, text_input};
use iced::{Element, Fill};
use serde::Deserialize;
use serde_json::Value;
use tea_core::icons::{Icon, icon};
use tea_core::menu::context_area;

use crate::client::Problem;
use crate::connection::{Connection, Kind};

/// Com mais tabelas que isto, aparece o filtro.
const FILTER_FROM: usize = 20;
/// Linhas de tabela na tela; as outras, pelo filtro. Cada linha é um widget.
const MAX_SHOWN: usize = 300;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Table {
    pub schema: String,
    pub name: String,
    pub kind: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ColumnInfo {
    name: String,
    #[serde(rename = "type")]
    kind: String,
    nullable: bool,
    key: bool,
    references: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Index {
    name: String,
    unique: bool,
    columns: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Details {
    columns: Vec<ColumnInfo>,
    indexes: Vec<Index>,
}

#[derive(Debug, Clone, Default)]
pub enum Load<T> {
    #[default]
    Idle,
    Loading,
    Ready(T),
    Failed(Problem),
}

#[derive(Debug, Clone)]
pub enum Msg {
    Schema(String),
    Table { schema: String, table: String },
    TableMenu { schema: String, table: String, at: iced::Point },
    Filter(String),
    Retry,
}

#[derive(Default)]
pub struct Tree {
    pub open: bool,
    pub tables: Load<Vec<Table>>,
    schemas: BTreeSet<String>,
    expanded: BTreeSet<(String, String)>,
    details: BTreeMap<(String, String), Load<Details>>,
    filter: String,
}

/// Uma resposta que não é o que se esperava do host.
fn unexpected() -> Problem {
    Problem::Host("json".into())
}

impl Tree {
    /// As tabelas chegaram. Abre o schema em que se costuma trabalhar.
    pub fn set_tables(&mut self, answer: &Value, c: &Connection) {
        let Ok(tables) = Vec::<Table>::deserialize(&answer["tables"]) else {
            self.tables = Load::Failed(unexpected());
            return;
        };
        let schemas: BTreeSet<&String> = tables.iter().map(|t| &t.schema).collect();
        let usual = match c.kind {
            Kind::Sqlite => "main",
            Kind::Postgres => "public",
            Kind::Mysql => c.database.as_str(),
        };
        if schemas.len() == 1 || schemas.iter().any(|s| *s == usual) {
            self.schemas.insert(if schemas.len() == 1 { schemas.into_iter().next().cloned().unwrap_or_default() } else { usual.into() });
        }
        self.tables = Load::Ready(tables);
    }

    pub fn set_details(&mut self, schema: &str, table: &str, answer: Result<&Value, Problem>) {
        let load = match answer.map(Details::deserialize) {
            Ok(Ok(d)) => Load::Ready(d),
            Ok(Err(_)) => Load::Failed(unexpected()),
            Err(p) => Load::Failed(p),
        };
        self.details.insert((schema.into(), table.into()), load);
    }

    pub fn toggle_schema(&mut self, schema: String) {
        if !self.schemas.remove(&schema) {
            self.schemas.insert(schema);
        }
    }

    /// `true`: as colunas precisam ser pedidas.
    pub fn toggle_table(&mut self, schema: String, table: String) -> bool {
        let key = (schema, table);
        if self.expanded.remove(&key) {
            return false;
        }
        let load = self.details.entry(key.clone()).or_default();
        self.expanded.insert(key);
        if matches!(load, Load::Ready(_) | Load::Loading) {
            return false;
        }
        *load = Load::Loading;
        true
    }

    /// Esquece o que veio do banco; o que estava aberto fecha, porque pode ter mudado.
    pub fn reset(&mut self) {
        *self = Self { open: self.open, filter: std::mem::take(&mut self.filter), ..Self::default() };
    }

    pub fn set_filter(&mut self, filter: String) {
        self.filter = filter;
    }

    pub fn view(&self) -> Element<'_, Msg> {
        let note = |s: String| text(s).size(12).style(text::secondary);
        let mut out: Column<'_, Msg> = column![].spacing(1).width(Fill);
        let tables = match &self.tables {
            Load::Idle => return out.into(),
            Load::Loading => return out.push(note(fl!("database-testing"))).into(),
            Load::Failed(p) => {
                out = out.push(text(crate::problem_text(p)).size(12).style(text::danger).width(Fill));
                return out.push(button(text(fl!("database-retry")).size(12)).style(button::secondary).on_press(Msg::Retry)).spacing(6).into();
            }
            Load::Ready(tables) if tables.is_empty() => return out.push(note(fl!("database-no-tables"))).into(),
            Load::Ready(tables) => tables,
        };
        if tables.len() > FILTER_FROM {
            out = out.push(text_input(&fl!("database-filter-tables"), &self.filter).on_input(Msg::Filter).size(12).padding(5));
        }
        let needle = self.filter.trim().to_lowercase();
        let matches: Vec<&Table> = tables.iter().filter(|t| needle.is_empty() || t.name.to_lowercase().contains(&needle)).collect();
        let many = tables.iter().any(|t| t.schema != tables[0].schema);
        let mut shown = 0;
        let mut hidden = 0;
        for group in matches.chunk_by(|a, b| a.schema == b.schema) {
            let schema = &group[0].schema;
            // Filtrando, o que casou aparece mesmo com o schema fechado.
            let open = !many || !needle.is_empty() || self.schemas.contains(schema);
            if many {
                let label = row![text(schema.clone()).size(13).width(Fill), text(group.len().to_string()).size(11).style(text::secondary)];
                out = out.push(line(0, Some(open), Icon::SymbolNamespace, label.align_y(iced::Center), Some(Msg::Schema(schema.clone()))));
            }
            if !open {
                continue;
            }
            for t in group {
                if shown == MAX_SHOWN {
                    hidden += 1;
                    continue;
                }
                shown += 1;
                out = out.push(self.table(t, u16::from(many)));
            }
        }
        if matches.is_empty() {
            out = out.push(note(fl!("database-no-match")));
        }
        if hidden > 0 {
            out = out.push(note(fl!("database-more-tables", count = hidden)));
        }
        out.into()
    }

    fn table<'a>(&'a self, t: &'a Table, level: u16) -> Element<'a, Msg> {
        let key = (t.schema.clone(), t.name.clone());
        let open = self.expanded.contains(&key);
        let symbol = if t.kind.contains("view") { Icon::Preview } else { Icon::Table };
        let mut label = row![text(t.name.clone()).size(13).width(Fill)].spacing(6).align_y(iced::Center);
        if !matches!(t.kind.as_str(), "table") {
            label = label.push(text(t.kind.clone()).size(11).style(text::secondary));
        }
        let (schema, table) = key.clone();
        let press = Msg::Table { schema: schema.clone(), table: table.clone() };
        let head = context_area(line(level, Some(open), symbol, label, Some(press)), move |at| Msg::TableMenu {
            schema: schema.clone(),
            table: table.clone(),
            at,
        });
        if !open {
            return head;
        }
        let mut out = column![head].spacing(1);
        match self.details.get(&key) {
            Some(Load::Ready(d)) => {
                for c in &d.columns {
                    out = out.push(column_line(c, level + 1));
                }
                for i in &d.indexes {
                    let what = if i.unique { fl!("database-unique-index") } else { fl!("database-index") };
                    let detail = format!("{what} ({})", i.columns.join(", "));
                    out = out.push(detail_line(level + 1, Icon::ListTree, &i.name, detail));
                }
            }
            Some(Load::Failed(p)) => out = out.push(text(crate::problem_text(p)).size(12).style(text::danger)),
            _ => out = out.push(text(fl!("database-loading")).size(12).style(text::secondary)),
        }
        out.into()
    }
}

fn column_line(c: &ColumnInfo, level: u16) -> Element<'_, Msg> {
    let mut detail = c.kind.clone();
    if !c.nullable && !c.key {
        detail.push_str(" not null");
    }
    if let Some(r) = &c.references {
        detail.push_str(" → ");
        detail.push_str(r);
    }
    detail_line(level, if c.key { Icon::Key } else { Icon::SymbolField }, &c.name, detail)
}

/// Nome e detalhe, que pode ser longo: o que não cabe quebra a linha, sem empurrar o nome para fora.
fn detail_line<'a>(level: u16, symbol: Icon, name: &'a str, detail: String) -> Element<'a, Msg> {
    let label = row![text(name).size(12), text(detail).size(11).style(text::secondary).width(Fill)].spacing(8).align_y(iced::Center);
    line(level, None, symbol, label, None)
}

/// Uma linha: recuo, seta (se abre), ícone e o resto.
fn line<'a>(level: u16, open: Option<bool>, symbol: Icon, label: impl Into<Element<'a, Msg>>, press: Option<Msg>) -> Element<'a, Msg> {
    let arrow: Element<'a, Msg> = match open {
        Some(open) => icon(if open { Icon::ChevronDown } else { Icon::ChevronRight }).size(12).width(14).into(),
        None => space().width(14).into(),
    };
    let content = row![space().width(f32::from(level) * 14.0), arrow, icon(symbol).size(13).style(text::secondary), label.into()]
        .spacing(4)
        .align_y(iced::Center);
    match press {
        Some(m) => button(content).style(|t, s| tea_core::style::list_item(t, s, false)).padding([3, 4]).width(Fill).on_press(m).into(),
        None => iced::widget::container(content).padding([2, 4]).width(Fill).into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced_test::simulator;
    use serde_json::json;

    fn tables(list: &[(&str, &str)]) -> Value {
        json!({ "tables": list.iter().map(|(s, n)| json!({ "schema": s, "name": n, "kind": "table" })).collect::<Vec<_>>() })
    }

    #[test]
    fn the_usual_schema_opens() {
        let mut t = Tree::default();
        t.set_tables(&tables(&[("auditoria", "log"), ("public", "loja")]), &Connection::default());
        let mut ui = simulator(t.view());
        assert!(ui.find("loja").is_ok() && ui.find("auditoria").is_ok() && ui.find("log").is_err());
        drop(ui);
        t.toggle_schema("auditoria".into());
        assert!(simulator(t.view()).find("log").is_ok());
    }

    #[test]
    fn columns_are_asked_once() {
        let mut t = Tree::default();
        t.set_tables(&tables(&[("main", "item")]), &Connection::default());
        let toggle = |t: &mut Tree| t.toggle_table("main".into(), "item".into());
        assert!(toggle(&mut t));
        let answer = json!({ "columns": [{ "name": "pedido", "type": "integer", "nullable": false, "key": false, "references": "pedido.id" }],
                             "indexes": [{ "name": "item_cor", "unique": true, "columns": ["cor", "pedido"] }] });
        t.set_details("main", "item", Ok(&answer));
        {
            let mut ui = simulator(t.view());
            assert!(ui.find("integer not null → pedido.id").is_ok());
            assert!(ui.find("índice único (cor, pedido)").is_ok());
        }
        assert!(!toggle(&mut t) && !toggle(&mut t), "fechar e abrir não pede de novo");
        t.set_details("main", "item", Err(Problem::Raw("x".into())));
        toggle(&mut t);
        assert!(toggle(&mut t), "depois de um erro, pede de novo");
    }

    #[test]
    fn a_big_schema_is_filtered() {
        let names: Vec<String> = (0..1000).map(|i| format!("t{i}")).collect();
        let list: Vec<(&str, &str)> = names.iter().map(|n| ("public", n.as_str())).collect();
        let mut t = Tree::default();
        t.set_tables(&tables(&list), &Connection::default());
        assert!(simulator(t.view()).find("t999").is_err());
        t.set_filter("T999".into());
        assert!(simulator(t.view()).find("t999").is_ok());
    }
}
