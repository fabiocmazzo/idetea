//! Banco de dados (RFC 0032): as conexões, a árvore do schema e rodar SQL.
//!
//! O painel lista as conexões e abre a árvore de cada uma; o formulário abre numa aba do editor, que tem espaço; os
//! resultados ficam num painel embaixo. Nada conecta sozinho: só abrir uma conexão, testar ou rodar, e em processos à
//! parte (`idetea db-host`). A árvore e as consultas têm um processo cada, para uma não fechar o resultado da outra.

tea_core::i18n_loader!();
macro_rules! fl {
    ($($t:tt)*) => { tea_core::i18n::fl!(crate::LOADER, $($t)*) };
}

mod agents;
mod client;
mod connection;
mod form;
mod links;
mod results;
mod secret;
mod session;
mod sql;
mod tree;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use iced::futures::channel::oneshot;
use iced::widget::{Column, button, column, container, row, text, text_input};
use iced::{Element, Fill, Subscription, Task, Theme};
use tea_core::icons::{Icon, icon, icon_button};
use tea_core::menu::{Menu, context_area};
use serde_json::{Value, json};
use tea_core::pick::Pick;
use tea_core::{ButtonKind, Context, CoreEvent, Dialog, EditorTab, EditorText, Extension, FileAction, PanelId, Slot, StatusItem};
use tea_db_host::codes;

use client::{Problem, Tested};
use connection::{Connection, Kind, PasswordFrom, Store};
use form::Form;
use links::Links;
use results::{Next, Run};
use secret::Secret;
use session::{Event, Reply, Session};
use tree::{Load, Tree};

/// O corpo do `idetea db-host`.
pub use agents::cli::run as run_cli;
pub use tea_db_host::run as run_host;

const PANEL: PanelId = PanelId("database");
const RESULTS: PanelId = PanelId("results");
const PASSWORD_ID: &str = "database-password";
/// Quanto esperar um cancelamento antes de encerrar o processo.
const CANCEL_WAIT: Duration = Duration::from_secs(10);
/// Linhas do SQL na pergunta antes de rodar: a caixa não rola.
const ASK_LINES: usize = 25;
/// Um formulário por vez.
const FORM_TAB: u64 = 1;

#[derive(Debug, Clone)]
pub enum Message {
    New,
    Edit(String),
    Menu { name: String, at: iced::Point },
    Duplicate(String),
    AskDelete(String),
    Delete(String),
    Deleted(Result<(), Problem>),
    Test(String),
    Tested { name: String, run: u64, result: Result<Tested, Problem> },
    Form(form::Msg),
    Saved { run: u64, result: Result<(), Problem> },
    /// Trocar o formulário aberto por outro, ou fechá-lo (`None`), perdendo o que foi digitado.
    Discard(Option<Box<Form>>),
    /// Abrir ou fechar a árvore de uma conexão.
    Toggle(String),
    Tree(String, tree::Msg),
    Refresh(String),
    Disconnect(String),
    CopyName(String),
    /// As linhas de uma tabela.
    Browse { name: String, schema: String, table: String },
    Password(Secret),
    PasswordDone,
    PasswordCancel,
    Unlocked { link: u64, result: Result<Option<Secret>, Problem> },
    Host { link: u64, event: Event },
    NewQuery(String),
    QueryFile { name: String, path: PathBuf },
    /// Escolher a conexão do arquivo ativo.
    Link { name: String, file: Option<PathBuf> },
    LinkAndRun { name: String, editor: EditorText },
    Run { name: String, sql: String },
    Result(String, results::Msg),
    Show(String),
    SaveTo { name: String, run: u64, format: results::Format, path: PathBuf },
    CancelLate { name: String, run: u64 },
    Tick,
    Agent(agents::panel::Msg),
}

/// Para que serve um processo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Role {
    Tree,
    Query,
}

/// O que fazer com a resposta de um pedido.
#[derive(Debug, Clone)]
enum Job {
    Tables,
    Columns { schema: String, table: String },
    Page(u64),
    Nothing,
}

/// Um processo de uma conexão, ou a espera pela senha dela.
struct Link {
    id: u64,
    name: String,
    role: Role,
    session: Option<Session>,
    jobs: HashMap<u64, Job>,
    queue: Vec<(Value, Job)>,
}

/// Uma conexão que pede a senha, e o que roda depois dela.
struct Asking {
    name: String,
    password: Secret,
    queue: Vec<(Role, Value, Job)>,
}

#[derive(Debug, Clone)]
enum Status {
    Running(u64),
    Done(Result<Tested, Problem>),
}

#[derive(Default)]
pub struct DatabaseExtension {
    store: Store,
    list: Vec<Connection>,
    /// O arquivo não pôde ser lido.
    broken: Option<String>,
    tests: HashMap<String, Status>,
    form: Option<Form>,
    form_active: bool,
    /// Numera os trabalhos em segundo plano: a resposta de um que já não interessa é descartada.
    run: u64,
    trees: HashMap<String, Tree>,
    links: Vec<Link>,
    asking: Option<Asking>,
    /// Senhas digitadas, de quem não as guarda: por conta, até a IDE fechar.
    passwords: HashMap<String, Secret>,
    files: Links,
    active: Option<PathBuf>,
    /// O último resultado de cada conexão, e o que está na tela.
    results: Vec<Run>,
    shown: Option<String>,
    ticking: bool,
    theme: Option<Theme>,
    font: tea_core::fonts::CodeFont,
    font_size: f32,
    root: PathBuf,
    agents: agents::panel::Agents,
}

/// Uma mensagem depois de um tempo.
fn later(delay: Duration, message: Message) -> Task<Message> {
    background(move || std::thread::sleep(delay)).map(move |()| message.clone())
}

/// Roda `f` fora da thread da interface.
fn background<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Task<T> {
    let (tx, rx) = oneshot::channel();
    std::thread::spawn(move || drop(tx.send(f())));
    Task::future(async move { rx.await.ok() }).and_then(Task::done)
}

