//! Os pedidos dos agentes no painel: aprovar, recusar, cancelar, e a lista do que já consultaram.

use std::collections::HashSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use iced::widget::{Column, button, column, container, row, text, text_input};
use iced::{Element, Fill, Task};
use serde_json::json;
use tea_core::Context;
use tea_core::icons::{Icon, icon};
use tea_core::menu::{Menu, context_area};

use super::log::{Log, Outcome};
use super::run::Done;
use super::{Answer, Ask, Event, FAILED, INVALID, REFUSED, Request, visible};
use crate::connection::{Access, Connection, Kind, PasswordFrom};
use crate::form::Form;
use crate::secret::Secret;
use crate::{DatabaseExtension, Message, PANEL, background, client, secret, sql};

/// Consultas na lista do painel.
const SHOWN: usize = 30;

#[derive(Debug, Clone)]
pub enum Msg {
    Event(Event),
    Password(String, Secret),
    Allow(String),
    Refuse(String),
    /// Abrir no formulário a conexão proposta.
    Review(String),
    Cancel(String),
    Done { id: String, done: Done },
    ToggleLog,
    /// Mostrar o SQL inteiro de uma consulta da lista.
    Expand(usize),
    LogMenu { at: iced::Point, sql: String },
    Copy(String),
    ClearLog,
}

struct Pending {
    request: Request,
    /// O que a tela mostra: o SQL com o que não se vê trocado por códigos.
    shown: String,
    password: Secret,
}

struct Running {
    request: Request,
    cancel: Arc<AtomicBool>,
}

#[derive(Default)]
pub struct Agents {
    pending: Vec<Pending>,
    running: Vec<Running>,
    /// As conexões cujo schema os agentes já podem ver, até a IDE fechar.
    schema_ok: HashSet<String>,
    pub log: Log,
    log_open: bool,
    expanded: Option<usize>,
}

fn connection_of(ask: &Ask) -> &str {
    match ask {
        Ask::List => "",
        Ask::Schema { connection, .. } | Ask::Query { connection, .. } => connection,
        Ask::Add { name, .. } => name,
    }
}

impl Agents {
    fn take(&mut self, id: &str) -> Option<Pending> {
        let i = self.pending.iter().position(|p| p.request.id == id)?;
        Some(self.pending.remove(i))
    }

    /// A conexão mudou ou saiu: o que foi liberado era da antiga.
    pub fn forget(&mut self, connection: &str) {
        self.schema_ok.remove(connection);
    }
}

impl DatabaseExtension {
    fn reply(&self, id: &str, answer: &Answer) {
        super::answer(&self.root, id, answer);
    }

    /// A pessoa precisa olhar este pedido?
    fn must_ask(&self, c: &Connection, ask: &Ask) -> bool {
        let no_password = c.kind != Kind::Sqlite && c.password == PasswordFrom::Ask && !self.passwords.contains_key(&c.account());
        let free = c.agents == Access::Read && c.read_only;
        no_password
            || match ask {
                Ask::Schema { .. } => !free && !self.agents.schema_ok.contains(&c.name),
                Ask::Query { write, .. } => *write || !free,
                Ask::List | Ask::Add { .. } => true,
            }
    }

    /// A conexão, se os agentes podem saber dela.
    fn for_agents(&self, name: &str) -> Result<&Connection, Answer> {
        self.find(name)
            .filter(|c| c.agents != Access::Off)
            .ok_or_else(|| Answer::error(INVALID, fl!("database-agent-unknown", name = name.to_string())))
    }

    fn agent_request(&mut self, request: Request, ctx: &mut Context) -> Task<Message> {
        self.reload();
        if let Some(e) = &self.broken {
            let e = fl!("database-error-file", error = e.clone());
            self.reply(&request.id, &Answer::error(FAILED, e));
            return Task::none();
        }
        let shown = match &request.ask {
            Ask::List => {
                let line = |c: &Connection| format!("{}\n", json!({ "name": c.name, "kind": c.kind.id(), "read_only": c.read_only, "access": c.access().id() }));
                let text: String = self.list.iter().filter(|c| c.agents != Access::Off).map(line).collect();
                self.reply(&request.id, &Answer::text(text));
                return Task::none();
            }
            Ask::Add { name, .. } => {
                if self.find(name).is_some() {
                    self.reply(&request.id, &Answer::error(INVALID, fl!("database-agent-exists", name = name.clone())));
                    return Task::none();
                }
                String::new()
            }
            ask @ (Ask::Schema { .. } | Ask::Query { .. }) => {
                let c = match self.for_agents(connection_of(ask)) {
                    Ok(c) => c,
                    Err(a) => {
                        self.reply(&request.id, &a);
                        return Task::none();
                    }
                };
                if matches!(ask, Ask::Query { write: true, .. }) && c.read_only {
                    self.reply(&request.id, &Answer::error(INVALID, fl!("database-agent-read-only", name = c.name.clone())));
                    return Task::none();
                }
                if !self.must_ask(c, ask) {
                    return self.agent_run(request);
                }
                if let Ask::Query { sql, .. } = ask { visible(sql) } else { String::new() }
            }
        };
        ctx.notify(fl!("database-agent-notify", who = request.source.clone(), name = visible(connection_of(&request.ask))));
        ctx.show_panel(PANEL);
        self.agents.pending.push(Pending { request, shown, password: Secret::default() });
        Task::none()
    }

