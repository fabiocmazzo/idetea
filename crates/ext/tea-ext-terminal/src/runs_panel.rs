//! O painel "Execuções" e o contador da barra de status (RFC 0031). A leitura e a árvore estão em [`crate::runs`].

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};

use iced::futures::channel::mpsc;
use iced::widget::{Space, button, column, container, row, space, text, tooltip};
use iced::{Element, Fill, Subscription, Task, Theme};
use tea_core::icons::{Icon, icon, icon_button};
use tea_core::{ButtonKind, Context, Dialog, PanelId};

use crate::runs::{self, Root, Row, Snapshot};
use crate::{Message, Shown, TerminalExtension};

pub(crate) const RUNS: PanelId = PanelId("runs");
pub(crate) const RUNS_BAR: PanelId = PanelId("runs-bar");

/// Com o painel na tela: CPU, portas e o "fora da árvore".
const DETAIL_EVERY: Duration = Duration::from_millis(1500);
/// Com ele fechado: só a contagem, para a barra de status.
const COUNT_EVERY: Duration = Duration::from_secs(5);
/// Depois de parar: se ainda estiver vivo após isto, o botão vira "Forçar".
const STOP_GRACE: Duration = Duration::from_secs(3);

type Key = (u32, SystemTime);

#[derive(Debug, Clone)]
pub enum RunsMsg {
    Snapshot(Arc<Snapshot>),
    /// SIGTERM nestes processos e nos descendentes deles.
    Stop(Vec<Key>),
    /// Pergunta antes de parar (um grupo inteiro, ou fora da árvore).
    AskStop { keys: Vec<Key>, title: String, text: String },
    /// SIGKILL no que sobrou de um "Parar".
    Kill(Key),
    Copy(String),
    OpenPort(u16),
    Show(u64),
    Toggle,
}

#[derive(Default)]
pub struct RunsState {
    snap: Arc<Snapshot>,
    /// O painel está na tela.
    pub visible: bool,
    /// O que foi parado, quando, e a árvore que recebeu o sinal (para o "Forçar").
    stopping: HashMap<Key, (Instant, Vec<Key>)>,
}

/// O que a thread de leitura precisa; mudar recomeça a thread.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Watch {
    root: std::path::PathBuf,
    roots: Vec<Root>,
    ide: u32,
    detail: bool,
}

impl TerminalExtension {
    /// Os terminais, na ordem das abas.
    pub(crate) fn runs_roots(&self) -> Vec<Root> {
        let mut out = Vec::new();
        let mut add = |term: &iced_term::Terminal, wrapped: bool| {
            if let Some(pid) = term.shell_pid() {
                out.push(Root { term: term.id, pid, hook: self.hook_of(term.id), wrapped });
            }
        };
        for s in &self.shells {
            add(&s.term, false);
        }
        if let Some(t) = &self.task {
            add(&t.term, true);
        }
        for a in &self.agents {
            add(&a.term, true);
        }
        out
    }

    pub(crate) fn runs_subscription(&self) -> Subscription<Message> {
        let roots = self.runs_roots();
        if roots.is_empty() && !self.runs.visible {
            return Subscription::none();
        }
        Subscription::run_with(Watch { root: self.root.clone(), roots, ide: std::process::id(), detail: self.runs.visible }, watch)
    }

    pub(crate) fn runs_update(&mut self, message: RunsMsg, ctx: &mut Context) -> Task<Message> {
        match message {
            RunsMsg::Snapshot(snap) => {
                self.runs.stopping.retain(|k, _| snap.find(*k).is_some());
                self.runs.snap = snap;
            }
            RunsMsg::Stop(keys) => {
                let now = Instant::now();
                for key in keys {
                    let tree = self.runs.snap.subtree(key);
                    runs::signal_all(&tree, false);
                    self.runs.stopping.insert(key, (now, tree));
                }
            }
            RunsMsg::AskStop { keys, title, text } => {
                ctx.show_dialog(
                    Dialog::new(title, text)
                        .button(fl!("runs-stop-confirm"), ButtonKind::Danger, Message::Runs(RunsMsg::Stop(keys)))
                        .cancel(fl!("runs-stop-cancel")),
                );
            }
            RunsMsg::Kill(key) => {
                if let Some((_, tree)) = self.runs.stopping.get(&key) {
                    runs::signal_all(tree, true);
                }
            }
            RunsMsg::Copy(cmd) => return iced::clipboard::write(cmd),
            RunsMsg::OpenPort(port) => {
                if let Err(e) = tea_core::os::open_url(&format!("http://localhost:{port}")) {
                    ctx.notify(fl!("runs-open-failed", error = e.to_string()));
                }
            }
            RunsMsg::Show(id) => return self.update_inner(Message::ShowId(id), ctx),
            RunsMsg::Toggle => ctx.toggle_panel(RUNS),
        }
        Task::none()
    }