fn run_test(c: &Connection, typed: Option<&Secret>) -> Result<Tested, Problem> {
    let password = secret::resolve(c, typed)?;
    client::test(client::host()?, c, password.as_ref())
}

/// Apaga do chaveiro a senha que nenhuma conexão usa mais.
fn forget_unused(store: &Store, old: &Connection) -> Result<(), Problem> {
    if old.kind == Kind::Sqlite || old.password != PasswordFrom::Keychain {
        return Ok(());
    }
    let account = old.account();
    let list = store.load().map_err(Problem::File)?;
    if list.iter().any(|c| c.password == PasswordFrom::Keychain && c.kind != Kind::Sqlite && c.account() == account) {
        return Ok(());
    }
    secret::forget(&account)
}

fn save(store: &Store, old: Option<&Connection>, c: &Connection, typed: &Secret) -> Result<(), Problem> {
    // A senha primeiro: se o chaveiro falhar, nada mudou e o formulário continua aberto.
    if c.kind != Kind::Sqlite && c.password == PasswordFrom::Keychain && !typed.is_empty() {
        secret::store(&c.account(), typed)?;
    }
    store.save(old.map(|o| o.name.as_str()), c).map_err(Problem::File)?;
    if let Some(old) = old {
        // A conexão já está salva; uma senha sobrando no chaveiro não é motivo para dizer que falhou.
        let _ = forget_unused(store, old);
    }
    Ok(())
}

pub(crate) fn problem_text(p: &Problem) -> String {
    match p {
        Problem::Code(code) => match code.as_str() {
            codes::TIMEOUT => fl!("database-error-timeout"),
            codes::NO_PATH => fl!("database-error-no-path"),
            codes::NO_USER => fl!("database-error-no-user"),
            codes::BAD_CA => fl!("database-error-bad-ca"),
            codes::CERTIFICATE => fl!("database-error-certificate"),
            codes::NO_TLS => fl!("database-error-no-tls"),
            codes::CANCELLED => fl!("database-cancelled"),
            codes::CLOSED => fl!("database-error-closed"),
            codes::LOST => fl!("database-error-lost"),
            codes::PARAMS => fl!("database-error-params"),
            other => fl!("database-error-other", code = other.to_string()),
        },
        Problem::Raw(text) => text.clone(),
        Problem::Keychain(e) => fl!("database-error-keychain", error = e.clone()),
        Problem::MissingEnv(name) => fl!("database-error-env", name = name.clone()),
        Problem::Host(e) => fl!("database-error-host", error = e.clone()),
        Problem::File(e) => fl!("database-error-file", error = e.clone()),
    }
}

/// A linha do resultado de um teste.
pub(crate) fn result_line<'a, M: 'a>(result: &Result<Tested, Problem>) -> Element<'a, M> {
    let (symbol, style, words): (_, fn(&Theme) -> text::Style, _) = match result {
        Ok(t) => (Icon::Check, text::success, fl!("database-tested", version = t.version.clone(), ms = t.took.as_millis().to_string())),
        Err(p) => (Icon::Error, text::danger, problem_text(p)),
    };
    row![icon(symbol).size(13).style(style), text(words).size(12).width(Fill)].spacing(6).into()
}

impl DatabaseExtension {
    pub fn new() -> Self {
        Self::default()
    }

    fn reload(&mut self) {
        match self.store.load() {
            Ok(list) => {
                self.tests.retain(|name, _| list.iter().any(|c| c.name == *name));
                self.list = list;
                self.broken = None;
            }
            Err(e) => self.broken = Some(e),
        }
    }

    fn find(&self, name: &str) -> Option<&Connection> {
        self.list.iter().find(|c| c.name == name)
    }

    fn next_run(&mut self) -> u64 {
        self.run += 1;
        self.run
    }

    /// Mostra `form`; com outro aberto e mudado, pergunta antes.
    fn open_form(&mut self, form: Form, ctx: &mut Context) -> Task<Message> {
        if let Some(open) = &self.form {
            if form.same_as(open) {
                self.show_form_tab(ctx);
                return Task::none();
            }
            if open.changed() {
                self.show_form_tab(ctx);
                ask_discard(Some(form), ctx);
                return Task::none();
            }
        }
        self.replace_form(form, ctx)
    }

    fn replace_form(&mut self, form: Form, ctx: &mut Context) -> Task<Message> {
        self.drop_form(false);
        self.form = Some(form);
        self.form_active = true;
        self.show_form_tab(ctx);
        form::focus_first()
    }

    fn show_form_tab(&self, ctx: &mut Context) {
        let Some(form) = &self.form else { return };
        ctx.editor_tab(EditorTab {
            key: FORM_TAB,
            title: form.title(),
            icon: Icon::Database,
            dot: None,
            tip: String::new(),
            menu: Vec::new(),
            focus: true,
        });
    }

    /// Larga o formulário. Se era o pedido de um agente, ele fica sabendo.
    fn drop_form(&mut self, saved: bool) {
        if let Some(id) = self.form.take().as_ref().and_then(Form::agent) {
            self.agent_form_closed(id, saved);
        }
    }

    fn close_form(&mut self, ctx: &mut Context) {
        self.drop_form(false);
        self.form_active = false;
        ctx.close_editor_tab(FORM_TAB);
    }

    fn ask_close(&mut self, ctx: &mut Context) {
        if self.form.as_ref().is_some_and(Form::changed) { ask_discard(None, ctx) } else { self.close_form(ctx) }
    }

    /// Uma conexão nova com os dados de `name`, que o usuário ainda vai salvar.
    fn copy_of(&self, name: &str) -> Option<Form> {
        let mut c = self.find(name)?.clone();
        let copy = |n: usize| if n == 1 { fl!("database-copy", name = name.to_string()) } else { fl!("database-copy-n", name = name.to_string(), n = n.to_string()) };
        c.name = (1..).map(copy).find(|n| self.find(n).is_none())?;
        Some(Form::copied(c))
    }

