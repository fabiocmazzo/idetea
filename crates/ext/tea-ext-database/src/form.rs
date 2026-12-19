//! O formulário de uma conexão.

use iced::widget::{Column, button, column, container, pick_list, row, text, text_input, toggler};
use iced::{Element, Fill, Subscription, Task, keyboard};

use crate::client::{Problem, Tested};
use crate::connection::{Access, Connection, Kind, PasswordFrom, Tls, is_local};
use crate::secret::Secret;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Url,
    Name,
    Path,
    Host,
    Port,
    Database,
    User,
    Env,
    Password,
    Ca,
}

impl Field {
    fn id(self) -> String {
        format!("database-form-{self:?}")
    }
}

#[derive(Debug, Clone)]
pub enum Msg {
    Kind(Kind),
    Edit(Field, String),
    PasteUrl(String),
    ApplyUrl,
    Password(Secret),
    PasswordFrom(PasswordFrom),
    Tls(Tls),
    ReadOnly(bool),
    Agents(Access),
    Browse(Field),
    Picked(Field, String),
    Tab { back: bool },
    /// O campo com o foco, e para que lado ir.
    FocusFrom { field: Field, back: bool },
    Test,
    Tested(u64, Result<Tested, Problem>),
    Save,
    Cancel,
}

#[derive(Debug, Clone, Default)]
enum Work {
    #[default]
    Idle,
    Testing(u64),
    Saving(u64),
    Tested(Result<Tested, Problem>),
    Failed(Problem),
}

#[derive(Debug, Clone)]
pub struct Form {
    /// A conexão salva que está sendo editada.
    original: Option<Connection>,
    /// Como o formulário abriu, para saber se algo mudou.
    start: Connection,
    c: Connection,
    port: String,
    url: String,
    bad_url: bool,
    password: Secret,
    /// O TLS foi escolhido, e não deduzido do endereço.
    tls_chosen: bool,
    /// O que falta preencher, com a explicação.
    missing: Vec<(Field, String)>,
    work: Work,
    passed: Option<Tested>,
    /// O pedido e o nome do agente que propôs esta conexão.
    agent: Option<(String, String)>,
}

pub fn focus_first<T: Send + 'static>() -> Task<T> {
    iced::widget::operation::focus(Field::Name.id())
}

/// Tab e Shift+Tab entre os campos.
pub fn tab_keys() -> Subscription<Msg> {
    iced::event::listen_with(|event, _, _| match event {
        iced::Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(keyboard::key::Named::Tab),
            modifiers,
            ..
        }) if !modifiers.control() && !modifiers.alt() && !modifiers.logo() => Some(Msg::Tab { back: modifiers.shift() }),
        _ => None,
    })
}

impl Form {
    fn with(original: Option<Connection>, c: Connection, tls_chosen: bool) -> Self {
        Self {
            original,
            start: c.clone(),
            port: c.port.map(|p| p.to_string()).unwrap_or_default(),
            c,
            url: String::new(),
            bad_url: false,
            password: Secret::default(),
            tls_chosen,
            missing: Vec::new(),
            work: Work::Idle,
            passed: None,
            agent: None,
        }
    }

    pub fn new() -> Self {
        Self::with(None, Connection { host: "localhost".into(), tls: Tls::Off, ..Connection::default() }, false)
    }

    pub fn edit(c: Connection) -> Self {
        Self::with(Some(c.clone()), c, true)
    }

    pub fn copied(c: Connection) -> Self {
        Self::with(None, c, true)
    }

    /// Uma conexão proposta por um agente. O que protege a pessoa vem sempre no padrão, peça ele o que pedir.
    pub fn proposed(c: Connection, request: String, who: String) -> Self {
        let c = Connection { read_only: true, agents: Access::default(), ..c };
        Self { agent: Some((request, who)), ..Self::with(None, c, true) }
    }

    /// O pedido que abriu este formulário.
    pub fn agent(&self) -> Option<&String> {
        self.agent.as_ref().map(|(id, _)| id)
    }

    pub fn title(&self) -> String {
        match &self.original {
            Some(c) => c.name.clone(),
            None => fl!("database-form-new"),
        }
    }

    pub fn original(&self) -> Option<&Connection> {
        self.original.as_ref()
    }

    pub fn password(&self) -> &Secret {
        &self.password
    }