    /// O nome da aba do terminal `id`, como no painel do terminal.
    fn runs_label(&self, id: u64) -> String {
        self.all_tabs().into_iter().find(|(_, t)| *t == id).map_or_else(String::new, |(shown, id)| self.tab_label(shown, id))
    }

    pub(crate) fn runs_bar_view(&self) -> Element<'_, Message> {
        let count = self.runs.snap.count;
        if count == 0 {
            return space::horizontal().width(0).into();
        }
        let label = row![icon(Icon::ListTree).size(13), text(fl!("runs-count", count = count)).size(12)].spacing(4).align_y(iced::Center);
        let b = button(label).on_press(Message::Runs(RunsMsg::Toggle)).style(button::text).padding([0, 4]);
        tooltip(b, container(text(fl!("runs-bar-tip")).size(12)).padding([3, 8]).style(container::rounded_box), tooltip::Position::Top).into()
    }

    pub(crate) fn runs_view(&self) -> Element<'_, Message> {
        let snap = &self.runs.snap;
        if !snap.detail {
            return note(fl!("runs-loading"));
        }
        let mut body = column![].spacing(10).padding([6, 10]);
        let mut any = false;
        for g in &snap.groups {
            let (label, kind) = match g.term {
                Some(id) => (self.runs_label(id), self.all_tabs().into_iter().find(|(_, t)| *t == id).map(|(s, _)| s)),
                None => (fl!("runs-closed"), None),
            };
            let empty = g.head.is_none() && g.rows.is_empty() && g.outside.is_empty();
            if empty && !matches!(kind, Some(Shown::Shell(_))) && g.term.is_some() {
                // Uma tarefa ou agente cujo comando já terminou: nada a mostrar.
                continue;
            }
            any |= !empty;
            body = body.push(self.runs_group(g, label));
        }
        if !any {
            return note(fl!("runs-empty"));
        }
        let head = row![
            text(fl!("runs-col-cmd")).size(11).width(Fill),
            text(fl!("runs-col-time")).size(11).width(64),
            text(fl!("runs-col-cpu")).size(11).width(52),
            text(fl!("runs-col-mem")).size(11).width(72),
            Space::new().width(150),
        ]
        .padding([4, 10])
        .spacing(6);
        column![
            container(head).style(|t: &Theme| container::Style::default().color(t.extended_palette().background.base.text.scale_alpha(0.6))),
            tea_core::style::scrollable(body).height(Fill)
        ]
        .into()
    }

    fn runs_group<'a>(&'a self, g: &'a runs::Group, label: String) -> Element<'a, Message> {
        let mut title = row![icon(Icon::Terminal).size(13), text(label.clone()).size(13).font(iced::Font { weight: iced::font::Weight::Bold, ..iced::Font::DEFAULT })]
            .spacing(6)
            .align_y(iced::Center);
        if let Some(h) = &g.head {
            title = title.push(text(short(&h.cmd, 60)).size(12).style(text::secondary));
        }
        title = title.push(space::horizontal());
        if g.rss > 0 {
            title = title.push(text(runs::bytes(g.rss)).size(12).style(text::secondary));
        }
        if let Some(id) = g.term {
            title = title.push(icon_button(Icon::GoToFile, fl!("runs-go"), Some(Message::Runs(RunsMsg::Show(id)))));
        }
        let tops = g.tops();
        if !tops.is_empty() {
            let ask = RunsMsg::AskStop {
                title: fl!("runs-stop-all-title", name = label),
                text: fl!("runs-stop-all-text", count = tops.len()),
                keys: tops,
            };
            title = title.push(icon_button(Icon::DebugStop, fl!("runs-stop-all"), Some(Message::Runs(ask))));
        }
        let mut col = column![title].spacing(2);
        for r in &g.rows {
            col = col.push(self.runs_row(r, false));
        }
        if !g.outside.is_empty() {
            if g.term.is_some() {
                col = col.push(text(fl!("runs-outside")).size(11).style(text::secondary));
            }
            for r in &g.outside {
                col = col.push(self.runs_row(r, true));
            }
        }
        col.into()
    }

    fn runs_row<'a>(&'a self, r: &'a Row, outside: bool) -> Element<'a, Message> {
        let indent = Space::new().width(18.0 + r.depth as f32 * 14.0);
        let label: Element<'_, Message> = match r.about.as_deref().filter(|a| !a.is_empty()) {
            // O motivo que o agente deu, e o comando ao lado, mais apagado.
            Some(about) => row![
                text(short(about, 70)).size(12),
                text(short(&r.cmd, 60)).size(12).font(iced::Font::MONOSPACE).style(text::secondary),
            ]
            .spacing(8)
            .into(),
            None => text(short(&r.cmd, 90)).size(12).font(iced::Font::MONOSPACE).into(),
        };
        let cmd = tooltip(
            label,
            container(text(r.cmd.clone()).size(12)).padding([3, 8]).max_width(700).style(container::rounded_box),
            tooltip::Position::Bottom,
        );
        let cpu = r.cpu.map_or_else(|| "–".to_string(), |c| format!("{c:.0}%"));
        let mut line = row![
            indent,
            container(cmd).width(Fill),
            text(runs::age(r.age)).size(12).width(64),
            text(cpu).size(12).width(52),
            text(runs::bytes(r.rss)).size(12).width(72),
        ]
        .spacing(6)
        .align_y(iced::Center);
        let mut actions = row![].spacing(2).align_y(iced::Center);
        for &port in &r.ports {
            let b = button(text(format!(":{port}")).size(12)).on_press(Message::Runs(RunsMsg::OpenPort(port))).style(button::text).padding([0, 4]);
            actions = actions.push(tooltip(b, container(text(fl!("runs-open-port")).size(12)).padding([3, 8]).style(container::rounded_box), tooltip::Position::Bottom));
        }
        actions = actions.push(icon_button(Icon::Copy, fl!("runs-copy"), Some(Message::Runs(RunsMsg::Copy(r.cmd.clone())))));
        let key = r.key();
        let stop: Element<'_, Message> = match self.runs.stopping.get(&key) {
            Some((since, _)) if since.elapsed() >= STOP_GRACE => button(text(fl!("runs-force")).size(12))
                .on_press(Message::Runs(RunsMsg::Kill(key)))
                .style(button::danger)
                .padding([1, 6])
                .into(),
            Some(_) => text(fl!("runs-stopping")).size(12).style(text::secondary).into(),
            None if outside => icon_button(
                Icon::DebugStop,
                fl!("runs-stop"),
                Some(Message::Runs(RunsMsg::AskStop {
                    keys: vec![key],
                    title: fl!("runs-stop-outside-title"),
                    text: fl!("runs-stop-outside-text", cmd = short(&r.cmd, 80)),
                })),
            ),
            None => icon_button(Icon::DebugStop, fl!("runs-stop"), Some(Message::Runs(RunsMsg::Stop(vec![key])))),
        };
        actions = actions.push(stop);
        line = line.push(container(actions).width(150).align_x(iced::Right));
        line.into()
    }
}