    fn on_form(&mut self, msg: form::Msg, ctx: &mut Context) -> Task<Message> {
        let Some(form) = &mut self.form else { return Task::none() };
        match msg {
            form::Msg::Cancel => {
                self.ask_close(ctx);
                Task::none()
            }
            form::Msg::Test => {
                if !form.check_for_test() {
                    return Task::none();
                }
                let (c, typed) = (form.connection(), form.password().clone());
                let run = self.next_run();
                if let Some(form) = &mut self.form {
                    form.testing(run);
                }
                background(move || run_test(&c, Some(&typed))).map(move |r| Message::Form(form::Msg::Tested(run, r)))
            }
            form::Msg::Save => {
                // O arquivo pode ter mudado noutra janela.
                let taken: Vec<String> = match self.store.load() {
                    Ok(list) => list.into_iter().map(|c| c.name).collect(),
                    Err(e) => {
                        form.failed(Problem::File(e));
                        return Task::none();
                    }
                };
                if !form.check(&taken) {
                    return Task::none();
                }
                let (c, typed, old) = (form.connection(), form.password().clone(), form.original().cloned());
                let run = self.next_run();
                if let Some(form) = &mut self.form {
                    form.saving(run);
                }
                let store = self.store.clone();
                background(move || save(&store, old.as_ref(), &c, &typed)).map(move |result| Message::Saved { run, result })
            }
            other => form.update(other).map(Message::Form),
        }
    }

    fn card<'a>(&'a self, c: &'a Connection) -> Element<'a, Message> {
        let tree = self.trees.get(&c.name).filter(|t| t.open);
        let arrow = icon(if tree.is_some() { Icon::ChevronDown } else { Icon::ChevronRight }).size(12);
        let mut top = row![arrow, icon(Icon::Database).size(14), text(c.name.clone()).size(13).width(Fill)].spacing(6).align_y(iced::Center);
        if c.read_only {
            top = top.push(tea_core::icons::with_tip(icon(Icon::Lock).size(12).style(text::secondary), fl!("database-read-only")));
        } else {
            top = top.push(text(fl!("database-writes")).size(11).style(text::warning));
        }
        let mut card = column![top, text(format!("{} · {}", c.kind, c.target())).size(11).style(text::secondary)].spacing(3);
        match self.tests.get(&c.name) {
            Some(Status::Running(_)) => card = card.push(text(fl!("database-testing")).size(12).style(text::secondary)),
            Some(Status::Done(result)) => card = card.push(result_line(result)),
            None => {}
        }
        let name = c.name.clone();
        let head = context_area(
            button(card).style(tea_core::style::card).padding([8, 10]).width(Fill).on_press(Message::Toggle(c.name.clone())),
            move |at| Message::Menu { name: name.clone(), at },
        );
        let mut out = column![head].spacing(4);
        if let Some(asking) = self.asking.as_ref().filter(|a| a.name == c.name) {
            let input = text_input(&fl!("database-password"), asking.password.reveal())
                .id(PASSWORD_ID)
                .secure(true)
                .on_input(|s| Message::Password(Secret::new(s)))
                .on_submit(Message::PasswordDone)
                .size(13)
                .padding(6);
            let buttons = row![
                button(text(fl!("database-connect")).size(12)).on_press(Message::PasswordDone),
                button(text(fl!("database-cancel")).size(12)).style(button::text).on_press(Message::PasswordCancel),
            ]
            .spacing(6);
            out = out.push(column![text(fl!("database-ask-password")).size(12), input, buttons].spacing(6).padding([4, 10]));
        } else if let Some(tree) = tree {
            let name = c.name.clone();
            out = out.push(container(tree.view().map(move |m| Message::Tree(name.clone(), m))).padding(iced::Padding { left: 8.0, ..iced::Padding::ZERO }));
        }
        out.into()
    }

    /// Manda `value` ao processo desta conexão, subindo-o antes se preciso.
    fn request(&mut self, name: &str, role: Role, value: Value, job: Job) -> Task<Message> {
        if let Some(i) = self.links.iter().position(|l| l.name == name && l.role == role) {
            if self.links[i].session.is_some() { self.send(i, value, job) } else { self.links[i].queue.push((value, job)) }
            return Task::none();
        }
        let Some(c) = self.find(name).cloned() else { return Task::none() };
        let typed = self.passwords.get(&c.account()).cloned();
        if c.kind != Kind::Sqlite && c.password == PasswordFrom::Ask && typed.is_none() {
            if self.asking.as_ref().is_none_or(|a| a.name != name) {
                self.drop_asking();
                self.asking = Some(Asking { name: name.into(), password: Secret::default(), queue: Vec::new() });
            }
            if let Some(a) = &mut self.asking {
                a.queue.push((role, value, job));
            }
            return iced::widget::operation::focus(PASSWORD_ID);
        }
        let link = self.next_run();
        self.links.push(Link { id: link, name: name.into(), role, session: None, jobs: HashMap::new(), queue: vec![(value, job)] });
        background(move || secret::resolve(&c, typed.as_ref())).map(move |result| Message::Unlocked { link, result })
    }

    fn send(&mut self, link: usize, value: Value, job: Job) {
        let link = &mut self.links[link];
        let Some(session) = &mut link.session else { return };
        let query = value["op"] == "query";
        let id = session.send(value);
        if let Job::Page(run) = job
            && query
            && let Some(r) = self.results.iter_mut().find(|r| r.id == run)
        {
            r.query = Some(id);
        }
        link.jobs.insert(id, job);
    }