    /// Os dois são o formulário da mesma conexão?
    pub fn same_as(&self, other: &Form) -> bool {
        match (&self.original, &other.original) {
            (Some(a), Some(b)) => a.name == b.name,
            (None, None) => self.start == other.start && self.agent == other.agent,
            _ => false,
        }
    }

    pub fn changed(&self) -> bool {
        self.connection() != self.start || !self.password.is_empty()
    }

    /// O que está preenchido, sem espaços nas pontas.
    pub fn connection(&self) -> Connection {
        let trim = |s: &String| s.trim().to_string();
        let c = &self.c;
        Connection {
            name: trim(&c.name),
            path: trim(&c.path),
            host: trim(&c.host),
            port: self.port.trim().parse().ok(),
            user: trim(&c.user),
            database: trim(&c.database),
            ca: trim(&c.ca),
            password_env: trim(&c.password_env),
            ..c.clone()
        }
    }

    /// Há uma senha no chaveiro que vale para o que está preenchido?
    pub(crate) fn has_stored_password(&self) -> bool {
        self.original.as_ref().is_some_and(|o| o.password == PasswordFrom::Keychain && o.account() == self.connection().account())
    }

    /// O que falta para conectar.
    pub fn check_for_test(&mut self) -> bool {
        let c = self.connection();
        self.missing.clear();
        let mut need = |field, empty: bool| {
            if empty {
                self.missing.push((field, fl!("database-required")));
            }
        };
        if c.kind == Kind::Sqlite {
            need(Field::Path, c.path.is_empty());
        } else {
            need(Field::Host, c.host.is_empty());
            need(Field::User, c.user.is_empty());
            need(Field::Env, c.password == PasswordFrom::Env && c.password_env.is_empty());
            if !self.port.trim().is_empty() && c.port.is_none_or(|p| p == 0) {
                self.missing.push((Field::Port, fl!("database-bad-port")));
            }
        }
        self.missing.is_empty()
    }

    /// O que falta para salvar; `taken` são os nomes em uso.
    pub fn check(&mut self, taken: &[String]) -> bool {
        self.check_for_test();
        let name = self.connection().name;
        if name.is_empty() {
            self.missing.push((Field::Name, fl!("database-required")));
        } else if self.original.as_ref().is_none_or(|o| o.name != name) && taken.contains(&name) {
            self.missing.push((Field::Name, fl!("database-name-taken")));
        }
        self.missing.is_empty()
    }

    pub fn testing(&mut self, run: u64) {
        self.work = Work::Testing(run);
    }

    pub fn saving(&mut self, run: u64) {
        self.work = Work::Saving(run);
    }

    pub fn is_saving(&self, run: u64) -> bool {
        matches!(self.work, Work::Saving(r) if r == run)
    }

    pub fn failed(&mut self, p: Problem) {
        self.work = Work::Failed(p);
    }

    /// O teste que deu certo com o que está sendo salvo, para o painel mostrar.
    pub fn last_test(&self) -> Option<Tested> {
        self.passed.clone()
    }

    /// Algo mudou: o resultado do teste já não fala do que está na tela.
    fn touched(&mut self) {
        if !matches!(self.work, Work::Saving(_)) {
            self.work = Work::Idle;
        }
        self.missing.clear();
        self.passed = None;
    }

    fn guess_tls(&mut self) {
        if !self.tls_chosen {
            self.c.tls = if is_local(self.c.host.trim()) { Tls::Off } else { Tls::Verify };
        }
    }

    fn apply_url(&mut self, text: &str) {
        let Some((c, password)) = Connection::from_url(text) else {
            self.url = text.to_string();
            self.bad_url = true;
            return;
        };
        let name = if self.c.name.trim().is_empty() {
            match c.kind {
                Kind::Sqlite => std::path::Path::new(&c.path).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default(),
                _ if c.database.is_empty() => c.host.clone(),
                _ => c.database.clone(),
            }
        } else {
            self.c.name.clone()
        };
        self.port = c.port.map(|p| p.to_string()).unwrap_or_default();
        self.c = Connection { name, read_only: self.c.read_only, agents: self.c.agents, password: self.c.password, password_env: self.c.password_env.clone(), ..c };
        if let Some(p) = password {
            self.password = p;
            if self.c.password == PasswordFrom::Env {
                self.c.password = PasswordFrom::Keychain;
            }
        }
        self.tls_chosen = true;
        // A URL pode ter a senha: não fica na tela.
        self.url.clear();
        self.bad_url = false;
    }