    /// Roda um pedido já liberado.
    fn agent_run(&mut self, request: Request) -> Task<Message> {
        let mut c = match self.for_agents(connection_of(&request.ask)) {
            Ok(c) => c.clone(),
            Err(a) => {
                self.reply(&request.id, &a);
                return Task::none();
            }
        };
        // Sem `--write`, roda em somente leitura mesmo numa conexão aberta para escrita.
        c.read_only |= !matches!(request.ask, Ask::Query { write: true, .. });
        let typed = self.passwords.get(&c.account()).cloned();
        let (id, ask, cancel) = (request.id.clone(), request.ask.clone(), Arc::new(AtomicBool::new(false)));
        self.agents.running.push(Running { request, cancel: cancel.clone() });
        background(move || super::run::run(client::host(), &c, secret::resolve(&c, typed.as_ref()), &ask, cancel))
            .map(move |done| Message::Agent(Msg::Done { id: id.clone(), done }))
    }

    fn agent_done(&mut self, id: &str, done: &Done) {
        let Some(i) = self.agents.running.iter().position(|r| r.request.id == id) else { return };
        let Running { request, .. } = self.agents.running.remove(i);
        self.reply(id, &done.answer);
        let name = connection_of(&request.ask);
        if !done.connected
            && let Some(account) = self.find(name).map(Connection::account)
        {
            self.passwords.remove(&account);
        }
        if let Ask::Query { sql, .. } = &request.ask {
            let outcome = match &done.answer {
                _ if done.cancelled => Outcome::Cancelled,
                a if a.code.is_some() => Outcome::Failed,
                Answer { rows: Some(count), more, .. } => Outcome::Rows { count: *count, more: *more },
                Answer { affected: Some(n), .. } => Outcome::Changed(*n),
                _ => Outcome::Done,
            };
            self.agents.expanded = None;
            self.agents.log.add(name, &request.source, sql, outcome);
        }
    }

    fn agent_refuse(&mut self, id: &str) {
        let Some(p) = self.agents.take(id) else { return };
        self.reply(id, &Answer::error(REFUSED, fl!("database-agent-refused")));
        if let Ask::Query { sql, connection, .. } = &p.request.ask {
            self.agents.expanded = None;
            self.agents.log.add(connection, &p.request.source, sql, Outcome::Refused);
        }
    }

    /// O formulário de uma conexão proposta fechou; `saved`: a pessoa a salvou.
    pub fn agent_form_closed(&mut self, id: &str, saved: bool) {
        if !saved {
            self.agent_refuse(id);
        } else if self.agents.take(id).is_some() {
            self.reply(id, &Answer::text(format!("{}\n", fl!("database-agent-saved"))));
        }
    }