    fn drop_asking(&mut self) {
        if let Some(a) = self.asking.take() {
            for (_, _, job) in a.queue {
                self.job_failed(&a.name, job, &Problem::Code(codes::CANCELLED.into()));
            }
        }
    }

    fn unlocked(&mut self, link: u64, result: Result<Option<Secret>, Problem>) -> Task<Message> {
        let Some(i) = self.links.iter().position(|l| l.id == link) else { return Task::none() };
        let Some(c) = self.find(&self.links[i].name).cloned() else { return Task::none() };
        let opened = result.and_then(|password| Session::open(client::host()?, &c.request(password.as_ref())));
        self.attach(i, opened)
    }

    fn attach(&mut self, i: usize, opened: Result<(Session, iced::futures::channel::mpsc::UnboundedReceiver<Event>), Problem>) -> Task<Message> {
        let link = self.links[i].id;
        match opened {
            Ok((session, events)) => {
                self.links[i].session = Some(session);
                for (value, job) in std::mem::take(&mut self.links[i].queue) {
                    self.send(i, value, job);
                }
                Task::run(events, move |event| Message::Host { link, event })
            }
            Err(p) => {
                self.link_failed(link, &p);
                Task::none()
            }
        }
    }

    /// O processo não serve mais: tudo que esperava por ele falhou com `p`.
    fn link_failed(&mut self, link: u64, p: &Problem) {
        let Some(i) = self.links.iter().position(|l| l.id == link) else { return };
        let link = self.links.remove(i);
        for job in link.jobs.into_values().chain(link.queue.into_iter().map(|(_, job)| job)) {
            self.job_failed(&link.name, job, p);
        }
    }

    fn job_failed(&mut self, name: &str, job: Job, p: &Problem) {
        match job {
            Job::Tables => {
                if let Some(t) = self.trees.get_mut(name) {
                    t.tables = Load::Failed(p.clone());
                }
            }
            Job::Columns { schema, table } => {
                if let Some(t) = self.trees.get_mut(name) {
                    t.set_details(&schema, &table, Err(p.clone()));
                }
            }
            Job::Page(run) => {
                if let Some(r) = self.results.iter_mut().find(|r| r.id == run) {
                    r.failed(p.clone());
                }
            }
            Job::Nothing => {}
        }
    }

    fn host_event(&mut self, link: u64, event: Event, ctx: &mut Context) -> Task<Message> {
        let Some(i) = self.links.iter().position(|l| l.id == link) else { return Task::none() };
        let (id, reply) = match event {
            Event::Reply(id, reply) => (id, reply),
            Event::Ended => {
                self.link_failed(link, &Problem::Host(String::new()));
                return Task::none();
            }
        };
        let name = self.links[i].name.clone();
        if id == session::CONNECT {
            if let Reply::Failed(p) = reply {
                // Uma senha digitada errada não fica: a próxima vez pergunta de novo.
                if let Some(account) = self.find(&name).map(Connection::account) {
                    self.passwords.remove(&account);
                }
                self.link_failed(link, &p);
            }
            return Task::none();
        }
        let Some(job) = self.links[i].jobs.remove(&id) else { return Task::none() };
        match (job, reply) {
            (job, Reply::Failed(p)) => {
                let lost = matches!(&p, Problem::Code(c) if c == codes::LOST);
                self.job_failed(&name, job, &p);
                if lost {
                    // O próximo pedido conecta de novo.
                    self.link_failed(link, &p);
                }
            }
            (Job::Tables, Reply::Other(v)) => {
                if let Some(c) = self.find(&name).cloned()
                    && let Some(t) = self.trees.get_mut(&name)
                {
                    t.set_tables(&v, &c);
                }
            }
            (Job::Columns { schema, table }, Reply::Other(v)) => {
                if let Some(t) = self.trees.get_mut(&name) {
                    t.set_details(&schema, &table, Ok(&v));
                }
            }
            (Job::Page(run), Reply::Page(page)) => {
                let Some(r) = self.results.iter_mut().find(|r| r.id == run) else { return Task::none() };
                let next = r.page(&page);
                return self.after_page(&name, next, ctx);
            }
            _ => {}
        }
        Task::none()
    }

    fn after_page(&mut self, name: &str, next: Next, ctx: &mut Context) -> Task<Message> {
        match next {
            Next::Nothing => {}
            Next::More => return self.ask_page(name),
            Next::Saved { path, rows, complete, cut } => {
                ctx.notify(results::saved_text(&path, rows, complete, cut));
                ctx.files_changed();
            }
            Next::SaveFailed(e) => ctx.notify(fl!("database-save-failed", error = e)),
        }
        Task::none()
    }

    fn result(&mut self, name: &str) -> Option<&mut Run> {
        self.results.iter_mut().find(|r| r.connection == name)
    }

    fn ask_page(&mut self, name: &str) -> Task<Message> {
        let Some((run, Some(query))) = self.result(name).map(|r| (r.id, r.query)) else { return Task::none() };
        // O processo pode ter morrido: subir outro não traria o resto do resultado.
        if !self.links.iter().any(|l| l.name == name && l.role == Role::Query) {
            self.job_failed(name, Job::Page(run), &Problem::Code(codes::CLOSED.into()));
            return Task::none();
        }
        let ask = self.request(name, Role::Query, json!({ "op": "more", "query": query }), Job::Page(run));
        Task::batch([ask, self.tick()])
    }

    /// O relógio de uma consulta rodando.
    fn tick(&mut self) -> Task<Message> {
        if self.ticking {
            return Task::none();
        }
        self.ticking = true;
        later(Duration::from_millis(200), Message::Tick)
    }