    /// Os campos na tela, na ordem do Tab.
    fn fields(&self) -> Vec<Field> {
        let mut f = vec![Field::Url, Field::Name];
        if self.c.kind == Kind::Sqlite {
            f.push(Field::Path);
            return f;
        }
        f.extend([Field::Host, Field::Port, Field::Database, Field::User]);
        f.push(if self.c.password == PasswordFrom::Env { Field::Env } else { Field::Password });
        if self.c.tls == Tls::Verify {
            f.push(Field::Ca);
        }
        f
    }

    pub fn update(&mut self, msg: Msg) -> Task<Msg> {
        match msg {
            Msg::Kind(k) => {
                self.c.kind = k;
                self.touched();
            }
            Msg::Edit(field, s) => {
                let slot = match field {
                    Field::Url => {
                        self.bad_url = false;
                        self.url = s;
                        return Task::none();
                    }
                    Field::Name => &mut self.c.name,
                    Field::Path => &mut self.c.path,
                    Field::Host => &mut self.c.host,
                    Field::Port => &mut self.port,
                    Field::Database => &mut self.c.database,
                    Field::User => &mut self.c.user,
                    Field::Env => &mut self.c.password_env,
                    Field::Ca => &mut self.c.ca,
                    Field::Password => return Task::none(),
                };
                *slot = s;
                if field == Field::Host {
                    self.guess_tls();
                }
                self.touched();
            }
            Msg::PasteUrl(s) => {
                self.apply_url(&s);
                self.touched();
            }
            Msg::ApplyUrl => {
                let url = std::mem::take(&mut self.url);
                self.apply_url(&url);
                self.touched();
            }
            Msg::Password(p) => {
                self.password = p;
                self.touched();
            }
            Msg::PasswordFrom(p) => {
                self.c.password = p;
                self.touched();
            }
            Msg::Tls(t) => {
                self.c.tls = t;
                self.tls_chosen = true;
                self.touched();
            }
            Msg::ReadOnly(on) => {
                self.c.read_only = on;
                self.touched();
            }
            Msg::Agents(a) => {
                self.c.agents = a;
            }
            Msg::Browse(field) => {
                return Task::future(async move {
                    let picked = rfd::AsyncFileDialog::new().pick_file().await?;
                    Some(Msg::Picked(field, picked.path().to_string_lossy().into_owned()))
                })
                .and_then(Task::done);
            }
            Msg::Picked(field, path) => return self.update(Msg::Edit(field, path)),
            Msg::Tab { back } => {
                let ask = |field: Field| {
                    iced::widget::operation::is_focused(field.id())
                        .map(move |yes| yes.then_some(Msg::FocusFrom { field, back }))
                        .and_then(Task::done)
                };
                return Task::batch(self.fields().into_iter().map(ask));
            }
            Msg::FocusFrom { field, back } => {
                let fields = self.fields();
                let Some(at) = fields.iter().position(|f| *f == field) else { return Task::none() };
                let next = if back { at + fields.len() - 1 } else { at + 1 } % fields.len();
                return iced::widget::operation::focus(fields[next].id());
            }
            Msg::Tested(run, result) => {
                if matches!(self.work, Work::Testing(r) if r == run) {
                    self.passed = result.as_ref().ok().cloned();
                    self.work = Work::Tested(result);
                }
            }
            Msg::Test | Msg::Save | Msg::Cancel => {}
        }
        Task::none()
    }