    pub fn on_agent(&mut self, msg: Msg, ctx: &mut Context) -> Task<Message> {
        match msg {
            Msg::Event(Event::New(request)) => return self.agent_request(*request, ctx),
            Msg::Event(Event::Gone(id)) => {
                self.agents.take(&id);
                for r in self.agents.running.iter().filter(|r| r.request.id == id) {
                    r.cancel.store(true, Ordering::Relaxed);
                }
            }
            Msg::Password(id, password) => {
                if let Some(p) = self.agents.pending.iter_mut().find(|p| p.request.id == id) {
                    p.password = password;
                }
            }
            Msg::Allow(id) => {
                let Some(p) = self.agents.take(&id) else { return Task::none() };
                let name = connection_of(&p.request.ask).to_string();
                if let Some(account) = self.find(&name).map(Connection::account)
                    && !p.password.is_empty()
                {
                    self.passwords.insert(account, p.password);
                }
                if matches!(p.request.ask, Ask::Schema { .. }) {
                    self.agents.schema_ok.insert(name);
                }
                return self.agent_run(p.request);
            }
            Msg::Refuse(id) => {
                if self.form.as_ref().and_then(Form::agent) == Some(&id) {
                    self.close_form(ctx);
                }
                self.agent_refuse(&id);
            }
            Msg::Review(id) => {
                let Some(p) = self.agents.pending.iter().find(|p| p.request.id == id) else { return Task::none() };
                let Ask::Add { name, connection } = &p.request.ask else { return Task::none() };
                let form = Form::proposed(Connection { name: visible(name), ..(**connection).clone() }, id, p.request.source.clone());
                return self.open_form(form, ctx);
            }
            Msg::Cancel(id) => {
                for r in self.agents.running.iter().filter(|r| r.request.id == id) {
                    r.cancel.store(true, Ordering::Relaxed);
                }
            }
            Msg::Done { id, done } => self.agent_done(&id, &done),
            Msg::ToggleLog => self.agents.log_open = !self.agents.log_open,
            Msg::Expand(i) => self.agents.expanded = (self.agents.expanded != Some(i)).then_some(i),
            Msg::LogMenu { at, sql } => ctx.show_menu(
                Menu::new(at)
                    .item(Some(Icon::Copy), fl!("database-agent-copy-sql"), Message::Agent(Msg::Copy(sql)))
                    .separator()
                    .item(Some(Icon::Trash), fl!("database-agent-clear-log"), Message::Agent(Msg::ClearLog)),
            ),
            Msg::Copy(sql) => ctx.copy_text(sql),
            Msg::ClearLog => {
                self.agents.expanded = None;
                self.agents.log.clear();
            }
        }
        Task::none()
    }