    /// Roda `sql`, ou pergunta antes se ele pode estragar algo.
    fn check_and_run(&mut self, name: &str, sql: &str, ctx: &mut Context) -> Task<Message> {
        let Some(c) = self.find(name) else { return Task::none() };
        let danger = if c.read_only { None } else { sql::danger(sql, c.kind) };
        let Some(danger) = danger else { return self.start(name, sql, ctx) };
        let title = match danger {
            sql::Danger::NoWhere => fl!("database-danger-where", name = name.to_string()),
            sql::Danger::Drop => fl!("database-danger-drop", name = name.to_string()),
        };
        let lines = sql.lines().count();
        let mut shown = sql.lines().take(ASK_LINES).collect::<Vec<_>>().join("\n");
        if lines > ASK_LINES {
            shown.push('\n');
            shown.push_str(&fl!("database-danger-more", count = (lines - ASK_LINES)));
        }
        ctx.show_dialog(
            Dialog::new(title, shown)
                .button(fl!("database-run"), ButtonKind::Danger, Message::Run { name: name.into(), sql: sql.into() })
                .cancel(fl!("database-cancel")),
        );
        Task::none()
    }

    fn start(&mut self, name: &str, sql: &str, ctx: &mut Context) -> Task<Message> {
        let Some(read_only) = self.find(name).map(|c| c.read_only) else { return Task::none() };
        self.shown = Some(name.into());
        ctx.show_panel(RESULTS);
        if self.result(name).is_some_and(|r| r.busy()) {
            ctx.notify(fl!("database-busy", name = name.to_string()));
            return Task::none();
        }
        let run = self.next_run();
        self.results.retain(|r| r.connection != name);
        self.results.push(Run::new(run, name.into(), sql.into(), read_only));
        let ask = self.request(name, Role::Query, json!({ "op": "query", "sql": sql, "page": results::PAGE }), Job::Page(run));
        if self.asking.is_some() {
            ctx.show_panel(PANEL);
        }
        Task::batch([ask, self.tick()])
    }

    /// A conexão de um arquivo: a escolhida para ele, ou a única que existe.
    fn connection_for(&self, file: Option<&Path>) -> Option<&Connection> {
        self.files.get(file).and_then(|n| self.find(n)).or_else(|| if let [only] = &self.list[..] { Some(only) } else { None })
    }

    fn run_editor(&mut self, editor: EditorText, ctx: &mut Context) -> Task<Message> {
        let is_sql = editor.path.as_ref().is_none_or(|p| is_sql(p));
        if !is_sql && editor.selection.is_none() {
            ctx.notify(fl!("database-not-sql"));
            return Task::none();
        }
        let Some(c) = self.connection_for(editor.path.as_deref()) else {
            if self.list.is_empty() {
                ctx.show_panel(PANEL);
                ctx.notify(fl!("database-empty"));
            } else {
                self.pick(ctx, |name| Message::LinkAndRun { name, editor: editor.clone() });
            }
            return Task::none();
        };
        let (name, kind) = (c.name.clone(), c.kind);
        let sql = match &editor.selection {
            Some(s) => sql::selected(s, kind),
            None => sql::at_cursor(&editor.text, kind, editor.line, editor.column),
        };
        let Some(sql) = sql.map(str::to_string) else {
            ctx.notify(fl!("database-no-statement"));
            return Task::none();
        };
        self.check_and_run(&name, &sql, ctx)
    }

    fn pick(&self, ctx: &mut Context, message: impl Fn(String) -> Message) {
        let mut pick = Pick::new(fl!("database-pick"));
        for c in &self.list {
            let symbol = if c.read_only { Icon::Lock } else { Icon::Database };
            pick = pick.item(Some(symbol), c.name.clone(), format!("{} · {}", c.kind, c.target()), message(c.name.clone()));
        }
        ctx.pick(pick);
    }

    /// A conexão do `.sql` ativo, sempre à vista na barra de status.
    fn show_status(&self, ctx: &mut Context) {
        let item = self.active.as_deref().filter(|p| is_sql(p)).map(|p| {
            let text = match self.connection_for(Some(p)) {
                Some(c) if c.read_only => c.name.clone(),
                Some(c) => format!("{} ({})", c.name, fl!("database-writes")),
                None => fl!("database-no-connection"),
            };
            StatusItem { icon: Icon::Database, text, tip: fl!("database-pick"), command: "database.pick".into() }
        });
        ctx.status_item(item);
    }

    /// Fecha os processos de uma conexão. Uma consulta rodando é cancelada.
    fn disconnect(&mut self, name: &str) {
        let closed = Problem::Code(codes::CLOSED.into());
        while let Some(id) = self.links.iter().find(|l| l.name == name).map(|l| l.id) {
            self.link_failed(id, &closed);
        }
        if self.asking.as_ref().is_some_and(|a| a.name == name) {
            self.drop_asking();
        }
        if let Some(t) = self.trees.get_mut(name) {
            t.reset();
            t.open = false;
        }
    }

    /// A conexão mudou, ou saiu (`new: None`): o que estava aberto era do endereço antigo.
    fn forget(&mut self, old: &str, new: Option<&str>) {
        self.disconnect(old);
        self.agents.forget(old);
        self.trees.remove(old);
        if new != Some(old) {
            self.files.renamed(old, new);
            self.results.retain(|r| r.connection != old);
            self.shown = self.shown.take().filter(|s| s != old);
        }
    }

    fn load_tables(&mut self, name: &str) -> Task<Message> {
        if let Some(t) = self.trees.get_mut(name) {
            t.tables = Load::Loading;
        }
        self.request(name, Role::Tree, json!({ "op": "tables" }), Job::Tables)
    }