    fn input(&self, field: Field, value: &str, placeholder: &str) -> Element<'_, Msg> {
        text_input(placeholder, value).id(field.id()).on_input(move |s| Msg::Edit(field, s)).size(13).padding(7).width(Fill).into()
    }

    /// O nome do campo, o campo e, embaixo, o que falta nele ou uma explicação.
    fn labelled<'a>(&self, fields: &[Field], label: String, control: Element<'a, Msg>, hint: Option<String>) -> Column<'a, Msg> {
        let mut out = column![text(label).size(12).style(text::secondary), control].spacing(4).width(Fill);
        if let Some((_, why)) = self.missing.iter().find(|(f, _)| fields.contains(f)) {
            out = out.push(text(why.clone()).size(11).style(text::danger));
        } else if let Some(hint) = hint {
            out = out.push(text(hint).size(11).style(text::secondary).width(Fill));
        }
        out
    }

    fn file<'a>(&self, field: Field, value: &str, placeholder: &str) -> Element<'a, Msg>
    where
        Self: 'a,
    {
        let input = text_input(placeholder, value).id(field.id()).on_input(move |s| Msg::Edit(field, s)).size(13).padding(7).width(Fill);
        let browse = button(text(fl!("database-browse")).size(12)).style(button::secondary).on_press(Msg::Browse(field));
        row![input, browse].spacing(8).align_y(iced::Center).into()
    }

    fn server_fields<'a>(&'a self, mut out: Column<'a, Msg>) -> Column<'a, Msg> {
        let c = &self.c;
        let host = self.labelled(&[Field::Host], fl!("database-host"), self.input(Field::Host, &c.host, "localhost"), None);
        let port = self.input(Field::Port, &self.port, &c.kind.port().to_string());
        let port = self.labelled(&[Field::Port], fl!("database-port"), port, None).width(120);
        out = out.push(row![host, port].spacing(12));
        let database = self.labelled(&[], fl!("database-database"), self.input(Field::Database, &c.database, &fl!("database-optional")), None);
        let user = self.labelled(&[Field::User], fl!("database-user"), self.input(Field::User, &c.user, ""), None);
        out = out.push(row![database, user].spacing(12));

        let from = pick_list(PasswordChoice::ALL, Some(PasswordChoice(c.password)), |p| Msg::PasswordFrom(p.0)).text_size(13).padding([7, 10]).width(Fill);
        let (value, hint): (Element<'a, Msg>, String) = match c.password {
            PasswordFrom::Env => (self.input(Field::Env, &c.password_env, "DB_PASSWORD"), fl!("database-password-env-hint")),
            kind => {
                let stored = kind == PasswordFrom::Keychain && self.has_stored_password();
                let placeholder = if stored { fl!("database-password-stored") } else { String::new() };
                let input = text_input(&placeholder, self.password.reveal())
                    .id(Field::Password.id())
                    .secure(true)
                    .on_input(|s| Msg::Password(Secret::new(s)))
                    .size(13)
                    .padding(7)
                    .width(Fill);
                let hint = if kind == PasswordFrom::Ask { fl!("database-password-ask-hint") } else { fl!("database-password-keychain-hint") };
                (input.into(), hint)
            }
        };
        out = out.push(self.labelled(&[Field::Env], fl!("database-password"), row![from, value].spacing(12).into(), Some(hint)));

        let tls = pick_list(TlsChoice::ALL, Some(TlsChoice(c.tls)), |t| Msg::Tls(t.0)).text_size(13).padding([7, 10]).width(Fill);
        let hint = match c.tls {
            Tls::Verify => fl!("database-tls-verify-hint"),
            Tls::Unverified => fl!("database-tls-unverified-hint"),
            Tls::Off if is_local(c.host.trim()) => fl!("database-tls-local-hint"),
            Tls::Off => fl!("database-tls-off-hint"),
        };
        out = out.push(self.labelled(&[], fl!("database-tls"), tls.into(), Some(hint)));
        if c.tls == Tls::Verify {
            out = out.push(self.labelled(&[], fl!("database-ca"), self.file(Field::Ca, &c.ca, &fl!("database-optional")), Some(fl!("database-ca-hint"))));
        }
        out
    }

    pub fn view(&self) -> Element<'_, Msg> {
        let c = &self.c;
        let title = if self.original.is_some() { fl!("database-form-edit") } else { fl!("database-form-new") };
        let mut out = column![text(title).size(18)].spacing(14).padding(24).max_width(640).width(Fill);

        if let Some((_, who)) = &self.agent {
            out = out.push(text(fl!("database-form-proposed", who = who.clone())).size(13).style(text::warning).width(Fill));
        }
        let url = text_input("postgres://usuario@servidor:5432/banco", &self.url)
            .id(Field::Url.id())
            .on_input(|s| Msg::Edit(Field::Url, s))
            .on_paste(Msg::PasteUrl)
            .on_submit(Msg::ApplyUrl)
            .size(13)
            .padding(7)
            .width(Fill);
        let mut url = column![text(fl!("database-url")).size(12).style(text::secondary), url].spacing(4);
        url = if self.bad_url {
            url.push(text(fl!("database-bad-url")).size(11).style(text::danger))
        } else {
            url.push(text(fl!("database-url-hint")).size(11).style(text::secondary))
        };
        out = out.push(url);

        let kind = pick_list(Kind::ALL, Some(c.kind), Msg::Kind).text_size(13).padding([7, 10]).width(Fill);
        let kind = self.labelled(&[], fl!("database-kind"), kind.into(), None);
        let name = self.labelled(&[Field::Name], fl!("database-name"), self.input(Field::Name, &c.name, ""), None);
        out = out.push(row![kind, name].spacing(12));
        out = if c.kind == Kind::Sqlite {
            out.push(self.labelled(&[Field::Path], fl!("database-path"), self.file(Field::Path, &c.path, ""), None))
        } else {
            self.server_fields(out)
        };

        let hint = match (c.read_only, c.kind) {
            (false, _) => fl!("database-writes-hint"),
            (true, Kind::Sqlite) => fl!("database-read-only-file-hint"),
            (true, _) => fl!("database-read-only-hint"),
        };
        let read_only = toggler(c.read_only).label(fl!("database-read-only")).text_size(13).spacing(8).on_toggle(Msg::ReadOnly);
        let hint = text(hint).size(11).width(Fill).style(if c.read_only { text::secondary } else { text::warning });
        out = out.push(column![read_only, hint].spacing(4));
        let agents = pick_list(AccessChoice::ALL, Some(AccessChoice(c.agents)), |a| Msg::Agents(a.0)).text_size(13).padding([7, 10]).width(Fill);
        let hint = match c.agents {
            Access::Off => fl!("database-agents-off-hint"),
            Access::Ask => fl!("database-agents-ask-hint"),
            Access::Read if !c.read_only => fl!("database-agents-read-writes-hint"),
            Access::Read => fl!("database-agents-read-hint"),
        };
        out = out.push(self.labelled(&[], fl!("database-agents"), agents.into(), Some(hint)));

        let saving = matches!(self.work, Work::Saving(_));
        let testing = matches!(self.work, Work::Testing(_));
        let label = |s: String| text(s).size(13);
        let buttons = row![
            button(label(fl!("database-save"))).on_press_maybe((!saving).then_some(Msg::Save)),
            button(label(fl!("database-test"))).style(button::secondary).on_press_maybe((!saving && !testing).then_some(Msg::Test)),
            button(label(fl!("database-cancel"))).style(button::text).on_press_maybe((!saving).then_some(Msg::Cancel)),
        ]
        .spacing(8)
        .align_y(iced::Center);
        // Fora da rolagem: com o painel de baixo aberto o formulário não cabe, e uma mudança sem o "Salvar" à vista se perde.
        let foot = column![buttons].spacing(8).padding([12, 24]).max_width(640).width(Fill);
        let foot = match &self.work {
            Work::Idle if !self.missing.is_empty() => foot.push(text(fl!("database-check-fields")).size(12).style(text::danger)),
            Work::Idle => foot,
            Work::Testing(_) => foot.push(text(fl!("database-testing")).size(12).style(text::secondary)),
            Work::Saving(_) => foot.push(text(fl!("database-saving")).size(12).style(text::secondary)),
            Work::Tested(result) => foot.push(crate::result_line(result)),
            Work::Failed(p) => foot.push(text(crate::problem_text(p)).size(12).style(text::danger).width(Fill)),
        };
        column![container(tea_core::style::scrollable(out)).width(Fill).height(Fill), foot].into()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PasswordChoice(PasswordFrom);