fn note<'a>(s: String) -> Element<'a, Message> {
    container(text(s).size(13).style(text::secondary)).padding(12).into()
}

/// Corta em `max` caracteres, com `…`.
fn short(s: &str, max: usize) -> String {
    if s.chars().count() <= max { s.to_string() } else { format!("{}…", s.chars().take(max - 1).collect::<String>()) }
}

/// Lê de tempos em tempos e manda o retrato. Termina quando a subscription some.
fn watch(w: &Watch) -> mpsc::UnboundedReceiver<Message> {
    let (tx, rx) = mpsc::unbounded();
    let w = w.clone();
    std::thread::spawn(move || {
        let mut sampler = runs::Sampler::with_notes(w.root.clone());
        let mut last_count = None;
        let every = if w.detail { DETAIL_EVERY } else { COUNT_EVERY };
        loop {
            if tx.is_closed() {
                return;
            }
            let snap = sampler.sample(&w.roots, w.ide, w.detail);
            // Sem o painel, só a contagem importa: não redesenha à toa.
            if w.detail || last_count != Some(snap.count) {
                last_count = Some(snap.count);
                if tx.unbounded_send(Message::Runs(RunsMsg::Snapshot(Arc::new(snap)))).is_err() {
                    return;
                }
            }
            let until = Instant::now() + every;
            while Instant::now() < until {
                if tx.is_closed() {
                    return;
                }
                std::thread::sleep(Duration::from_millis(250));
            }
        }
    });
    rx
}