    fn on_tree(&mut self, name: String, msg: tree::Msg, ctx: &mut Context) -> Task<Message> {
        let Some(t) = self.trees.get_mut(&name) else { return Task::none() };
        match msg {
            tree::Msg::Schema(s) => t.toggle_schema(s),
            tree::Msg::Filter(f) => t.set_filter(f),
            tree::Msg::Retry => return self.load_tables(&name),
            tree::Msg::Table { schema, table } => {
                if t.toggle_table(schema.clone(), table.clone()) {
                    let ask = json!({ "op": "columns", "schema": schema, "table": table });
                    return self.request(&name, Role::Tree, ask, Job::Columns { schema, table });
                }
            }
            tree::Msg::TableMenu { schema, table, at } => ctx.show_menu(
                Menu::new(at)
                    .item(Some(Icon::Table), fl!("database-browse-rows"), Message::Browse { name, schema, table: table.clone() })
                    .item(Some(Icon::Copy), fl!("database-copy-name"), Message::CopyName(table)),
            ),
        }
        Task::none()
    }

    fn on_result(&mut self, name: String, msg: results::Msg) -> Task<Message> {
        let font_size = self.font_size.max(8.0);
        let Some(r) = self.result(&name) else { return Task::none() };
        match msg {
            results::Msg::Cancel => {
                if !r.cancel() {
                    return Task::none();
                }
                let (run, query) = (r.id, r.query);
                let Some(query) = query.filter(|_| self.links.iter().any(|l| l.name == name && l.role == Role::Query)) else {
                    // Ainda esperando a senha: não há nada rodando no banco.
                    self.drop_asking();
                    if let Some(id) = self.links.iter().find(|l| l.name == name && l.role == Role::Query).map(|l| l.id) {
                        self.link_failed(id, &Problem::Code(codes::CANCELLED.into()));
                    }
                    return Task::none();
                };
                let ask = self.request(&name, Role::Query, json!({ "op": "cancel", "query": query }), Job::Nothing);
                Task::batch([ask, later(CANCEL_WAIT, Message::CancelLate { name, run })])
            }
            results::Msg::More => if r.ask_more() { self.ask_page(&name) } else { Task::none() },
            results::Msg::Save(format) => {
                let (run, file, root) = (r.id, r.file_name(format), self.root.clone());
                Task::future(async move {
                    let dialog = rfd::AsyncFileDialog::new().set_directory(root).set_file_name(file);
                    let path = dialog.add_filter(format.extension(), &[format.extension()]).save_file().await?.path().to_path_buf();
                    Some(Message::SaveTo { name, run, format, path })
                })
                .and_then(Task::done)
            }
            results::Msg::Grid(m) => r.grid(m, font_size).map(move |m| Message::Result(name.clone(), results::Msg::Grid(m))),
        }
    }

    fn view_results(&self) -> Element<'_, Message> {
        let Some(run) = self.shown.as_ref().and_then(|s| self.results.iter().find(|r| r.connection == *s)) else {
            return container(text(fl!("database-no-results")).size(13).style(text::secondary)).padding(12).into();
        };
        let name = run.connection.clone();
        let theme = self.theme.clone().unwrap_or(Theme::Dark);
        // O tamanho só chega com a aparência; com zero, as linhas não teriam altura.
        let view = run.view(self.font.font, self.font_size.max(8.0), &theme).map(move |m| Message::Result(name.clone(), m));
        if self.results.len() < 2 {
            return view;
        }
        let tabs = self.results.iter().map(|r| {
            let kind = if r.connection == run.connection { tea_core::style::Tab::Shown } else { tea_core::style::Tab::Idle };
            let label = text(r.connection.as_str()).size(12);
            button(label).style(move |t, s| tea_core::style::tab(t, s, kind)).padding([3, 10]).on_press(Message::Show(r.connection.clone())).into()
        });
        column![container(row(tabs).spacing(4)).padding(iced::Padding { top: 6.0, left: 8.0, ..iced::Padding::ZERO }), view].into()
    }

    fn view_panel(&self) -> Element<'_, Message> {
        let mut out: Column<'_, Message> = column![].spacing(8).padding(12).width(Fill);
        out = out.push(self.view_agent_requests().map(|e| e.map(Message::Agent)));
        if let Some(e) = &self.broken {
            out = out.push(text(fl!("database-error-file", error = e.clone())).size(12).style(text::danger).width(Fill));
            out = out.push(text(self.store.path().display().to_string()).size(11).style(text::secondary).width(Fill));
        } else if self.list.is_empty() {
            out = out.push(text(fl!("database-empty")).size(13).width(Fill));
            out = out.push(button(text(fl!("database-new")).size(12)).on_press(Message::New));
            out = out.push(text(fl!("database-empty-note")).size(12).style(text::secondary).width(Fill));
        } else {
            let title = text(fl!("database-connections")).size(12).style(text::secondary).width(Fill);
            out = out.push(row![title, icon_button(Icon::Add, fl!("database-new"), Some(Message::New))].align_y(iced::Center));
            for c in &self.list {
                out = out.push(self.card(c));
            }
        }
        out = out.push(self.view_agent_log().map(|e| e.map(Message::Agent)));
        tea_core::style::scrollable(out).height(Fill).into()
    }
}

fn is_sql(path: &Path) -> bool {
    path.extension().is_some_and(|e| e.eq_ignore_ascii_case("sql"))
}

fn ask_discard(next: Option<Form>, ctx: &mut Context) {
    ctx.show_dialog(
        Dialog::new(fl!("database-discard-title"), fl!("database-discard-detail"))
            .button(fl!("database-discard"), ButtonKind::Danger, Message::Discard(next.map(Box::new)))
            .cancel(fl!("database-keep-editing")),
    );
}

impl Extension for DatabaseExtension {
    type Message = Message;