impl PasswordChoice {
    const ALL: [Self; 3] = [Self(PasswordFrom::Keychain), Self(PasswordFrom::Ask), Self(PasswordFrom::Env)];
}

impl std::fmt::Display for PasswordChoice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&match self.0 {
            PasswordFrom::Keychain => fl!("database-password-keychain"),
            PasswordFrom::Ask => fl!("database-password-ask"),
            PasswordFrom::Env => fl!("database-password-env"),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct AccessChoice(Access);

impl AccessChoice {
    const ALL: [Self; 3] = [Self(Access::Off), Self(Access::Ask), Self(Access::Read)];
}

impl std::fmt::Display for AccessChoice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&match self.0 {
            Access::Off => fl!("database-agents-off"),
            Access::Ask => fl!("database-agents-ask"),
            Access::Read => fl!("database-agents-read"),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct TlsChoice(Tls);

impl TlsChoice {
    const ALL: [Self; 3] = [Self(Tls::Verify), Self(Tls::Unverified), Self(Tls::Off)];
}

impl std::fmt::Display for TlsChoice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&match self.0 {
            Tls::Verify => fl!("database-tls-verify"),
            Tls::Unverified => fl!("database-tls-unverified"),
            Tls::Off => fl!("database-tls-off"),
        })
    }
}
