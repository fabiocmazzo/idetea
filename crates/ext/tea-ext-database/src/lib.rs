//! Banco de dados (RFC 0032). Por enquanto, a entrega 1a: as conexões, as senhas e o teste.
//!
//! O painel lista as conexões; o formulário abre numa aba do editor, que tem espaço. Nada conecta sozinho: só o botão
//! de testar, e num processo à parte (`idetea db-host`).

tea_core::i18n_loader!();
macro_rules! fl {
    ($($t:tt)*) => { tea_core::i18n::fl!(crate::LOADER, $($t)*) };
}

mod client;
mod connection;
mod form;
mod secret;

use std::collections::HashMap;

use iced::futures::channel::oneshot;
use iced::widget::{Column, button, column, row, text};
use iced::{Element, Fill, Subscription, Task, Theme};
use tea_core::icons::{Icon, icon, icon_button};
use tea_core::menu::{Menu, context_area};
use tea_core::{ButtonKind, Context, CoreEvent, Dialog, EditorTab, Extension, PanelId, Slot};
use tea_db_host::codes;

use client::{Problem, Tested};
use connection::{Connection, Kind, PasswordFrom, Store};
use form::Form;
use secret::Secret;

/// O corpo do `idetea db-host`.
pub use tea_db_host::run as run_host;

const PANEL: PanelId = PanelId("database");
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

    fn close_form(&mut self, ctx: &mut Context) {
        self.form = None;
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
        let mut top = row![icon(Icon::Database).size(14), text(c.name.clone()).size(13).width(Fill)].spacing(6).align_y(iced::Center);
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
        context_area(
            button(card).style(tea_core::style::card).padding([8, 10]).width(Fill).on_press(Message::Edit(c.name.clone())),
            move |at| Message::Menu { name: name.clone(), at },
        )
    }

    fn view_panel(&self) -> Element<'_, Message> {
        let mut out: Column<'_, Message> = column![].spacing(8).padding(12).width(Fill);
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
        tea_core::style::scrollable(out).height(Fill).into()
    }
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
        ctx.register_command("database.focus", fl!("cmd-database-focus"));
        ctx.register_command("database.new", fl!("cmd-database-new"));
        self.reload();
        Task::none()
    }

    fn on_event(&mut self, event: &CoreEvent, ctx: &mut Context) -> Task<Message> {
        match event {
            CoreEvent::PanelShown(PANEL) => self.reload(),
            CoreEvent::EditorTabs { active, .. } => self.form_active = *active == Some(FORM_TAB),
            CoreEvent::EditorTabClose { key: FORM_TAB } => self.ask_close(ctx),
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
                self.reload();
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
                        // O resultado anterior pode ser de outro endereço.
                        match form.last_test() {
                            Some(t) => drop(self.tests.insert(name, Status::Done(Ok(t)))),
                            None => drop(self.tests.remove(&name)),
                        }
                        self.close_form(ctx);
                        ctx.show_panel(PANEL);
                    }
                    Err(e) => form.failed(e),
                }
            }
            Message::Discard(None) => self.close_form(ctx),
            Message::Discard(Some(form)) => return self.replace_form(*form, ctx),
        }
        Task::none()
    }

    fn view(&self, _panel: PanelId) -> Element<'_, Message> {
        self.view_panel()
    }

    fn tab_view(&self, key: u64) -> Option<Element<'_, Message>> {
        if key != FORM_TAB {
            return None;
        }
        self.form.as_ref().map(|f| f.view().map(Message::Form))
    }

    fn subscription(&self) -> Subscription<Message> {
        if self.form.is_some() && self.form_active { form::tab_keys().map(Message::Form) } else { Subscription::none() }
    }
}

#[cfg(test)]
mod tests;