    fn id(&self) -> &'static str {
        "database"
    }

    fn activate(&mut self, ctx: &mut Context) -> Task<Message> {
        self.store = Store::new(Store::default_path().unwrap_or_default());
        ctx.register_panel_hidden(PANEL, fl!("database-panel"), Slot::Left);
        ctx.panel_icon(PANEL, Icon::Database);
        ctx.register_panel_hidden(RESULTS, fl!("database-results"), Slot::Bottom);
        ctx.panel_icon(RESULTS, Icon::Table);
        ctx.register_command("database.focus", fl!("cmd-database-focus"));
        ctx.register_command("database.new", fl!("cmd-database-new"));
        ctx.register_command("database.run", fl!("cmd-database-run"));
        ctx.register_command("database.cancel", fl!("cmd-database-cancel"));
        ctx.register_command("database.pick", fl!("cmd-database-pick"));
        ctx.file_action(FileAction {
            extensions: vec!["sql".into()],
            icon: Icon::DebugContinue,
            tip: fl!("cmd-database-run"),
            command: "database.run".into(),
            panel: None,
        });
        self.root = ctx.root().to_path_buf();
        self.files = Links::load(tea_core::os::project_state_file("database", ctx.root()));
        self.agents.log = agents::log::Log::load(tea_core::os::project_state_file("database-agents", ctx.root()).map(|p| p.with_extension("jsonl")));
        self.reload();
        Task::none()
    }

    fn on_event(&mut self, event: &CoreEvent, ctx: &mut Context) -> Task<Message> {
        match event {
            CoreEvent::PanelShown(PANEL) => self.reload(),
            CoreEvent::EditorTabs { active, .. } => self.form_active = *active == Some(FORM_TAB),
            CoreEvent::EditorTabClose { key: FORM_TAB } => self.ask_close(ctx),
            CoreEvent::ActiveFileChanged(path) => {
                self.active = path.clone();
                self.show_status(ctx);
            }
            CoreEvent::Appearance { theme, font_size, code_font } => {
                self.theme = Some(theme.clone());
                self.font_size = *font_size;
                self.font = *code_font;
            }
            CoreEvent::EditorText(editor) => return self.run_editor(editor.clone(), ctx),
            _ => {}
        }
        Task::none()
    }

    fn on_command(&mut self, command: &str, ctx: &mut Context) -> Task<Message> {
        match command {
            "database.focus" => {
                self.reload();
                ctx.show_panel(PANEL);
                Task::none()
            }
            "database.new" => self.open_form(Form::new(), ctx),
            "database.run" => {
                self.reload();
                ctx.read_editor();
                Task::none()
            }
            "database.cancel" => match self.shown.clone() {
                Some(name) => self.on_result(name, results::Msg::Cancel),
                None => Task::none(),
            },
            "database.pick" => {
                self.reload();
                let file = ctx.active_file().map(Path::to_path_buf);
                if self.list.is_empty() {
                    ctx.show_panel(PANEL);
                } else {
                    self.pick(ctx, |name| Message::Link { name, file: file.clone() });
                }
                Task::none()
            }
            _ => Task::none(),
        }
    }

    fn update(&mut self, message: Message, ctx: &mut Context) -> Task<Message> {
        match message {
            Message::New => return self.open_form(Form::new(), ctx),
            Message::Edit(name) => {
                self.reload();
                if let Some(c) = self.find(&name).cloned() {
                    return self.open_form(Form::edit(c), ctx);
                }
            }
            Message::Duplicate(name) => {
                if let Some(form) = self.copy_of(&name) {
                    return self.open_form(form, ctx);
                }
            }
            Message::Menu { name, at } => ctx.show_menu(
                Menu::new(at)
                    .item(Some(Icon::NewFile), fl!("database-new-query"), Message::NewQuery(name.clone()))
                    .item(Some(Icon::Refresh), fl!("database-refresh"), Message::Refresh(name.clone()))
                    .item(Some(Icon::DebugStop), fl!("database-disconnect"), Message::Disconnect(name.clone()))
                    .separator()
                    .item(Some(Icon::DebugContinue), fl!("database-test"), Message::Test(name.clone()))
                    .item(Some(Icon::Edit), fl!("database-edit"), Message::Edit(name.clone()))
                    .item(Some(Icon::Copy), fl!("database-duplicate"), Message::Duplicate(name.clone()))
                    .separator()
                    .danger(Some(Icon::Trash), fl!("database-delete"), Message::AskDelete(name)),
            ),
            Message::AskDelete(name) => ctx.show_dialog(
                Dialog::new(fl!("database-delete-title", name = name.clone()), fl!("database-delete-detail"))
                    .button(fl!("database-delete"), ButtonKind::Danger, Message::Delete(name))
                    .cancel(fl!("database-cancel")),
            ),
            Message::Delete(name) => {
                let Some(c) = self.find(&name).cloned() else { return Task::none() };
                if let Err(e) = self.store.remove(&name) {
                    ctx.notify(problem_text(&Problem::File(e)));
                    return Task::none();
                }
                if self.form.as_ref().and_then(Form::original).is_some_and(|o| o.name == name) {
                    self.close_form(ctx);
                }
                self.forget(&name, None);
                self.reload();
                self.show_status(ctx);
                let store = self.store.clone();
                return background(move || forget_unused(&store, &c)).map(Message::Deleted);
            }
            Message::Deleted(Err(e)) => ctx.notify(fl!("database-password-left", error = problem_text(&e))),
            Message::Deleted(Ok(())) => {}
            Message::Test(name) => {
                let Some(c) = self.find(&name).cloned() else { return Task::none() };
                // Sem senha para usar, quem pergunta é o formulário.
                if c.kind != Kind::Sqlite && c.password == PasswordFrom::Ask {
                    return self.open_form(Form::edit(c), ctx);
                }
                let run = self.next_run();
                self.tests.insert(name.clone(), Status::Running(run));
                return background(move || run_test(&c, None)).map(move |result| Message::Tested { name: name.clone(), run, result });
            }
            Message::Tested { name, run, result } => {
                if let Some(status @ Status::Running(_)) = self.tests.get_mut(&name)
                    && matches!(status, Status::Running(r) if *r == run)
                {
                    *status = Status::Done(result);
                }
            }
            Message::Form(msg) => return self.on_form(msg, ctx),
            Message::Saved { run, result } => {
                self.reload();
                let Some(form) = self.form.as_mut().filter(|f| f.is_saving(run)) else { return Task::none() };
                match result {
                    Ok(()) => {
                        let name = form.connection().name;
                        let old = form.original().map(|o| o.name.clone());
                        // O resultado anterior pode ser de outro endereço.
                        match form.last_test() {
                            Some(t) => drop(self.tests.insert(name.clone(), Status::Done(Ok(t)))),
                            None => drop(self.tests.remove(&name)),
                        }
                        if let Some(old) = old {
                            self.forget(&old, Some(&name));
                        }
                        self.drop_form(true);
                        self.close_form(ctx);
                        self.show_status(ctx);
                        ctx.show_panel(PANEL);
                    }
                    Err(e) => form.failed(e),
                }
            }
            Message::Toggle(name) => {
                let t = self.trees.entry(name.clone()).or_default();
                t.open = !t.open;
                if t.open && matches!(t.tables, Load::Idle | Load::Failed(_)) {
                    return self.load_tables(&name);
                }
            }
            Message::Tree(name, msg) => return self.on_tree(name, msg, ctx),
            Message::Refresh(name) => {
                let t = self.trees.entry(name.clone()).or_default();
                t.reset();
                t.open = true;
                return self.load_tables(&name);
            }
            Message::Disconnect(name) => self.disconnect(&name),
            Message::CopyName(name) => ctx.copy_text(name),
            Message::Browse { name, schema, table } => {
                let Some(kind) = self.find(&name).map(|c| c.kind) else { return Task::none() };
                let sql = format!("select * from {}.{}", sql::quote(&schema, kind), sql::quote(&table, kind));
                return self.start(&name, &sql, ctx);
            }
            Message::Password(p) => {
                if let Some(a) = &mut self.asking {
                    a.password = p;
                }
            }
            Message::PasswordDone => {
                let Some(a) = self.asking.take() else { return Task::none() };
                let Some(account) = self.find(&a.name).map(Connection::account) else { return Task::none() };
                self.passwords.insert(account, a.password);
                return Task::batch(a.queue.into_iter().map(|(role, value, job)| self.request(&a.name, role, value, job)).collect::<Vec<_>>());
            }
            Message::PasswordCancel => {
                if let Some(t) = self.asking.as_ref().and_then(|a| self.trees.get_mut(&a.name)) {
                    t.open = false;
                }
                self.drop_asking();
            }
            Message::Unlocked { link, result } => return self.unlocked(link, result),
            Message::Host { link, event } => return self.host_event(link, event, ctx),
            Message::NewQuery(name) => {
                let root = self.root.clone();
                return Task::future(async move {
                    let dialog = rfd::AsyncFileDialog::new().set_directory(root).set_file_name("query.sql");
                    let path = dialog.add_filter("sql", &["sql"]).save_file().await?.path().to_path_buf();
                    Some(Message::QueryFile { name, path })
                })
                .and_then(Task::done);
            }
            Message::QueryFile { name, path } => {
                // Um arquivo que já existe só é aberto, mesmo que o diálogo tenha falado em substituir.
                match std::fs::OpenOptions::new().write(true).create_new(true).open(&path) {
                    Err(e) if e.kind() != std::io::ErrorKind::AlreadyExists => ctx.notify(fl!("database-save-failed", error = e.to_string())),
                    _ => {
                        self.files.set(Some(&path), &name);
                        ctx.files_changed();
                        ctx.open_file(path);
                    }
                }
            }
            Message::Link { name, file } => {
                self.files.set(file.as_deref(), &name);
                self.show_status(ctx);
            }
            Message::LinkAndRun { name, editor } => {
                self.files.set(editor.path.as_deref(), &name);
                self.show_status(ctx);
                return self.run_editor(editor, ctx);
            }
            Message::Run { name, sql } => return self.start(&name, &sql, ctx),
            Message::Result(name, msg) => return self.on_result(name, msg),
            Message::Show(name) => self.shown = Some(name),
            Message::SaveTo { name, run, format, path } => {
                let Some(r) = self.result(&name).filter(|r| r.id == run) else { return Task::none() };
                let next = r.save(path, format);
                return self.after_page(&name, next, ctx);
            }
            Message::CancelLate { name, run } => {
                // O banco não obedeceu: encerra o processo.
                let stuck = self.result(&name).is_some_and(|r| r.id == run && r.cancelling());
                if let Some(link) = self.links.iter_mut().find(|l| stuck && l.name == name && l.role == Role::Query) {
                    if let Some(session) = &mut link.session {
                        session.kill();
                    }
                    let id = link.id;
                    self.link_failed(id, &Problem::Code(codes::CANCELLED.into()));
                }
            }
            Message::Agent(msg) => return self.on_agent(msg, ctx),
            Message::Tick => {
                self.ticking = false;
                if self.results.iter().any(Run::busy) {
                    return self.tick();
                }
            }
            Message::Discard(None) => self.close_form(ctx),
            Message::Discard(Some(form)) => return self.replace_form(*form, ctx),
        }
        Task::none()
    }

    fn view(&self, panel: PanelId) -> Element<'_, Message> {
        if panel == RESULTS { self.view_results() } else { self.view_panel() }
    }

    fn tab_view(&self, key: u64) -> Option<Element<'_, Message>> {
        if key != FORM_TAB {
            return None;
        }
        self.form.as_ref().map(|f| f.view().map(Message::Form))
    }

    fn subscription(&self) -> Subscription<Message> {
        let mut all = Vec::new();
        if self.form.is_some() && self.form_active {
            all.push(form::tab_keys().map(Message::Form));
        }
        if !self.root.as_os_str().is_empty() {
            all.push(Subscription::run_with(self.root.clone(), agents::watch).map(|e| Message::Agent(agents::panel::Msg::Event(e))));
        }
        Subscription::batch(all)
    }
}

#[cfg(test)]
mod tests;