    /// Os pedidos esperando e rodando, no alto do painel.
    pub fn view_agent_requests(&self) -> Option<Element<'_, Msg>> {
        if self.agents.pending.is_empty() && self.agents.running.is_empty() {
            return None;
        }
        let cards = self.agents.pending.iter().map(|p| self.agent_card(p));
        let running = self.agents.running.iter().map(|r| {
            let words = fl!("database-agent-running", who = r.request.source.clone(), name = connection_of(&r.request.ask).to_string());
            let cancel = button(text(fl!("database-cancel")).size(12)).style(button::secondary).padding([3, 10]).on_press(Msg::Cancel(r.request.id.clone()));
            row![text(words).size(12).width(Fill), cancel].spacing(8).align_y(iced::Center).into()
        });
        Some(Column::with_children(cards.chain(running)).spacing(8).into())
    }

    fn agent_card<'a>(&'a self, p: &'a Pending) -> Element<'a, Msg> {
        let (id, who) = (&p.request.id, p.request.source.clone());
        let shown_name = visible(connection_of(&p.request.ask));
        let c = self.find(connection_of(&p.request.ask));
        let note = |s: String| text(s).size(12).style(text::secondary).width(Fill);
        let warn = |s: String| text(s).size(12).style(text::warning).width(Fill);
        let title = match &p.request.ask {
            Ask::Schema { .. } => fl!("database-agent-wants-schema", who = who, name = shown_name),
            Ask::Query { write: true, .. } => fl!("database-agent-wants-write", who = who, name = shown_name),
            Ask::Query { .. } => fl!("database-agent-wants-query", who = who, name = shown_name),
            Ask::Add { .. } | Ask::List => fl!("database-agent-wants-add", who = who, name = shown_name),
        };
        let target = match &p.request.ask {
            Ask::Add { connection, .. } => format!("{} · {}", connection.kind, visible(&connection.target())),
            _ => c.map(|c| format!("{} · {}", c.kind, c.target())).unwrap_or_default(),
        };
        let mut out = column![text(title).size(13).width(Fill), text(target).size(11).style(text::secondary).width(Fill)].spacing(6);
        if let Some(reason) = &p.request.reason {
            out = out.push(note(fl!("database-agent-reason", reason = reason.clone())));
        }
        match &p.request.ask {
            Ask::Schema { .. } => out = out.push(note(fl!("database-agent-schema-note"))),
            Ask::Query { sql, write, limit, .. } => {
                let code = text(p.shown.as_str()).font(self.font.font).size(12).wrapping(text::Wrapping::WordOrGlyph).width(Fill);
                out = out.push(container(code).padding(8).width(Fill).style(container::bordered_box));
                if *write {
                    match c.and_then(|c| sql::danger(sql, c.kind)) {
                        Some(sql::Danger::NoWhere) => out = out.push(text(fl!("database-agent-no-where")).size(12).style(text::danger).width(Fill)),
                        Some(sql::Danger::Drop) => out = out.push(text(fl!("database-agent-drop")).size(12).style(text::danger).width(Fill)),
                        None => {}
                    }
                    out = out.push(warn(fl!("database-agent-write-note")));
                }
                out = out.push(note(fl!("database-agent-query-note", count = (*limit))));
            }
            Ask::Add { .. } | Ask::List => {}
        }
        if let Some(c) = c
            && c.kind != Kind::Sqlite
            && c.password == PasswordFrom::Ask
            && !self.passwords.contains_key(&c.account())
        {
            let (edit, done) = (id.clone(), id.clone());
            out = out.push(note(fl!("database-ask-password")));
            out = out.push(
                text_input(&fl!("database-password"), p.password.reveal())
                    .secure(true)
                    .on_input(move |s| Msg::Password(edit.clone(), Secret::new(s)))
                    .on_submit(Msg::Allow(done))
                    .size(13)
                    .padding(6),
            );
        }
        let small = |label: String, m: Msg| button(text(label).size(12)).padding([4, 12]).on_press(m);
        let yes = if matches!(p.request.ask, Ask::Add { .. }) {
            small(fl!("database-agent-review"), Msg::Review(id.clone()))
        } else {
            small(fl!("database-agent-allow"), Msg::Allow(id.clone()))
        };
        let yes = if matches!(p.request.ask, Ask::Query { write: true, .. }) { yes.style(button::danger) } else { yes };
        out = out.push(row![yes, small(fl!("database-agent-refuse"), Msg::Refuse(id.clone())).style(button::secondary)].spacing(8));
        container(out).padding(10).width(Fill).style(container::bordered_box).into()
    }

    /// O que os agentes já consultaram, no fim do painel.
    pub fn view_agent_log(&self) -> Option<Element<'_, Msg>> {
        let log = &self.agents.log;
        if log.entries.is_empty() {
            return None;
        }
        let arrow = icon(if self.agents.log_open { Icon::ChevronDown } else { Icon::ChevronRight }).size(12);
        let title = row![arrow, text(fl!("database-agent-log")).size(12).style(text::secondary)].spacing(6).align_y(iced::Center);
        let mut out = column![button(title).style(button::text).padding([4, 0]).on_press(Msg::ToggleLog)].spacing(2);
        if self.agents.log_open {
            let now = super::log::now();
            for (i, e) in log.entries.iter().take(SHOWN).enumerate() {
                let outcome = match &e.outcome {
                    Outcome::Rows { count, more: false } => fl!("database-rows", count = (*count)),
                    Outcome::Rows { count, more: true } => fl!("database-rows-partial", count = (*count)),
                    Outcome::Changed(n) => fl!("database-affected", count = (*n)),
                    Outcome::Done => fl!("database-done"),
                    Outcome::Failed => fl!("database-agent-failed"),
                    Outcome::Refused => fl!("database-agent-was-refused"),
                    Outcome::Cancelled => fl!("database-cancelled"),
                };
                let head = format!("{} · {} · {} · {outcome}", ago(now, e.time), e.connection, e.source);
                let full = visible(&e.sql);
                let open = self.agents.expanded == Some(i);
                let shown = if open { full } else { full.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(80).collect() };
                let code = text(shown).font(self.font.font).size(12).wrapping(text::Wrapping::WordOrGlyph);
                let entry = column![text(head).size(11).style(text::secondary), code].spacing(2).width(Fill);
                let entry = button(entry).style(|t, s| tea_core::style::list_item(t, s, false)).padding([4, 6]).width(Fill).on_press(Msg::Expand(i));
                let sql = e.sql.clone();
                out = out.push(context_area(entry, move |at| Msg::LogMenu { at, sql: sql.clone() }));
            }
        }
        Some(out.into())
    }
}

fn ago(now: u64, time: u64) -> String {
    let s = now.saturating_sub(time);
    match s {
        0..60 => fl!("database-ago-now"),
        60..3600 => fl!("database-ago-minutes", n = (s / 60)),
        3600..86_400 => fl!("database-ago-hours", n = (s / 3600)),
        _ => fl!("database-ago-days", n = (s / 86_400)),
    }
}
