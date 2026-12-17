//! Terminal integrado no painel inferior (alacritty via `iced_term`).
//!
//! O shell só é iniciado quando o painel é aberto pela primeira vez. Com o foco
//! no terminal, Ctrl+letra, F-teclas etc. vão para o shell; atalhos da IDE com
//! Ctrl+Shift continuam valendo (regra aplicada pelo app em todos os painéis).
//!
//! Tarefas (`CoreEvent::RunTask`) rodam num terminal só delas, ao lado do shell: não digitam por cima do que
//! estiver rodando nele. No fim, o código de saída aparece e o terminal espera o Enter para fechar; rodar outra
//! tarefa substitui a anterior. `Ctrl+C` para só o comando (o resto do script continua e mostra o código).
//!
//! Um agente pode pedir um terminal (`agents`): o pedido aparece inteiro no painel e só roda se o usuário permitir.

tea_core::i18n_loader!();
macro_rules! fl {
    ($($t:tt)*) => { tea_core::i18n::fl!(crate::LOADER, $($t)*) };
}

mod activity;
mod agents;
#[cfg(unix)]
mod host;
mod links;
mod saved;
pub mod runs;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod runs_panel;
pub mod tab_commands;
pub mod tab_hooks;
pub mod cli;
mod worktree;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use iced::futures::channel::mpsc;
use iced::widget::{Id, button, column, container, keyed_column, mouse_area, operation, row, scrollable, space, text, text_input};
use iced::{Color, Element, Fill, Font, Subscription, Task, Theme};
use iced_term::actions::Action;
use iced_term::settings::{BackendSettings, FontSettings, Settings, ThemeSettings};
use iced_term::{ColorPalette, Terminal, TerminalView};
use tea_core::icons::{self, Icon};
use tea_core::{Context, CoreEvent, Extension, PanelId, Slot};

const PANEL: PanelId = PanelId("terminal");

/// Roda a tarefa (`$1`), mostra o fim (`$2` código `$3`) e espera o Enter. O `trap` faz o `Ctrl+C` parar só o
/// comando: o shell do script continua para mostrar o código. O comando vai como argumento (sem aspas para
/// escapar) e o `eval` deixa usar `&&`, pipes e variáveis. Se `$4` for um caminho, grava o código ali antes do
/// `read` (o processo não sai, então a IDE lê o arquivo).
#[cfg(unix)]
const TASK_SCRIPT: &str = r#"trap true INT
printf '\033[1m$ %s\033[0m\n' "$1"
( eval "$1" )
c=$?
if [ -n "$4" ]; then
printf '{"format":"idetea-task-status","version":1,"state":"exited","code":%s}\n' "$c" > "$4.tmp" && mv -f "$4.tmp" "$4"
fi
printf '\n\033[2m%s%s%s\033[0m\n' "$2" "$c" "$3"
read _"#;

/// Como o `TASK_SCRIPT`, para o terminal de um agente; antes de mostrar o fim, grava o status `exited` com o código
/// (`$2` o arquivo, `$3` o pid da IDE) pelo mesmo caminho do temporário. `$4` código `$5` é o texto do fim.
#[cfg(unix)]
const AGENT_SCRIPT: &str = r#"trap true INT
printf '\033[1m$ %s\033[0m\n' "$1"
( eval "$1" )
c=$?
printf '{"format":"idetea-terminal-status","version":1,"state":"exited","ide":%s,"code":%s%s}\n' "$3" "$c" "$6" > "$2.tmp" && mv -f "$2.tmp" "$2"
printf '\n\033[2m%s%s%s\033[0m\n' "$4" "$c" "$5"
read _"#;

/// Equivalente do `TASK_SCRIPT` para Windows (PowerShell), lendo os parâmetros das variáveis `IDETEA_*`.
#[cfg(windows)]
const WINDOWS_TASK_SCRIPT: &str = r#"Write-Host "`e[1m$ $($env:IDETEA_CMD)`e[0m"
cmd.exe /C $env:IDETEA_CMD
$c = $LASTEXITCODE
if ($env:IDETEA_STATUS) {
  $json = "{`"format`":`"idetea-task-status`",`"version`":1,`"state`":`"exited`",`"code`":$c}`n"
  [IO.File]::WriteAllText("$($env:IDETEA_STATUS).tmp", $json)
  Move-Item -Force "$($env:IDETEA_STATUS).tmp" $env:IDETEA_STATUS
}
Write-Host "`n`e[2m$($env:IDETEA_BEFORE)$c$($env:IDETEA_AFTER)`e[0m"
[void][Console]::ReadLine()"#;

/// Equivalente do `AGENT_SCRIPT` para Windows (PowerShell), gravando o status de forma atômica.
#[cfg(windows)]
const WINDOWS_AGENT_SCRIPT: &str = r#"Write-Host "`e[1m$ $($env:IDETEA_CMD)`e[0m"
cmd.exe /C $env:IDETEA_CMD
$c = $LASTEXITCODE
$json = "{`"format`":`"idetea-terminal-status`",`"version`":1,`"state`":`"exited`",`"ide`":$($env:IDETEA_PID),`"code`":$c$($env:IDETEA_TAIL)}`n"
[IO.File]::WriteAllText("$($env:IDETEA_STATUS).tmp", $json)
Move-Item -Force "$($env:IDETEA_STATUS).tmp" $env:IDETEA_STATUS
Write-Host "`n`e[2m$($env:IDETEA_BEFORE)$c$($env:IDETEA_AFTER)`e[0m"
[void][Console]::ReadLine()"#;

/// O shell interativo padrão do sistema operacional.
pub fn default_shell() -> String {
    #[cfg(unix)]
    {
        std::env::var("SHELL").ok().filter(|s| !s.is_empty()).unwrap_or_else(|| "/bin/sh".into())
    }
    #[cfg(windows)]
    {
        tea_core::os::find_in_path("pwsh.exe")
            .or_else(|| tea_core::os::find_in_path("powershell.exe"))
            .map(|p| p.to_string_lossy().into_owned())
            .or_else(|| std::env::var("COMSPEC").ok().filter(|s| !s.is_empty()))
            .unwrap_or_else(|| "cmd.exe".into())
    }
}

/// De quanto em quanto tempo olhar a pasta dos pedidos (só `stat`).
const AGENTS_POLL: Duration = Duration::from_millis(500);

#[derive(Debug, Clone)]
pub enum Message {
    Term(iced_term::Event),
    /// Abre um shell novo (numa aba nova).
    Start,
    /// Mostra o shell da aba `n` (posição na lista).
    ShowShell(usize),
    ShowTask,
    CloseTask,
    /// Fecha o terminal na tela (encerra o processo).
    CloseCurrent,
    /// Os pedidos de terminal na pasta dos agentes (vem quando algo muda).
    Requests(BTreeMap<String, Result<agents::Request, String>>),
    ShowAgent(usize),
    ShowRequest,
    /// O usuário permitiu este pedido (a cópia que estava na tela).
    Allow(Box<agents::Request>),
    Refuse(String),
    /// "Permitir todos" (RFC 0029): as cópias que estavam na tela; só rodam as que ainda esperam iguais.
    AllowAll(Vec<agents::Request>),
    RefuseAll(Vec<String>),
    /// Hora de ver se a aba de agente que acabou de abrir já pode receber a colagem do `Ctrl+L`.
    PasteTick,
    /// A tarefa pode ter gravado o código de saída (o script ainda espera o Enter).
    TaskPoll,
    /// Hora de rever o "rodando" das abas (ele passa sem evento nenhum).
    ActivityTick,
    /// Um agente aberto pelo lançador pode ter gravado o código de saída.
    ExitPoll,
    /// Sinais dos hooks dos agentes para as abas: o pid da IDE que abriu o terminal e o id dele nela.
    Signals(Vec<(u32, u64, tab_hooks::Signal)>),
    /// Religa estes terminais do host que nenhuma aba reclamou (RFC 0024, M3), cada um numa aba.
    OrphansAttach(Vec<u64>),
    /// Encerra estes terminais do host.
    OrphansKill(Vec<u64>),
    /// Mostra a aba deste terminal (da paleta "ir para…").
    ShowId(u64),
    /// Abre a escolha do nome da aba deste terminal (duplo clique ou paleta).
    AskRename(u64),
    /// Nome dado pelo usuário; vazio volta ao padrão.
    Rename(u64, String),
    /// Fecha este terminal sem perguntar (o usuário já confirmou).
    CloseId(u64),
    /// Abre (ou fecha) a busca no terminal da tela.
    FindToggle,
    /// Divide o painel (ou volta a um lado só).
    SplitToggle,
    /// Leva o terminal da tela para uma aba do editor.
    ToEditor,
    /// Retoma todos os agentes da sessão anterior.
    ResumeAll,
    /// Não retoma nenhum (esquece a lista).
    ResumeNone,
    /// Mostra a lista para escolher um.
    ResumePick,
    /// Retoma este (posição em `to_resume`).
    ResumeOne(usize),
    /// O texto da busca mudou: procura de novo, da saída mais nova para trás.
    FindText(String),
    /// Próxima ocorrência: `true` sobe (mais antiga), `false` desce (mais nova).
    FindNext(bool),
    /// O painel de execuções (RFC 0031).
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    Runs(runs_panel::RunsMsg),
}

/// De quanto em quanto tempo olhar o arquivo de código da tarefa.
const TASK_POLL: Duration = Duration::from_millis(400);

struct TaskTerm {
    term: Terminal,
    name: String,
    /// Onde o script grava o código, antes de esperar o Enter.
    status_path: PathBuf,
    reported: bool,
    /// Com `[terminal] persist`: o id dela no `idetea pty-host`.
    host: Option<u64>,
}

/// O terminal `id` do host saiu de uma aba (fechada, reiniciada ou o programa terminou): o host o encerra e esquece.
/// Fechar a IDE não passa por aqui, e ele continua no host.
fn forget_host(id: Option<u64>) {
    #[cfg(unix)]
    if let Some(id) = id {
        host::kill(id);
    }
    #[cfg(not(unix))]
    let _ = id;
}

/// Um shell numa aba: o número fica o mesmo enquanto a aba existir ("Terminal 2").
struct Shell {
    term: Terminal,
    number: u32,
    /// Com `[terminal] persist`: o id dele no `idetea pty-host` (RFC 0024, M3).
    host: Option<u64>,
}

impl Shell {
    /// A aba saiu: ver [`forget_host`].
    fn forget(&self) {
        forget_host(self.host);
    }
}

/// Um terminal pedido por um agente e permitido pelo usuário.
struct AgentTerm {
    term: Terminal,
    name: String,
    title: String,
    /// O comando terminou (status `exited`): apagar o pedido não fecha mais a aba, quem fecha é o usuário.
    ended: bool,
    /// O pedido sumiu com a aba ainda aberta: ela não pertence mais a nenhum pedido.
    detached: bool,
    /// Worktree a remover quando o usuário fechar a aba (o pedido já sumiu).
    worktree_on_close: bool,
    /// O comando (para saber se é um agente conhecido, que aceita colagem entre marcadores).
    command: String,
    /// Aberta pelo lançador: recebe o `Ctrl+L` mesmo que o comando não seja de um agente conhecido.
    launched: bool,
    /// Quando foi para a tela por último (maior = mais recente), para o `Ctrl+L` achar a aba de agente mais recente.
    used: u64,
    /// Aberta pelo lançador numa worktree: o branch (para reabrir na mesma, RFC 0024 M2).
    branch: Option<String>,
    /// O id da conversa do agente, quando a IDE o escolheu (para retomar, RFC 0024 M2).
    session: Option<String>,
    /// Aberta para retomar uma conversa, e quando: sair com erro logo em seguida é a retomada que falhou.
    resumed_at: Option<Instant>,
    /// A última saída do processo: a colagem que espera o agente subir vai quando a tela para de mudar.
    last_output: Option<Instant>,
    /// Texto do `Ctrl+L` esperando o agente subir, e desde quando.
    paste: Option<(String, Instant)>,
    /// Com `[terminal] persist`: o id dele no `idetea pty-host`.
    host: Option<u64>,
}

impl AgentTerm {
    fn new(term: Terminal, name: String, title: String, command: String, launched: bool, used: u64) -> Self {
        Self {
            term,
            name,
            title,
            ended: false,
            detached: launched,
            worktree_on_close: false,
            command,
            launched,
            used,
            last_output: None,
            paste: None,
            branch: None,
            session: None,
            resumed_at: None,
            host: None,
        }
    }

    /// Recebe o `Ctrl+L`: aberta pelo lançador ou rodando um agente conhecido.
    fn takes_context(&self) -> bool {
        !self.ended && (self.launched || tea_core::coding_agents::is_known(&self.command))
    }

    /// Cola o texto. Num agente conhecido, entre os marcadores de colagem: ele vê texto colado, não teclas, e não
    /// envia sozinho. Nos outros, como o `Ctrl+Shift+V` do terminal.
    fn paste_now(&mut self, text: &str) {
        let clean: String = text.chars().filter(|c| *c != '\u{1b}').collect();
        let bytes = if tea_core::coding_agents::is_known(&self.command) {
            format!("\u{1b}[200~{clean}\u{1b}[201~").into_bytes()
        } else {
            clean.into_bytes()
        };
        self.term.handle(iced_term::Command::ProxyToBackend(iced_term::BackendCommand::Write(bytes)));
    }

    /// A colagem que esperava o agente subir pode ir: a saída parou por um instante, ou já esperou demais.
    fn paste_due(&self, now: Instant) -> bool {
        let Some((_, since)) = &self.paste else { return false };
        now.duration_since(*since) >= PASTE_MAX_WAIT
            || self.last_output.is_some_and(|t| now.duration_since(t) >= PASTE_QUIET && now.duration_since(*since) >= PASTE_QUIET)
    }
}

/// Como um órfão do host aparece: o nome que a aba tinha, ou "terminal <id>".
fn orphan_label(id: u64, title: &str) -> String {
    if title.is_empty() { fl!("terminal-orphans-unnamed", id = id) } else { title.to_string() }
}

/// Linhas de cada aba guardadas com `keep_scrollback`.
const KEEP_LINES: usize = 2_000;

/// O texto de uma saída da sessão anterior, sem a linha de separação nem os `\r`.
fn previous_text(preamble: &[u8]) -> String {
    let text = String::from_utf8_lossy(preamble).replace("\r\n", "\n");
    match text.rfind("\n\x1b[2m") {
        Some(end) => text[..end].to_string(),
        None => text,
    }
}

/// Um agente retomado que sai com erro antes disto: a retomada falhou (a IDE avisa).
const RESUME_FAILS_WITHIN: Duration = Duration::from_secs(15);

/// A colagem do `Ctrl+L` numa aba recém-aberta vai quando o agente fica este tempo sem mudar a tela...
const PASTE_QUIET: Duration = Duration::from_millis(1200);
/// ...ou depois disto, o que vier primeiro.
const PASTE_MAX_WAIT: Duration = Duration::from_secs(20);
/// Um `Ctrl+L` sem aba de agente espera o lançador abrir uma até este tempo.
const PASTE_KEEP: Duration = Duration::from_secs(120);

/// Uma mensagem depois de um tempo (sem runtime de async: uma thread dorme e avisa).
fn later(delay: Duration, message: Message) -> Task<Message> {
    Task::future(async move {
        let (tx, rx) = iced::futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            std::thread::sleep(delay);
            let _ = tx.send(());
        });
        let _ = rx.await;
        message
    })
}

/// O que está na tela.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Shown {
    Shell(usize),
    Task,
    Agent(usize),
    /// O pedido de um agente, esperando o usuário.
    Request,
}

pub struct TerminalExtension {
    root: PathBuf,
    shells: Vec<Shell>,
    task: Option<TaskTerm>,
    agents: Vec<AgentTerm>,
    /// Pedidos esperando o usuário, por nome: o que aparece e o que roda.
    pending: BTreeMap<String, agents::Request>,
    /// Pedidos já tratados nesta sessão (ou por outra IDE), com o conteúdo de quando foram tratados. Voltam a valer
    /// quando o arquivo some, muda (um `invalid` corrigido) ou quando o agente apaga o status.
    handled: BTreeMap<String, Result<agents::Request, String>>,
    shown: Shown,
    next_id: u64,
    next_number: u32,
    /// O tamanho da área do terminal, como o widget mediu por último.
    size: Option<iced::Size>,
    theme: Theme,
    font_size: f32,
    code_font: tea_core::fonts::CodeFont,
    /// De onde vem a lista de comandos que rodam sem confirmar (`[agents] allow`, só do config do usuário).
    allow_list: fn() -> Vec<String>,
    /// Um `Ctrl+L` sem aba de agente: o texto vai para a próxima que o lançador abrir.
    waiting_paste: Option<(String, Instant)>,
    /// Contador para [`AgentTerm::used`].
    clock: u64,
    /// O estado de cada aba, pelo id do terminal (RFC 0024, M1.1).
    activity: BTreeMap<u64, activity::Activity>,
    /// Já há um [`Message::ActivityTick`] a caminho.
    ticking: bool,
    /// Terminais de agentes do lançador e o arquivo onde o script grava o código de saída.
    exit_watch: Vec<(u64, PathBuf)>,
    /// Nomes que o usuário deu às abas, pelo id do terminal.
    names: BTreeMap<u64, String>,
    /// `[terminal] scrollback`: linhas de histórico dos terminais que abrirem.
    scrollback: usize,
    /// A busca no terminal (RFC 0024, M1.4): aberta, com este texto.
    find: Option<String>,
    /// Onde ficam as abas deste projeto entre uma sessão e outra (RFC 0024, M2); `None` nos testes.
    saved_path: Option<PathBuf>,
    /// O que foi gravado por último (só grava quando muda).
    last_saved: Option<saved::Saved>,
    /// Agentes da sessão anterior esperando o usuário dizer se retoma.
    to_resume: Vec<saved::Tab>,
    /// `[terminal] keep_scrollback`: guarda o texto das abas ao fechar.
    keep_scrollback: bool,
    /// A saída que o próximo terminal mostra antes do programa (o texto da sessão anterior).
    next_preamble: Vec<u8>,
    /// `[terminal] persist`: os terminais novos abrem no `idetea pty-host` (RFC 0024, M3).
    persist: bool,
    /// `[terminal] persist_days`: o host encerra um terminal sem aba ligada há esse tanto de dias (0: nunca).
    persist_days: u32,
    /// Terminais religados do host: o `IDETEA_TERMINAL` que eles receberam de outra IDE, pelo id do terminal aqui.
    hooks: BTreeMap<u64, String>,
    /// Terminais do host que nenhuma aba reclamou ao abrir (id, nome e `IDETEA_TERMINAL`), esperando o usuário.
    orphans: Vec<(u64, String, String)>,
    /// A última busca não achou nada (o campo avisa).
    find_missing: bool,
    /// Painel dividido (RFC 0024, M1.3): o terminal do lado sem foco. O lado com foco é o `shown`.
    split: Option<Split>,
    /// Terminais numa aba da área do editor (RFC 0024), pelo id, com a última aba mandada ao núcleo (para só
    /// mandar de novo quando o título ou o estado mudam). O painel não os mostra.
    docked: BTreeMap<u64, tea_core::EditorTab>,
    /// As abas do editor destes terminais que estão na tela, e a que tem o foco (o núcleo avisa).
    editor_shown: Vec<u64>,
    editor_active: Option<u64>,
    /// O painel de execuções (RFC 0031).
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    runs: runs_panel::RunsState,
}

/// O outro lado do painel dividido.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Split {
    /// O terminal mostrado do lado sem foco.
    other: u64,
    /// Ele fica à direita (senão, à esquerda).
    right: bool,
}

/// A pasta da worktree de um agente aberto pelo lançador: o branch, com `/` trocado por `-` (`fix/login` →
/// `fix-login`). O prefixo separa das worktrees pedidas por agentes, que usam o nome do pedido.
fn worktree_name(branch: &str) -> String {
    format!("launch-{}", branch.replace('/', "-"))
}

/// O tamanho da área do terminal antes de o widget medir (um painel de baixo comum); o widget corrige depois.
const SIZE_GUESS: iced::Size = iced::Size::new(900.0, 260.0);

/// O `[agents] allow` do config do usuário, lido de novo a cada pedido novo (sem esperar recarregar o config).
#[cfg(not(test))]
fn user_allow_list() -> Vec<String> {
    let Some(global) = tea_core::config::global_config_path() else { return Vec::new() };
    tea_core::config::Config::load(Some(&global), None).agents.allow
}

/// Onde ficam as abas do projeto. Nos testes, em lugar nenhum (o estado de quem roda os testes não entra).
#[cfg(not(test))]
fn saved_path(root: &Path) -> Option<PathBuf> {
    saved::Saved::path(root)
}

#[cfg(test)]
fn saved_path(_root: &Path) -> Option<PathBuf> {
    None
}

/// O `[terminal]` do config (o do projeto vale por cima do do usuário).
#[cfg(not(test))]
fn terminal_config(root: &Path) -> tea_core::config::TerminalConfig {
    let global = tea_core::config::global_config_path();
    let project = tea_core::config::project_config_path(root);
    tea_core::config::Config::load(global.as_deref(), Some(&project)).terminal
}

/// Nos testes, o padrão (o config de quem roda os testes não entra), sem o `pty-host`: os shells dos testes iriam
/// para o host de verdade de quem roda os testes, e os que o teste não fecha ficariam lá.
#[cfg(test)]
fn terminal_config(_root: &Path) -> tea_core::config::TerminalConfig {
    tea_core::config::TerminalConfig { persist: false, ..tea_core::config::TerminalConfig::default() }
}

/// Os lançadores do config do usuário (`[agents.launchers]`), para o `resume` de cada um.
#[cfg(not(test))]
fn user_launchers() -> BTreeMap<String, tea_core::config::Launcher> {
    let Some(global) = tea_core::config::global_config_path() else { return BTreeMap::new() };
    tea_core::config::Config::load(Some(&global), None).agents.launchers
}

/// Nos testes, nenhum (o config de quem roda os testes não entra).
#[cfg(test)]
fn user_launchers() -> BTreeMap<String, tea_core::config::Launcher> {
    BTreeMap::new()
}

/// Nos testes, nada é permitido sem confirmar (o config de quem roda os testes não entra).
#[cfg(test)]
fn user_allow_list() -> Vec<String> {
    Vec::new()
}

impl Default for TerminalExtension {
    fn default() -> Self {
        Self {
            root: PathBuf::new(),
            shells: Vec::new(),
            task: None,
            agents: Vec::new(),
            pending: BTreeMap::new(),
            handled: BTreeMap::new(),
            shown: Shown::Shell(0),
            next_id: 0,
            next_number: 0,
            size: None,
            theme: Theme::TokyoNight,
            font_size: 14.0,
            code_font: tea_core::fonts::CodeFont::default(),
            allow_list: user_allow_list,
            waiting_paste: None,
            clock: 0,
            activity: BTreeMap::new(),
            ticking: false,
            exit_watch: Vec::new(),
            names: BTreeMap::new(),
            scrollback: tea_core::config::TerminalConfig::default().scrollback,
            find: None,
            find_missing: false,
            saved_path: None,
            last_saved: None,
            to_resume: Vec::new(),
            keep_scrollback: false,
            next_preamble: Vec::new(),
            persist: false,
            persist_days: 7,
            hooks: BTreeMap::new(),
            orphans: Vec::new(),
            split: None,
            docked: BTreeMap::new(),
            editor_shown: Vec::new(),
            editor_active: None,
            #[cfg(any(target_os = "linux", target_os = "macos"))]
            runs: Default::default(),
        }
    }
}

impl TerminalExtension {
    pub fn new() -> Self {
        Self::default()
    }

    /// `Ctrl+clique` num link (RFC 0025): arquivo numa aba, pasta na árvore, `http(s)`/`mailto` no sistema, os
    /// outros esquemas na área de transferência.
    fn follow_link(&self, action: Action, ctx: &mut Context) {
        let Action::OpenLink(link) = action else { return };
        match links::follow(link, &self.root) {
            links::Follow::Open { path, line: 0, .. } => ctx.open_file(path),
            links::Follow::Open { path, line, column } => ctx.open_file_at(path, line, column.max(1)),
            links::Follow::Reveal(path) => ctx.reveal_in_tree(path),
            links::Follow::System(url) => {
                if let Err(e) = tea_core::os::open_url(&url) {
                    ctx.notify(fl!("terminal-link-failed", url = url, error = e.to_string()));
                }
            }
            links::Follow::Copy(url) => {
                ctx.copy_text(url.clone());
                ctx.notify(fl!("terminal-link-copied", url = url));
            }
            links::Follow::Nothing => {}
        }
    }

    fn settings(&self, program: String, args: Vec<String>, cwd: &Path) -> Settings {
        Settings {
            font: self.font(),
            theme: ThemeSettings::new(Box::new(palette_for(&self.theme))),
            backend: BackendSettings {
                program,
                args,
                env: [("TERM_PROGRAM".to_string(), "idetea".to_string())].into(),
                working_directory: Some(cwd.to_path_buf()),
                scrollback: self.scrollback,
                preamble: Vec::new(),
                resolve_path: Some(links::resolver(cwd.to_path_buf(), self.root.clone())),
                #[cfg(unix)]
                remote: None,
            },
        }
    }

    fn font(&self) -> FontSettings {
        FontSettings {
            size: self.font_size,
            // A altura padrão do terminal (1.3) é mais justa que a do editor (1.45): acompanha a do
            // config na mesma proporção.
            scale_factor: self.code_font.line_height * 1.3 / tea_core::fonts::LINE_HEIGHT_DEFAULT,
            font_type: self.code_font.font,
        }
    }

    /// Abre um shell numa aba nova e mostra.
    fn start(&mut self, ctx: &mut Context) -> bool {
        let root = self.root.clone();
        self.start_in(&root, ctx)
    }

    /// Abre um shell na pasta `dir`, numa aba nova, e mostra.
    fn start_in(&mut self, dir: &Path, ctx: &mut Context) -> bool {
        self.start_shell(dir, None, ctx)
    }

    /// Como [`Self::start_in`]; com `persist`, o shell abre no host, ou religa ao shell `reattach` do host se ele
    /// ainda roda (senão abre um novo).
    fn start_shell(&mut self, dir: &Path, reattach: Option<u64>, ctx: &mut Context) -> bool {
        self.next_id += 1;
        let shell = default_shell();
        let mut settings = self.settings(shell, Vec::new(), dir);
        let host = self.open_in_host(&mut settings, reattach, "", ctx);
        match self.new_terminal(settings) {
            Ok(term) => {
                // A numeração recomeça quando não sobra nenhum.
                if self.shells.is_empty() {
                    self.next_number = 0;
                }
                self.next_number += 1;
                self.shells.push(Shell { term, number: self.next_number, host });
                self.shown = Shown::Shell(self.shells.len() - 1);
                true
            }
            Err(e) => {
                forget_host(host);
                ctx.notify(fl!("terminal-start-error", error = e.to_string()));
                false
            }
        }
    }

    /// Com `persist`, põe o programa de `settings` no host (ou religa a `reattach`, se ele ainda roda) e devolve o
    /// id dele no host. Sem host (desligado, Windows ou um erro, que vira um aviso), o terminal abre aqui.
    fn open_in_host(&mut self, settings: &mut Settings, reattach: Option<u64>, title: &str, ctx: &mut Context) -> Option<u64> {
        if let Some(id) = reattach
            && self.reattach(settings, id)
        {
            return Some(id);
        }
        self.spawn_in_host(settings, title, ctx)
    }

    /// Liga `settings` ao terminal `id` do host, se ele ainda roda e não está ligado em outra janela. A tela que o
    /// host guardou vira o `preamble` (no lugar do texto do `keep_scrollback`).
    #[cfg(unix)]
    fn reattach(&mut self, settings: &mut Settings, id: u64) -> bool {
        let Ok(opened) = host::attach(id) else { return false };
        self.next_preamble = opened.buffered;
        settings.backend.remote = Some(iced_term::remote::RemoteSlot::new(opened.remote));
        true
    }

    #[cfg(not(unix))]
    fn reattach(&mut self, _: &mut Settings, _: u64) -> bool {
        false
    }

    /// Com `persist`, abre o programa de `settings` no host, com o nome `title` (o da aba).
    #[cfg(unix)]
    fn spawn_in_host(&mut self, settings: &mut Settings, title: &str, ctx: &mut Context) -> Option<u64> {
        if !self.persist {
            return None;
        }
        let back = &mut settings.backend;
        self.tab_env(&mut back.env);
        let cwd = back.working_directory.clone().unwrap_or_else(|| self.root.clone());
        match host::spawn(&back.program, &back.args, &cwd, &back.env, &self.root, title, self.persist_days) {
            Ok(opened) => {
                // O que o programa escreveu antes de a aba ligar (o primeiro prompt).
                self.next_preamble.extend(opened.buffered);
                back.remote = Some(iced_term::remote::RemoteSlot::new(opened.remote));
                Some(opened.id)
            }
            Err(e) => {
                ctx.notify(fl!("terminal-persist-failed", error = e));
                None
            }
        }
    }

    #[cfg(not(unix))]
    fn spawn_in_host(&mut self, _: &mut Settings, _: &str, _: &mut Context) -> Option<u64> {
        None
    }

    /// Um terminal novo ligado ao terminal `id` do host (para religar uma aba salva ou um órfão), ou `None` se ele
    /// não roda mais.
    fn reattached(&mut self, id: u64, cwd: &Path) -> Option<Terminal> {
        self.next_id += 1;
        let mut settings = self.settings(String::new(), Vec::new(), cwd);
        if !self.reattach(&mut settings, id) {
            return None;
        }
        self.new_terminal(settings).ok()
    }

    /// O `IDETEA_TERMINAL` do terminal `id`: o desta IDE, ou o da IDE que o abriu, se ele foi religado.
    fn hook_of(&self, id: u64) -> String {
        self.hooks.get(&id).cloned().unwrap_or_else(|| tab_hooks::env_value(std::process::id(), id))
    }

    /// O ambiente que diz a cada aba quem ela é.
    fn tab_env(&self, env: &mut std::collections::HashMap<String, String>) {
        // Os hooks do agente que roda aqui dizem a esta aba que ele pediu atenção (RFC 0024, M1.1).
        env.insert(tab_hooks::ENV.into(), tab_hooks::env_value(std::process::id(), self.next_id));
        // E a CLI (`idetea run`) sabe se um pedido feito aqui é para esta IDE (RFC 0024, 2b).
        env.insert(tab_hooks::ROOT_ENV.into(), self.root.to_string_lossy().into_owned());
    }

    /// Troca o shell na tela por um novo, na mesma aba (o processo anterior é encerrado).
    fn restart(&mut self, ctx: &mut Context) -> bool {
        let Shown::Shell(i) = self.shown else { return self.start(ctx) };
        if i >= self.shells.len() {
            return self.start(ctx);
        }
        let number = self.shells[i].number;
        self.shells.remove(i).forget();
        if !self.start(ctx) {
            return false;
        }
        // O novo foi para o fim: volta para o lugar do antigo, com o mesmo número.
        let mut shell = self.shells.pop().expect("acabou de entrar");
        shell.number = number;
        self.shells.insert(i, shell);
        self.shown = Shown::Shell(i);
        true
    }

    /// Roda uma tarefa num terminal novo (a anterior, se ainda rodava, é encerrada).
    fn run_task(&mut self, name: &str, command: &str, cwd: &Path, done: &str, ctx: &mut Context) -> Task<Message> {
        self.next_id += 1;
        if let Some(previous) = self.task.take() {
            forget_host(previous.host);
        }
        let (before, after) = done.split_once("{code}").unwrap_or((done, ""));
        let status_path = std::env::temp_dir().join(format!("idetea-task-{}-{}.json", std::process::id(), self.next_id));
        let _ = std::fs::remove_file(&status_path);
        #[cfg(unix)]
        let mut settings = {
            let status = status_path.to_string_lossy().into_owned();
            let args = ["-c", TASK_SCRIPT, "sh", command, before, after, &status].map(str::to_string).to_vec();
            self.settings("/bin/sh".into(), args, cwd)
        };
        #[cfg(windows)]
        let mut settings = {
            let ps = tea_core::os::find_in_path("pwsh.exe")
                .or_else(|| tea_core::os::find_in_path("powershell.exe"))
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_else(|| "powershell.exe".into());
            let args = ["-NoLogo", "-NoProfile", "-Command", WINDOWS_TASK_SCRIPT].map(str::to_string).to_vec();
            let mut s = self.settings(ps, args, cwd);
            s.backend.env.insert("IDETEA_CMD".into(), command.to_string());
            s.backend.env.insert("IDETEA_BEFORE".into(), before.to_string());
            s.backend.env.insert("IDETEA_AFTER".into(), after.to_string());
            s.backend.env.insert("IDETEA_STATUS".into(), status_path.to_string_lossy().into_owned());
            s
        };
        let host = self.spawn_in_host(&mut settings, name, ctx);
        match self.new_terminal(settings) {
            Ok(term) => {
                self.task = Some(TaskTerm { term, name: name.to_string(), status_path, reported: false, host });
                self.shown = Shown::Task;
                ctx.show_panel(PANEL);
                Task::batch([self.focus_current(), later(TASK_POLL, Message::TaskPoll)])
            }
            Err(e) => {
                forget_host(host);
                ctx.notify(fl!("terminal-task-error", error = e.to_string()));
                Task::none()
            }
        }
    }

    /// O script gravou o código e ainda espera o Enter: avisa a IDE uma vez e para de olhar.
    fn poll_task(&mut self, ctx: &mut Context) -> Task<Message> {
        let (path, name, reported) = match self.task.as_ref() {
            Some(task) => (task.status_path.clone(), task.name.clone(), task.reported),
            None => return Task::none(),
        };
        if reported {
            return Task::none();
        }
        match std::fs::read_to_string(&path) {
            Ok(text) => {
                let code = serde_json::from_str::<serde_json::Value>(&text)
                    .ok()
                    .and_then(|v| v.get("code").and_then(serde_json::Value::as_i64))
                    .and_then(|n| i32::try_from(n).ok())
                    .unwrap_or(1);
                if let Some(task) = self.task.as_mut() {
                    task.reported = true;
                    self.activity.entry(task.term.id).or_default().exited(code);
                }
                let _ = std::fs::remove_file(&path);
                ctx.task_finished(name, code);
                Task::none()
            }
            Err(_) => later(TASK_POLL, Message::TaskPoll),
        }
    }

    /// Abre um agente escolhido pela pessoa no "Agentes: iniciar…" (RFC 0016): uma aba de agente sem pedido por
    /// trás (ninguém precisa confirmar, foi a própria pessoa). Com worktree, roda na cópia do repositório, e a
    /// worktree sai ao fechar a aba, se estiver limpa.
    fn launch_agent(&mut self, title: &str, command: &str, branch: Option<&str>, in_editor: bool, ctx: &mut Context) -> Task<Message> {
        self.launch_agent_with(title, command, branch, None, in_editor, ctx)
    }

    /// Como [`Self::launch_agent`], com a mensagem inicial (RFC 0030). O comando guardado na aba (o que a retomada
    /// usa) fica sem ela; roda o comando com a mensagem, quando o agente a aceita por argumento, e senão ela é colada
    /// sem Enter quando a aba fica quieta. A primeira linha da aba diz que a mensagem foi.
    fn launch_agent_with(
        &mut self,
        title: &str,
        command: &str,
        branch: Option<&str>,
        intro: Option<&tea_core::Intro>,
        in_editor: bool,
        ctx: &mut Context,
    ) -> Task<Message> {
        let by_argument = intro.and_then(|i| tea_core::coding_agents::with_message(command, &i.text, i.prompt.as_deref()));
        let run = by_argument.clone().unwrap_or_else(|| command.to_string());
        let pasted = intro.filter(|_| by_argument.is_none()).map(|i| i.text.clone());
        if intro.is_some() {
            let note = if pasted.is_some() { fl!("agent-intro-pasted") } else { fl!("agent-intro-sent") };
            self.next_preamble = format!("\u{1b}[2m{note}\u{1b}[0m\r\n").into_bytes();
        }
        self.next_id += 1;
        let (name, cwd) = match branch {
            None => (format!("launch-{}", self.next_id), self.root.clone()),
            Some(branch) => {
                let name = worktree_name(branch);
                match worktree::ensure(&self.root, &name, branch) {
                    Ok(dir) => (name, dir),
                    Err(e) => {
                        self.next_preamble.clear();
                        ctx.notify(fl!("terminal-task-error", error = e));
                        return Task::none();
                    }
                }
            }
        };
        let done = fl!("agent-done", code = "{code}");
        let (before, after) = done.split_once("{code}").unwrap_or((&done, ""));
        // O script grava o código de saída aqui, como na tarefa: a aba mostra como terminou.
        let status_path = std::env::temp_dir().join(format!("idetea-agent-{}-{}.json", std::process::id(), self.next_id));
        let _ = std::fs::remove_file(&status_path);
        #[cfg(unix)]
        let mut settings = {
            let status = status_path.to_string_lossy().into_owned();
            let args = ["-c", TASK_SCRIPT, "sh", &run, before, after, &status].map(str::to_string).to_vec();
            self.settings("/bin/sh".into(), args, &cwd)
        };
        #[cfg(windows)]
        let mut settings = {
            let ps = tea_core::os::find_in_path("pwsh.exe")
                .or_else(|| tea_core::os::find_in_path("powershell.exe"))
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_else(|| "powershell.exe".into());
            let args = ["-NoLogo", "-NoProfile", "-Command", WINDOWS_TASK_SCRIPT].map(str::to_string).to_vec();
            let mut s = self.settings(ps, args, &cwd);
            s.backend.env.insert("IDETEA_CMD".into(), run.clone());
            s.backend.env.insert("IDETEA_BEFORE".into(), before.to_string());
            s.backend.env.insert("IDETEA_AFTER".into(), after.to_string());
            s.backend.env.insert("IDETEA_STATUS".into(), status_path.to_string_lossy().into_owned());
            s
        };
        let host = self.spawn_in_host(&mut settings, title, ctx);
        match self.new_terminal(settings) {
            Ok(term) => {
                let watching = !self.exit_watch.is_empty();
                self.exit_watch.push((term.id, status_path));
                let poll = if watching { Task::none() } else { later(TASK_POLL, Message::ExitPoll) };
                self.clock += 1;
                let mut agent = AgentTerm::new(term, name, title.to_string(), command.to_string(), true, self.clock);
                agent.worktree_on_close = branch.is_some();
                agent.branch = branch.map(str::to_string);
                agent.host = host;
                // A mensagem inicial colada vem antes de um `Ctrl+L` que esperava a aba.
                let waiting = self.waiting_paste.take().filter(|(_, at)| at.elapsed() < PASTE_KEEP).map(|(text, _)| text);
                let paste = match (pasted, waiting) {
                    (Some(intro), Some(text)) => Some(format!("{intro}\n\n{text}")),
                    (a, b) => a.or(b),
                };
                let tick = match paste {
                    Some(text) => {
                        agent.paste = Some((text, Instant::now()));
                        later(PASTE_QUIET, Message::PasteTick)
                    }
                    None => Task::none(),
                };
                let id = agent.term.id;
                self.agents.push(agent);
                // No editor (RFC 0024): o painel fica como estava.
                if in_editor {
                    self.dock(id, true, ctx);
                    return Task::batch([tick, poll]);
                }
                self.shown = Shown::Agent(self.agents.len() - 1);
                ctx.show_panel(PANEL);
                Task::batch([self.focus_current(), tick, poll])
            }
            Err(e) => {
                forget_host(host);
                ctx.notify(fl!("terminal-task-error", error = e.to_string()));
                Task::none()
            }
        }
    }

    /// `Ctrl+L`: cola na aba de agente que está na tela, senão na usada por último. Sem nenhuma, abre o lançador e
    /// o texto espera a aba que ele abrir.
    fn send_to_agent(&mut self, text: &str, ctx: &mut Context) -> Task<Message> {
        // Na tela: o agente numa aba do editor à vista (ao lado do código), senão o do painel.
        let in_editor = self.agents.iter().position(|a| a.takes_context() && self.docked.contains_key(&a.term.id) && self.editor_shown.contains(&a.term.id));
        let on_screen = in_editor.or(match self.shown {
            Shown::Agent(i) => self.agents.get(i).filter(|a| a.takes_context()).map(|_| i),
            _ => None,
        });
        let target = on_screen.or_else(|| {
            self.agents.iter().enumerate().filter(|(_, a)| a.takes_context()).max_by_key(|(_, a)| a.used).map(|(i, _)| i)
        });
        let Some(i) = target else {
            self.waiting_paste = Some((text.to_string(), Instant::now()));
            ctx.run_command("agents.launch");
            return Task::none();
        };
        let agent = &mut self.agents[i];
        // Ainda subindo, com outra colagem esperando: junta as duas.
        if let Some((waiting, _)) = &mut agent.paste {
            waiting.push_str(text);
        } else {
            agent.paste_now(text);
        }
        self.clock += 1;
        agent.used = self.clock;
        let id = agent.term.id;
        if self.docked.contains_key(&id) {
            return self.show_in_editor(id, ctx);
        }
        self.shown = Shown::Agent(i);
        ctx.show_panel(PANEL);
        self.focus_current()
    }

    /// O terminal na tela agora.
    fn current(&self) -> Option<&Terminal> {
        match self.shown {
            Shown::Task => self.task.as_ref().map(|t| &t.term),
            Shown::Shell(i) => self.shells.get(i).map(|s| &s.term),
            Shown::Agent(i) => self.agents.get(i).map(|a| &a.term),
            Shown::Request => None,
        }
    }

    fn current_mut(&mut self) -> Option<&mut Terminal> {
        match self.shown {
            Shown::Task => self.task.as_mut().map(|t| &mut t.term),
            Shown::Shell(i) => self.shells.get_mut(i).map(|s| &mut s.term),
            Shown::Agent(i) => self.agents.get_mut(i).map(|a| &mut a.term),
            Shown::Request => None,
        }
    }

    /// Há algo na tela (um terminal, ou um pedido esperando).
    fn showing(&self) -> bool {
        self.current().is_some() || (self.shown == Shown::Request && !self.pending.is_empty())
    }

    fn all_terms(&self) -> impl Iterator<Item = &Terminal> + '_ {
        self.shells.iter().map(|s| &s.term).chain(self.task.iter().map(|t| &t.term)).chain(self.agents.iter().map(|a| &a.term))
    }

    fn all_terms_mut(&mut self) -> impl Iterator<Item = &mut Terminal> + '_ {
        self.shells
            .iter_mut()
            .map(|s| &mut s.term)
            .chain(self.task.iter_mut().map(|t| &mut t.term))
            .chain(self.agents.iter_mut().map(|a| &mut a.term))
    }

    fn focus_current(&self) -> Task<Message> {
        match self.current() {
            Some(t) => TerminalView::focus(t.widget_id().clone()),
            None => Task::none(),
        }
    }

    /// Depois de um terminal sair: mostra o vizinho; sem nenhum, esconde o painel.
    fn after_removal(&mut self, ctx: &mut Context) -> Task<Message> {
        self.shown = match self.shown {
            Shown::Task if self.task.is_some() => Shown::Task,
            Shown::Request if !self.pending.is_empty() => Shown::Request,
            Shown::Shell(i) if !self.shells.is_empty() => Shown::Shell(i.min(self.shells.len() - 1)),
            Shown::Agent(i) if !self.agents.is_empty() => Shown::Agent(i.min(self.agents.len() - 1)),
            _ if !self.pending.is_empty() => Shown::Request,
            _ if !self.shells.is_empty() => Shown::Shell(self.shells.len() - 1),
            _ if !self.agents.is_empty() => Shown::Agent(self.agents.len() - 1),
            _ if self.task.is_some() => Shown::Task,
            _ => Shown::Shell(0),
        };
        self.reselect();
        if !self.showing() {
            ctx.hide_panel(PANEL);
            return Task::none();
        }
        self.focus_current()
    }

    fn close_current(&mut self, ctx: &mut Context) -> Task<Message> {
        self.remove_term(self.shown, ctx);
        self.after_removal(ctx)
    }

    /// Tira o terminal da aba `shown`. Soltar o terminal encerra o processo.
    fn remove_term(&mut self, shown: Shown, ctx: &mut Context) {
        match shown {
            Shown::Task => {
                if let Some(task) = self.task.take() {
                    forget_host(task.host);
                }
            }
            Shown::Shell(i) if i < self.shells.len() => {
                self.shells.remove(i).forget();
            }
            Shown::Agent(i) if i < self.agents.len() => {
                let agent = self.agents.remove(i);
                forget_host(agent.host);
                // Fechado antes do fim: quem pediu fica sabendo.
                if !agent.detached && agents::read_status(&self.root, &agent.name).is_some_and(|d| d.state == "running") {
                    let _ = agents::write_status(&self.root, &agent.name, &agents::State::Closed);
                }
                self.drop_worktree(&agent, ctx);
            }
            Shown::Shell(_) | Shown::Agent(_) | Shown::Request => {}
        }
    }

    /// Fecha o terminal `id` (o usuário já confirmou). Um do editor sai sem mexer no que o painel mostra.
    fn close_id(&mut self, id: u64, ctx: &mut Context) -> Task<Message> {
        let Some((shown, _)) = self.all_tabs().into_iter().find(|(_, t)| *t == id) else { return Task::none() };
        if !self.docked.contains_key(&id) {
            self.shown = shown;
            return self.close_current(ctx);
        }
        let current = self.current().map(|t| t.id);
        self.remove_term(shown, ctx);
        self.left_editor(id, ctx);
        // O painel continua no mesmo terminal, que pode ter mudado de posição.
        match current.and_then(|c| self.all_tabs().into_iter().find(|(_, t)| *t == c)) {
            Some((s, _)) => self.shown = s,
            None => self.reselect(),
        }
        Task::none()
    }

    /// Fechar o terminal `id`: um agente ou uma tarefa que ainda não terminou pergunta antes. Um shell fecha direto
    /// (a IDE não sabe se há um comando rodando dentro dele).
    fn close_id_asking(&mut self, id: u64, ctx: &mut Context) -> Task<Message> {
        let Some((shown, _)) = self.all_tabs().into_iter().find(|(_, t)| *t == id) else { return Task::none() };
        let running = match shown {
            Shown::Task => self.task.as_ref().is_some_and(|t| !t.reported),
            Shown::Agent(i) => self.agents.get(i).is_some_and(|a| !a.ended),
            _ => false,
        };
        if !running {
            return self.close_id(id, ctx);
        }
        let label = self.tab_label(shown, id);
        ctx.show_dialog(
            tea_core::Dialog::new(fl!("terminal-close-running-title"), fl!("terminal-close-running", name = label))
                .button(fl!("terminal-close-running-yes"), tea_core::ButtonKind::Danger, Message::CloseId(id))
                .cancel(fl!("terminal-close-running-no")),
        );
        Task::none()
    }

    /// O terminal `id` saiu do editor (fechado, ou o processo acabou): a aba dele sai junto.
    fn left_editor(&mut self, id: u64, ctx: &mut Context) {
        if self.docked.remove(&id).is_some() {
            ctx.close_editor_tab(id);
        }
    }

    /// O painel não mostra um terminal que está no editor: escolhe outra aba do painel (o pedido esperando, senão a
    /// última), ou nenhuma.
    fn reselect(&mut self) {
        if self.current().is_some_and(|t| !self.docked.contains_key(&t.id)) {
            return;
        }
        self.shown = if !self.pending.is_empty() {
            Shown::Request
        } else if let Some((shown, _)) = self.tabs().last() {
            *shown
        } else {
            // Nenhuma: uma posição vazia (o próximo shell aberto cai nela, e `start` escolhe de qualquer jeito).
            Shown::Shell(self.shells.len())
        };
    }

    /// A aba do editor do terminal `id`: o nome, o ponto do estado e o menu.
    fn editor_tab_for(&self, id: u64, focus: bool) -> Option<tea_core::EditorTab> {
        let (shown, _) = self.all_tabs().into_iter().find(|(_, t)| *t == id)?;
        let state = match self.state_of(id, Instant::now()) {
            activity::State::Running | activity::State::Unseen if self.editor_shown.contains(&id) => activity::State::Idle,
            s => s,
        };
        let dot = (state != activity::State::Idle).then(|| state_color(&self.theme, state));
        let mut tip: Vec<String> = Vec::new();
        let what = Self::state_text(state);
        if !what.is_empty() {
            tip.push(what);
        }
        if let Some(title) = self.activity.get(&id).and_then(activity::Activity::title) {
            tip.push(title.to_string());
        }
        Some(tea_core::EditorTab {
            key: id,
            title: self.tab_label(shown, id),
            icon: Icon::Terminal,
            dot,
            tip: tip.join(" · "),
            menu: vec![
                (fl!("terminal-menu-to-panel"), "terminal.to_panel".into()),
                (fl!("terminal-menu-rename"), "terminal.rename_editor".into()),
            ],
            focus,
        })
    }

    /// Leva o terminal `id` do painel para uma aba do editor. Sem mais nada no painel, ele se esconde.
    fn dock(&mut self, id: u64, focus: bool, ctx: &mut Context) {
        let Some(tab) = self.editor_tab_for(id, focus) else { return };
        self.docked.insert(id, tea_core::EditorTab { focus: false, ..tab.clone() });
        ctx.editor_tab(tab);
        if self.split.is_some_and(|s| s.other == id) {
            self.split = None;
        }
        self.reselect();
        if !self.showing() {
            ctx.hide_panel(PANEL);
        }
    }

    /// Devolve o terminal `id` do editor ao painel, na tela e com o teclado.
    fn undock(&mut self, id: u64, ctx: &mut Context) -> Task<Message> {
        self.left_editor(id, ctx);
        let Some((shown, _)) = self.tabs().into_iter().find(|(_, t)| *t == id) else { return Task::none() };
        self.shown = shown;
        ctx.show_panel(PANEL);
        self.focus_current()
    }

    /// Traz a aba do editor do terminal `id` para a frente, com o teclado.
    fn show_in_editor(&mut self, id: u64, ctx: &mut Context) -> Task<Message> {
        if let Some(tab) = self.editor_tab_for(id, true) {
            ctx.editor_tab(tab);
        }
        if let Some(i) = self.agents.iter().position(|a| a.term.id == id) {
            self.clock += 1;
            self.agents[i].used = self.clock;
        }
        match self.all_terms().find(|t| t.id == id) {
            Some(t) => TerminalView::focus(t.widget_id().clone()),
            None => Task::none(),
        }
    }

    /// A aba saiu: o worktree dela sai junto, se estiver limpo (o branch fica). Com algo por commitar, avisa.
    fn drop_worktree(&self, agent: &AgentTerm, ctx: &mut Context) {
        if agent.worktree_on_close && let Err(e) = worktree::remove(&self.root, &agent.name) {
            ctx.notify(fl!("agent-worktree-kept", path = worktree::path(&self.root, &agent.name).display().to_string(), error = e));
        }
    }

    /// Os pedidos mudaram na pasta: os que sumiram encerram o terminal (ou deixam de esperar); os novos aparecem.
    fn requests(&mut self, found: BTreeMap<String, Result<agents::Request, String>>, ctx: &mut Context) -> Task<Message> {
        agents::ensure_gitignore(&self.root);
        let ours = std::process::id();
        let mut removed = false;
        // Quem já terminou fica marcado antes de o pedido sumir (o `idetea run` apaga logo depois do `exited`).
        for agent in self.agents.iter_mut().filter(|a| !a.ended && !a.detached) {
            let Some(status) = agents::read_status(&self.root, &agent.name).filter(|d| d.state == "exited") else { continue };
            agent.ended = true;
            self.activity.entry(agent.term.id).or_default().exited(status.code.unwrap_or(1));
        }
        // Apagar o pedido é o jeito de o agente encerrar o terminal; se o comando já terminou, a aba fica até o
        // usuário fechar (para ver a saída e o código).
        let gone: Vec<String> = self.handled.keys().chain(self.pending.keys()).filter(|n| !found.contains_key(*n)).cloned().collect();
        for name in gone {
            let had_worktree = matches!(self.handled.get(&name), Some(Ok(r)) if r.worktree.is_some());
            self.handled.remove(&name);
            removed |= self.pending.remove(&name).is_some();
            if let Some(i) = self.agents.iter().position(|a| a.name == name && !a.detached) {
                if self.agents[i].ended {
                    let agent = &mut self.agents[i];
                    agent.detached = true;
                    agent.worktree_on_close = had_worktree;
                    continue;
                }
                forget_host(self.agents.remove(i).host);
                if let Shown::Agent(s) = self.shown
                    && s > i
                {
                    self.shown = Shown::Agent(s - 1);
                }
                removed = true;
            }
            // O branch fica sempre; o worktree sai se estiver limpo (o git recusa se houver o que commitar).
            if had_worktree && let Err(e) = worktree::remove(&self.root, &name) {
                ctx.notify(fl!("agent-worktree-kept", path = worktree::path(&self.root, &name).display().to_string(), error = e));
            }
        }
        let mut asked = None;
        let mut allow: Option<Vec<String>> = None;
        let mut auto = Vec::new();
        let mut notes = Vec::new();
        for (name, request) in found {
            // Já tratado: só volta se o pedido mudou ou o status sumiu (e não está rodando aqui).
            let again = match self.handled.get(&name) {
                None => false,
                Some(before) => {
                    let running_here = self.agents.iter().any(|a| a.name == name && !a.detached);
                    let status_gone = agents::read_status(&self.root, &name).is_none();
                    if running_here || (*before == request && !status_gone) {
                        continue;
                    }
                    self.handled.remove(&name);
                    true
                }
            };
            let waiting = self.pending.contains_key(&name);
            // Saiu de outra IDE aberta (RFC 0024, 2b): fica para ela. Se ela fechar sem tratar, o status some e o
            // pedido volta aqui na próxima leitura.
            if !waiting && let Ok(r) = &request
                && agents::meant_for_other(r, ours)
            {
                self.handled.insert(name, request);
                continue;
            }
            if !waiting {
                let disk = agents::read_status(&self.root, &name);
                let decision = if again && !agents::owned_by_other(disk.as_ref(), ours) {
                    agents::Decision::Ask
                } else {
                    agents::decide(disk.as_ref(), ours)
                };
                match decision {
                    agents::Decision::Ask => {}
                    agents::Decision::Leave => {
                        self.handled.insert(name, request);
                        continue;
                    }
                    agents::Decision::Lost => {
                        let _ = agents::write_status(&self.root, &name, &agents::State::Lost);
                        self.handled.insert(name, request);
                        continue;
                    }
                }
            }
            match request {
                Err(error) => {
                    removed |= self.pending.remove(&name).is_some();
                    let _ = agents::write_status(&self.root, &name, &agents::State::Invalid(error.clone()));
                    self.handled.insert(name, Err(error));
                }
                // Regravado enquanto espera: a tela mostra a versão nova (é ela que roda).
                Ok(request) if waiting => {
                    if self.pending.get(&name) != Some(&request) {
                        self.pending.insert(name, request);
                    }
                }
                Ok(request) => {
                    let _ = agents::write_status(&self.root, &name, &agents::State::Pending);
                    let list = allow.get_or_insert_with(self.allow_list);
                    if let Some(entry) = agents::allowed(&request.command, list) {
                        // Na lista do usuário: roda sem perguntar, e o aviso diz por qual linha.
                        notes.push(fl!("agent-request-auto", title = request.title.as_str(), entry = entry));
                        // Sem a tela de confirmação, o campo ignorado (um `worktre`) só aparece aqui.
                        if !request.ignored.is_empty() {
                            notes.push(fl!("agent-request-ignored", fields = request.ignored.join(", ")));
                        }
                        auto.push(request.clone());
                    } else {
                        asked.get_or_insert_with(|| request.title.clone());
                    }
                    self.pending.insert(name, request);
                }
            }
        }
        let started: Vec<Task<Message>> = auto.into_iter().map(|r| self.allow(r, ctx)).collect();
        if let Some(title) = &asked {
            ctx.notify(fl!("agent-request-notify", title = title));
            self.shown = Shown::Request;
            ctx.show_panel(PANEL);
        }
        // Por último: o pedido que espera já tem a aba dele; o que rodou sozinho só tem este aviso.
        for note in notes {
            ctx.notify(note);
        }
        if asked.is_some() {
            return Task::batch(started);
        }
        if !started.is_empty() {
            return Task::batch(started);
        }
        if removed || (self.shown == Shown::Request && self.pending.is_empty()) {
            return self.after_removal(ctx);
        }
        Task::none()
    }

    /// Roda o pedido permitido, se a cópia na tela ainda é a que espera.
    fn allow(&mut self, request: agents::Request, ctx: &mut Context) -> Task<Message> {
        if self.pending.get(&request.name) != Some(&request) {
            return Task::none();
        }
        self.pending.remove(&request.name);
        self.handled.insert(request.name.clone(), Ok(request.clone()));
        self.next_id += 1;
        let done = fl!("agent-done", code = "{code}");
        let (before, after) = done.split_once("{code}").unwrap_or((&done, ""));
        let status = agents::status_path(&self.root, &request.name).to_string_lossy().into_owned();
        let pid = std::process::id().to_string();
        // Com worktree: a mesma pasta relativa, dentro da cópia do agente.
        let cwd = match &request.worktree {
            None => request.cwd.clone(),
            Some(branch) => match worktree::ensure(&self.root, &request.name, branch) {
                Ok(dir) => {
                    let base = self.root.canonicalize().unwrap_or_else(|_| self.root.clone());
                    let rel = request.cwd.strip_prefix(&base).map(Path::to_path_buf).unwrap_or_default();
                    dir.join(rel)
                }
                Err(e) => {
                    let _ = agents::write_status(&self.root, &request.name, &agents::State::Invalid(e.clone()));
                    ctx.notify(fl!("terminal-task-error", error = e));
                    return self.after_removal(ctx);
                }
            },
        };
        let extra = agents::extra(&request.name, request.worktree.as_deref());
        // O mesmo `extra` no `exited` que o script grava: `,"chave":valor,...` (JSON já escapado).
        let tail: String = extra.iter().map(|(k, v)| format!(",{}:{v}", serde_json::Value::from(k.as_str()))).collect();
        // `running` antes de subir: o script grava `exited` por cima no fim.
        let _ = agents::write_status_with(&self.root, &request.name, &agents::State::Running, &extra);
        #[cfg(unix)]
        let mut settings = {
            let args = ["-c", AGENT_SCRIPT, "sh", &request.command, &status, &pid, before, after, &tail].map(str::to_string).to_vec();
            self.settings("/bin/sh".into(), args, &cwd)
        };
        #[cfg(windows)]
        let mut settings = {
            let ps = tea_core::os::find_in_path("pwsh.exe")
                .or_else(|| tea_core::os::find_in_path("powershell.exe"))
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_else(|| "powershell.exe".into());
            let args = ["-NoLogo", "-NoProfile", "-Command", WINDOWS_AGENT_SCRIPT].map(str::to_string).to_vec();
            let mut s = self.settings(ps, args, &cwd);
            s.backend.env.insert("IDETEA_CMD".into(), request.command.clone());
            s.backend.env.insert("IDETEA_STATUS".into(), status);
            s.backend.env.insert("IDETEA_PID".into(), pid);
            s.backend.env.insert("IDETEA_BEFORE".into(), before.to_string());
            s.backend.env.insert("IDETEA_AFTER".into(), after.to_string());
            s.backend.env.insert("IDETEA_TAIL".into(), tail);
            s
        };
        let answer = agents::answer_path(&self.root, &request.name).to_string_lossy().into_owned();
        settings.backend.env.insert("IDETEA_ANSWER".into(), answer);
        let host = self.spawn_in_host(&mut settings, &request.title, ctx);
        match self.new_terminal(settings) {
            Ok(term) => {
                self.clock += 1;
                let mut agent = AgentTerm::new(term, request.name, request.title, request.command, false, self.clock);
                agent.host = host;
                self.agents.push(agent);
                self.shown = Shown::Agent(self.agents.len() - 1);
                ctx.show_panel(PANEL);
                self.focus_current()
            }
            Err(e) => {
                forget_host(host);
                let _ = agents::write_status(&self.root, &request.name, &agents::State::Invalid(e.to_string()));
                ctx.notify(fl!("terminal-task-error", error = e.to_string()));
                self.after_removal(ctx)
            }
        }
    }

    fn refuse(&mut self, name: &str, ctx: &mut Context) -> Task<Message> {
        if let Some(request) = self.pending.remove(name) {
            let _ = agents::write_status(&self.root, name, &agents::State::Refused);
            self.handled.insert(name.to_string(), Ok(request));
        }
        self.after_removal(ctx)
    }

    /// A tela do pedido: tudo o que vai rodar, e os dois botões. Com dois ou mais esperando (RFC 0029), a lista de
    /// todos, cada um com os seus botões, e "Permitir todos" e "Recusar todos" em cima.
    fn request_view(&self) -> Element<'_, Message> {
        let mut col = column![].spacing(8).padding(8);
        if self.pending.len() > 1 {
            let all: Vec<agents::Request> = self.pending.values().cloned().collect();
            let names: Vec<String> = self.pending.keys().cloned().collect();
            let count = all.len();
            col = col.push(column![
                text(fl!("agent-request-batch", count = count)).size(14),
                text(fl!("agent-request-warning")).size(12).style(text::warning),
                row![
                    button(text(fl!("agent-request-allow-all", count = count)).size(13))
                        .on_press(Message::AllowAll(all))
                        .padding([3, 12])
                        .style(button::primary),
                    button(text(fl!("agent-request-refuse-all")).size(13))
                        .on_press(Message::RefuseAll(names))
                        .padding([3, 12])
                        .style(button::secondary),
                ]
                .spacing(8),
            ]
            .spacing(8));
            for request in self.pending.values() {
                col = col.push(container(self.request_card(request, false)).padding(8).width(Fill).style(container::bordered_box));
            }
        } else if let Some(request) = self.pending.values().next() {
            col = col.push(self.request_card(request, true));
        }
        tea_core::style::scrollable(col).height(Fill).into()
    }

    /// Um pedido: quem pede, o comando exato, a pasta, o worktree e os botões (o aviso só quando está sozinho; na
    /// lista ele fica em cima, uma vez).
    fn request_card<'a>(&self, request: &'a agents::Request, alone: bool) -> Element<'a, Message> {
        let who = request.source.as_deref().map_or_else(|| fl!("agent-request-someone"), str::to_string);
        let cwd = request
            .cwd
            .strip_prefix(self.root.canonicalize().unwrap_or_else(|_| self.root.clone()))
            .ok()
            .map(|p| if p.as_os_str().is_empty() { ".".to_string() } else { p.display().to_string() })
            .unwrap_or_else(|| request.cwd.display().to_string());
        let mut col = column![
            text(fl!("agent-request-title", who = who, title = request.title.as_str())).size(14),
            text(fl!("agent-request-command")).size(12).style(text::secondary),
            container(text(request.command.as_str()).font(Font::MONOSPACE).size(13))
                .padding(8)
                .width(Fill)
                .style(container::bordered_box),
            text(fl!("agent-request-cwd", cwd = cwd)).size(12),
        ]
        .spacing(8);
        if let Some(branch) = &request.worktree {
            let path = format!("{}/{}", worktree::DIR, request.name);
            col = col.push(text(fl!("agent-request-worktree", branch = branch.as_str(), path = path)).size(12));
        }
        if !request.ignored.is_empty() {
            col = col.push(text(fl!("agent-request-ignored", fields = request.ignored.join(", "))).size(12).style(text::warning));
        }
        if alone {
            col = col.push(text(fl!("agent-request-warning")).size(12).style(text::warning));
        }
        col.push(
            row![
                button(text(fl!("agent-request-allow")).size(13))
                    .on_press(Message::Allow(Box::new(request.clone())))
                    .padding([3, 12])
                    .style(button::primary),
                button(text(fl!("agent-request-refuse")).size(13))
                    .on_press(Message::Refuse(request.name.clone()))
                    .padding([3, 12])
                    .style(button::secondary),
            ]
            .spacing(8),
        )
        .into()
    }

    /// Mostra um shell (abre um, se não houver) e pega o teclado.
    fn show_shell(&mut self, ctx: &mut Context) -> Task<Message> {
        if !matches!(self.shown, Shown::Shell(i) if i < self.shells.len()) {
            if self.shells.is_empty() && !self.start(ctx) {
                return Task::none();
            }
            self.shown = Shown::Shell(self.shells.len() - 1);
        }
        ctx.show_panel(PANEL);
        self.focus_current()
    }

    /// Cria um terminal já com o tamanho da área. Todo comando ao `iced_term` recalcula linhas e colunas com o
    /// último tamanho recebido; um terminal novo só tem o provisório (80×50 pixels) até o widget medir, e qualquer
    /// coisa antes disso (a saída do shell, um redesenho) o espremia em poucas colunas, quebrando o prompt.
    fn new_terminal(&mut self, mut settings: Settings) -> std::io::Result<Terminal> {
        settings.backend.preamble = std::mem::take(&mut self.next_preamble);
        self.tab_env(&mut settings.backend.env);
        #[cfg(unix)]
        let remote = settings.backend.remote.is_some();
        #[cfg(not(unix))]
        let remote = false;
        let mut term = Terminal::new(self.next_id, settings)?;
        // No host, o terminal começa no tamanho em que o programa desenha, até o widget medir: uma estimativa aqui
        // seria um resize a mais, e o programa (o zsh, o Claude Code) se redesenharia duas vezes.
        if remote {
            return Ok(term);
        }
        // Sem medida ainda (nenhum terminal apareceu), o `iced_term` usaria uma área de 80×50 px: umas 10 colunas e
        // 2 linhas, e a saída de um comando curto sumiria espremida antes de o widget medir. Uma estimativa até lá.
        let size = self.size.unwrap_or(SIZE_GUESS);
        term.handle(iced_term::Command::ProxyToBackend(iced_term::BackendCommand::Resize(Some(size), None)));
        Ok(term)
    }

    /// As abas de terminal do painel, na ordem da barra, com o id do terminal de cada uma. As que estão no editor
    /// ficam de fora.
    fn tabs(&self) -> Vec<(Shown, u64)> {
        self.all_tabs().into_iter().filter(|(_, id)| !self.docked.contains_key(id)).collect()
    }

    /// Todas as abas, as do editor também.
    fn all_tabs(&self) -> Vec<(Shown, u64)> {
        let shells = self.shells.iter().enumerate().map(|(i, s)| (Shown::Shell(i), s.term.id));
        let task = self.task.iter().map(|t| (Shown::Task, t.term.id));
        let agents = self.agents.iter().enumerate().map(|(i, a)| (Shown::Agent(i), a.term.id));
        shells.chain(task).chain(agents).collect()
    }

    /// O nome da aba: o que o usuário deu; senão, num shell, o título que ele manda; senão, o padrão do tipo.
    fn tab_label(&self, shown: Shown, id: u64) -> String {
        if let Some(name) = self.names.get(&id) {
            return name.clone();
        }
        match shown {
            Shown::Shell(i) => match self.activity.get(&id).and_then(activity::Activity::title) {
                Some(title) => title.to_string(),
                None => fl!("terminal-tab-n", number = self.shells.get(i).map_or(0, |s| s.number)),
            },
            Shown::Task => fl!("terminal-tab-task", name = self.task.as_ref().map_or("", |t| t.name.as_str())),
            Shown::Agent(i) => fl!("terminal-tab-agent", title = self.agents.get(i).map_or("", |a| a.title.as_str())),
            Shown::Request => String::new(),
        }
    }

    /// O estado da aba em texto (tooltip e paleta); vazio quando não há nada a dizer.
    fn state_text(state: activity::State) -> String {
        match state {
            activity::State::Idle => String::new(),
            activity::State::Running => fl!("terminal-state-running"),
            activity::State::Unseen => fl!("terminal-state-unseen"),
            activity::State::Attention(activity::Attention::Bell) => fl!("terminal-state-bell"),
            activity::State::Attention(activity::Attention::Asked) => fl!("terminal-state-attention"),
            activity::State::Attention(activity::Attention::TurnDone) => fl!("terminal-state-turn-done"),
            activity::State::Exited(code) => fl!("terminal-state-exited", code = code),
        }
    }

    fn state_of(&self, id: u64, now: Instant) -> activity::State {
        self.activity.get(&id).map_or(activity::State::Idle, |a| a.state(now))
    }

    /// Mostra a aba do terminal `id` (se ainda existe) e abre o painel.
    fn show_id(&mut self, id: u64, ctx: &mut Context) -> Task<Message> {
        if self.docked.contains_key(&id) {
            return self.show_in_editor(id, ctx);
        }
        let Some((shown, _)) = self.tabs().into_iter().find(|(_, t)| *t == id) else { return Task::none() };
        if self.split.is_some_and(|sp| sp.other == id) {
            self.focus_side(id);
        } else {
            self.shown = shown;
        }
        if let Shown::Agent(i) = shown {
            self.clock += 1;
            self.agents[i].used = self.clock;
        }
        ctx.show_panel(PANEL);
        self.focus_current()
    }

    /// A aba seguinte (ou a anterior), dando a volta.
    fn cycle(&mut self, forward: bool, ctx: &mut Context) -> Task<Message> {
        let tabs = self.tabs();
        if tabs.is_empty() {
            return self.show_shell(ctx);
        }
        let at = tabs.iter().position(|(s, _)| *s == self.shown);
        let next = match (at, forward) {
            (None, _) => 0,
            (Some(i), true) => (i + 1) % tabs.len(),
            (Some(i), false) => (i + tabs.len() - 1) % tabs.len(),
        };
        self.show_id(tabs[next].1, ctx)
    }

    /// A próxima aba (depois da atual, dando a volta) que pede atenção.
    fn next_attention(&mut self, ctx: &mut Context) -> Task<Message> {
        let tabs = self.all_tabs();
        let now = Instant::now();
        let at = tabs.iter().position(|(s, _)| *s == self.shown).map_or(0, |i| i + 1);
        let found = (0..tabs.len())
            .map(|k| tabs[(at + k) % tabs.len()].1)
            .find(|id| matches!(self.state_of(*id, now), activity::State::Attention(_)));
        match found {
            Some(id) => self.show_id(id, ctx),
            None => {
                ctx.notify(fl!("terminal-no-attention"));
                Task::none()
            }
        }
    }

    /// "Terminal: ir para…": as abas com o estado, para escolher pelo nome.
    fn pick_tab(&self, ctx: &mut Context) {
        let now = Instant::now();
        let mut pick = tea_core::pick::Pick::new(fl!("terminal-goto-placeholder"));
        for (shown, id) in self.all_tabs() {
            let detail = Self::state_text(self.state_of(id, now));
            pick = pick.item(Some(Icon::Terminal), self.tab_label(shown, id), detail, Message::ShowId(id));
        }
        ctx.pick(pick);
    }

    /// Pergunta o nome da aba: o texto digitado vira o nome; o item volta ao padrão.
    fn ask_rename(&self, id: u64, ctx: &mut Context) {
        let mut pick = tea_core::pick::Pick::new(fl!("terminal-rename-placeholder"));
        if self.names.contains_key(&id) {
            pick = pick.item(None, fl!("terminal-rename-reset"), String::new(), Message::Rename(id, String::new()));
        }
        ctx.pick(pick.create(fl!("terminal-rename-to"), move |name| Message::Rename(id, name)));
    }

    /// Fechar a aba na tela mata o que roda nela: um agente ou uma tarefa que ainda não terminou pergunta antes.
    /// Um shell fecha direto, como sempre (a IDE não sabe se há um comando rodando dentro dele).
    fn close_asking(&mut self, ctx: &mut Context) -> Task<Message> {
        match self.current().map(|t| t.id) {
            Some(id) => self.close_id_asking(id, ctx),
            None => self.close_current(ctx),
        }
    }

    /// As abas que valem a pena reabrir: os shells e os agentes do lançador ainda vivos; com `persist`, também a
    /// tarefa e os agentes de pedidos que ainda rodam no host; mais os agentes da sessão anterior que o usuário ainda
    /// não respondeu (fechar a IDE antes de responder não os perde).
    fn snapshot(&self) -> saved::Saved {
        let current = self.current().map(|t| t.id);
        let beside = |id: u64| self.split.filter(|s| s.other == id).map(|s| s.right);
        let hook = |host: Option<u64>, id: u64| host.map(|_| self.hook_of(id));
        let shells = self.shells.iter().map(|s| saved::Tab {
            name: self.names.get(&s.term.id).cloned(),
            dir: s.term.shell_pid().and_then(tea_core::os::process_cwd).filter(|d| *d != self.root && d.is_dir()),
            active: current == Some(s.term.id),
            beside: beside(s.term.id),
            host: s.host,
            hook: hook(s.host, s.term.id),
            editor: self.docked.contains_key(&s.term.id),
            ..saved::Tab::default()
        });
        let agents = self.agents.iter().filter(|a| a.launched && !a.ended).map(|a| saved::Tab {
            kind: saved::Kind::Agent,
            name: self.names.get(&a.term.id).cloned(),
            title: a.title.clone(),
            command: a.command.clone(),
            worktree: a.branch.clone(),
            session: a.session.clone(),
            active: current == Some(a.term.id),
            beside: beside(a.term.id),
            host: a.host,
            hook: hook(a.host, a.term.id),
            status: a.host.and(self.exit_watch.iter().find(|(id, _)| *id == a.term.id).map(|(_, p)| p.clone())),
            editor: self.docked.contains_key(&a.term.id),
            ..saved::Tab::default()
        });
        let task = self.task.iter().filter(|t| t.host.is_some() && !t.reported).map(|t| saved::Tab {
            kind: saved::Kind::Task,
            name: self.names.get(&t.term.id).cloned(),
            title: t.name.clone(),
            active: current == Some(t.term.id),
            beside: beside(t.term.id),
            host: t.host,
            hook: hook(t.host, t.term.id),
            status: Some(t.status_path.clone()),
            editor: self.docked.contains_key(&t.term.id),
            ..saved::Tab::default()
        });
        let requests = self.requests_to_keep().map(|a| saved::Tab {
            kind: saved::Kind::Request,
            name: self.names.get(&a.term.id).cloned(),
            title: a.title.clone(),
            command: a.command.clone(),
            active: current == Some(a.term.id),
            beside: beside(a.term.id),
            host: a.host,
            hook: hook(a.host, a.term.id),
            request: Some(a.name.clone()),
            editor: self.docked.contains_key(&a.term.id),
            ..saved::Tab::default()
        });
        let tabs = shells.chain(agents).chain(task).chain(requests).chain(self.to_resume.iter().cloned()).collect();
        saved::Saved { root: self.root.clone(), tabs }
    }

    /// Os agentes de pedidos que voltam ao reabrir: rodando no host, com o pedido ainda de pé.
    fn requests_to_keep(&self) -> impl Iterator<Item = &AgentTerm> + '_ {
        self.agents.iter().filter(|a| !a.launched && !a.detached && !a.ended && a.host.is_some())
    }

    /// Ao fechar, com `keep_scrollback`: o texto de cada aba, na ordem de [`Self::snapshot`]. Desligado, apaga o
    /// que houver. Uma aba no host não precisa: a tela volta dele.
    fn save_texts(&self) {
        let Some(path) = &self.saved_path else { return };
        let dir = saved::Saved::text_dir(path);
        if !self.keep_scrollback {
            let _ = std::fs::remove_dir_all(dir);
            return;
        }
        let shells = self.shells.iter().map(|s| Some(s.term.text(KEEP_LINES)));
        let agents = self.agents.iter().filter(|a| a.launched && !a.ended).map(|a| Some(a.term.text(KEEP_LINES)));
        let task = self.task.iter().filter(|t| t.host.is_some() && !t.reported).map(|_| None);
        let requests = self.requests_to_keep().map(|_| None);
        // Os que esperavam resposta guardam o texto que trouxeram (sem a linha de separação, que volta nova).
        let waiting = self.to_resume.iter().map(|t| t.text.as_ref().map(|b| previous_text(b)));
        let texts: Vec<Option<String>> = shells.chain(agents).chain(task).chain(requests).chain(waiting).collect();
        saved::write_texts(&dir, &texts);
    }

    /// Ao fechar: os terminais do host que não voltam (um agente ou uma tarefa que já terminou e só espera o Enter)
    /// são encerrados, para não sobrar órfão.
    fn forget_finished(&self) {
        let agents = self.agents.iter().filter(|a| a.ended || a.detached && !a.launched).map(|a| a.host);
        let task = self.task.iter().filter(|t| t.reported).map(|t| t.host);
        for host in agents.chain(task) {
            forget_host(host);
        }
    }

    /// Grava as abas se mudaram desde a última vez.
    fn save_tabs(&mut self) {
        let Some(path) = self.saved_path.clone() else { return };
        let now = self.snapshot();
        if self.last_saved.as_ref() != Some(&now) {
            now.save(&path);
            self.last_saved = Some(now);
        }
    }

    /// Reabre o que estava aberto: os shells voltam sozinhos; os agentes esperam o usuário (um agente roda comandos,
    /// e nada roda sem ele ver). Com `persist`, o que ainda roda no host volta ligado, sem perguntar: shells,
    /// agentes, a tarefa e os pedidos. Depois, os terminais do host que nenhuma aba reclamou.
    fn restore(&mut self, saved: saved::Saved, ctx: &mut Context) -> Task<Message> {
        let mut active = None;
        let mut beside = None;
        let mut polls = Vec::new();
        let mut requests = None;
        let mut to_dock = Vec::new();
        for tab in saved.tabs {
            let (name, hook, is_active, side, host_id) = (tab.name.clone(), tab.hook.clone(), tab.active, tab.beside, tab.host);
            let in_editor = tab.editor;
            let shown = match tab.kind {
                saved::Kind::Shell => {
                    self.next_preamble = tab.text.unwrap_or_default();
                    // A pasta que sumiu (ou é de outro lugar que não existe mais) vira a raiz.
                    let dir = tab.dir.filter(|d| d.is_dir()).unwrap_or_else(|| self.root.clone());
                    if !self.start_shell(&dir, tab.host, ctx) {
                        continue;
                    }
                    Shown::Shell(self.shells.len() - 1)
                }
                saved::Kind::Agent => match tab.host.and_then(|id| self.reattached(id, &self.root.clone())) {
                    Some(term) => {
                        let branch = tab.worktree.clone();
                        let name = match &branch {
                            Some(b) => worktree_name(b),
                            None => format!("launch-{}", term.id),
                        };
                        if let Some(status) = tab.status {
                            if self.exit_watch.is_empty() {
                                polls.push(later(TASK_POLL, Message::ExitPoll));
                            }
                            self.exit_watch.push((term.id, status));
                        }
                        self.clock += 1;
                        let mut agent = AgentTerm::new(term, name, tab.title, tab.command, true, self.clock);
                        agent.worktree_on_close = branch.is_some();
                        agent.branch = branch;
                        agent.session = tab.session;
                        agent.host = tab.host;
                        self.agents.push(agent);
                        Shown::Agent(self.agents.len() - 1)
                    }
                    None => {
                        self.to_resume.push(tab);
                        continue;
                    }
                },
                saved::Kind::Task => {
                    let Some(term) = tab.host.and_then(|id| self.reattached(id, &self.root.clone())) else { continue };
                    let reported = tab.status.is_none();
                    let status_path = tab.status.unwrap_or_default();
                    self.task = Some(TaskTerm { term, name: tab.title, status_path, reported, host: tab.host });
                    if !reported {
                        polls.push(later(TASK_POLL, Message::TaskPoll));
                    }
                    Shown::Task
                }
                saved::Kind::Request => {
                    let found = requests.get_or_insert_with(|| agents::scan(&self.root));
                    let request = tab.request.as_ref().and_then(|n| found.get(n)).and_then(|r| r.as_ref().ok()).cloned();
                    match self.reattach_request(tab.host, request) {
                        Some(i) => Shown::Agent(i),
                        None => continue,
                    }
                }
            };
            let Some(id) = self.terms_of(shown) else { continue };
            if let Some(name) = name {
                self.names.insert(id, name);
            }
            // Religado ao host: os hooks dele ainda usam o valor da IDE que o abriu.
            if let Some(hook) = hook
                && host_id.is_some()
                && self.host_of(id) == host_id
            {
                self.hooks.insert(id, hook);
            }
            if in_editor {
                to_dock.push(id);
                continue;
            }
            if is_active {
                active = Some(shown);
            }
            if let Some(right) = side {
                beside = Some(Split { other: id, right });
            }
        }
        if let Some(shown) = active.or_else(|| (!self.shells.is_empty()).then_some(Shown::Shell(0))) {
            self.shown = shown;
        } else if !self.agents.is_empty() {
            self.shown = Shown::Agent(0);
        } else if self.task.is_some() {
            self.shown = Shown::Task;
        }
        self.split = beside.filter(|s| self.current().is_some_and(|t| t.id != s.other));
        // Os do editor voltam para lá, sem tirar o foco do que estiver aberto.
        for id in to_dock {
            self.dock(id, false, ctx);
        }
        self.find_orphans();
        self.warn_other_hosts(ctx);
        if self.to_resume.is_empty() {
            self.ask_orphans(ctx);
        } else {
            self.ask_resume(ctx);
        }
        Task::batch(polls)
    }

    /// O id do terminal de uma aba.
    fn terms_of(&self, shown: Shown) -> Option<u64> {
        match shown {
            Shown::Shell(i) => self.shells.get(i).map(|s| s.term.id),
            Shown::Agent(i) => self.agents.get(i).map(|a| a.term.id),
            Shown::Task => self.task.as_ref().map(|t| t.term.id),
            Shown::Request => None,
        }
    }

    /// O id no host do terminal `id` desta IDE.
    fn host_of(&self, id: u64) -> Option<u64> {
        let shells = self.shells.iter().map(|s| (s.term.id, s.host));
        let agents = self.agents.iter().map(|a| (a.term.id, a.host));
        let task = self.task.iter().map(|t| (t.term.id, t.host));
        shells.chain(agents).chain(task).find(|(t, _)| *t == id).and_then(|(_, h)| h)
    }

    /// Religa o agente de um pedido que ainda roda no host, se o pedido continua de pé: a IDE passa a ser a dona
    /// dele (o status volta a `running` com o pid desta). Um pedido que sumiu (quem pediu apagou) ou que outra IDE
    /// já deu por perdido encerra o terminal. Devolve a posição da aba.
    fn reattach_request(&mut self, host: Option<u64>, request: Option<agents::Request>) -> Option<usize> {
        let id = host?;
        let status = request.as_ref().and_then(|r| agents::read_status(&self.root, &r.name));
        let state = status.as_ref().map(|d| d.state.as_str());
        let Some(request) = request.filter(|_| matches!(state, Some("running" | "exited"))) else {
            forget_host(Some(id));
            return None;
        };
        let term = self.reattached(id, &self.root.clone())?;
        if state == Some("running") {
            let extra = agents::extra(&request.name, request.worktree.as_deref());
            let _ = agents::write_status_with(&self.root, &request.name, &agents::State::Running, &extra);
        }
        self.handled.insert(request.name.clone(), Ok(request.clone()));
        self.clock += 1;
        let mut agent = AgentTerm::new(term, request.name, request.title, request.command, false, self.clock);
        agent.host = Some(id);
        // Terminou com a IDE fechada: o script só espera o Enter.
        if let Some(code) = status.filter(|d| d.state == "exited").map(|d| d.code.unwrap_or(1)) {
            agent.ended = true;
            self.activity.entry(agent.term.id).or_default().exited(code);
        }
        self.agents.push(agent);
        Some(self.agents.len() - 1)
    }

    /// Guarda os terminais do host deste projeto que ainda rodam sem nenhuma aba (a IDE caiu antes de gravar as
    /// abas, ou as abas foram apagadas).
    fn find_orphans(&mut self) {
        #[cfg(unix)]
        {
            let known: Vec<u64> = self.shells.iter().map(|s| s.host).chain(self.agents.iter().map(|a| a.host)).chain(self.task.iter().map(|t| t.host)).flatten().collect();
            self.orphans = host::orphans(&self.root, &known).into_iter().map(|o| (o.id, o.title, o.hook)).collect();
        }
    }

    /// Avisa dos terminais do projeto que rodam num host de outra versão do protocolo (a IDE foi atualizada com eles
    /// vivos): esta IDE não os religa, e eles seguem até terminar. O `idetea status` os lista, com o pid do host.
    fn warn_other_hosts(&self, ctx: &mut Context) {
        #[cfg(unix)]
        for h in tea_pty_host::other_hosts(&self.root) {
            let running = h.terminals.iter().filter(|t| t["running"] == true).count();
            if running > 0 {
                let pid = h.pid.map_or_else(|| "?".to_string(), |p| p.to_string());
                ctx.notify(fl!("terminal-other-host", count = running, pid = pid, ide = h.ide));
            }
        }
        #[cfg(not(unix))]
        let _ = ctx;
    }

    /// Pergunta o que fazer com os órfãos, se houver.
    fn ask_orphans(&self, ctx: &mut Context) {
        if self.orphans.is_empty() {
            return;
        }
        let ids: Vec<u64> = self.orphans.iter().map(|(id, ..)| *id).collect();
        let names: Vec<String> = self.orphans.iter().map(|(id, title, _)| orphan_label(*id, title)).collect();
        ctx.show_dialog(
            tea_core::Dialog::new(
                fl!("terminal-orphans-title"),
                fl!("terminal-orphans-message", count = names.len(), names = names.join(", ")),
            )
            .button(fl!("terminal-orphans-attach"), tea_core::ButtonKind::Primary, Message::OrphansAttach(ids.clone()))
            .button(fl!("terminal-orphans-kill"), tea_core::ButtonKind::Danger, Message::OrphansKill(ids))
            .cancel(fl!("terminal-orphans-leave")),
        );
    }

    /// Religa os órfãos, cada um numa aba (como shell: fechar a aba o encerra).
    fn attach_orphans(&mut self, ids: &[u64], ctx: &mut Context) -> Task<Message> {
        let mut shown = None;
        for &id in ids {
            let (title, hook) =
                self.orphans.iter().find(|(o, ..)| *o == id).map(|(_, t, h)| (t.clone(), h.clone())).unwrap_or_default();
            let Some(term) = self.reattached(id, &self.root.clone()) else { continue };
            if !title.is_empty() {
                self.names.insert(term.id, title);
            }
            // Os hooks do programa continuam gravando com o valor que ele recebeu.
            if tab_hooks::owner_and_id(&hook).is_some() {
                self.hooks.insert(term.id, hook);
            }
            if self.shells.is_empty() {
                self.next_number = 0;
            }
            self.next_number += 1;
            self.shells.push(Shell { term, number: self.next_number, host: Some(id) });
            shown = Some(Shown::Shell(self.shells.len() - 1));
        }
        self.orphans.retain(|(o, ..)| !ids.contains(o));
        let Some(shown) = shown else { return Task::none() };
        self.shown = shown;
        ctx.show_panel(PANEL);
        self.focus_current()
    }

    fn ask_resume(&self, ctx: &mut Context) {
        if self.to_resume.is_empty() {
            return;
        }
        let names: Vec<String> = self.to_resume.iter().map(|t| t.name.clone().unwrap_or_else(|| t.title.clone())).collect();
        ctx.show_dialog(
            tea_core::Dialog::new(
                fl!("terminal-resume-title"),
                fl!("terminal-resume-message", count = names.len(), names = names.join(", ")),
            )
            .button(fl!("terminal-resume-all"), tea_core::ButtonKind::Primary, Message::ResumeAll)
            .button(fl!("terminal-resume-pick"), tea_core::ButtonKind::Secondary, Message::ResumePick)
            .button(fl!("terminal-resume-none"), tea_core::ButtonKind::Secondary, Message::ResumeNone),
        );
    }

    fn pick_resume(&self, ctx: &mut Context) {
        let mut pick = tea_core::pick::Pick::new(fl!("terminal-resume-pick-placeholder"));
        for (i, tab) in self.to_resume.iter().enumerate() {
            let label = tab.name.clone().unwrap_or_else(|| tab.title.clone());
            let how = if tea_core::coding_agents::resume_command(&tab.command, tab.session.as_deref()).is_some() {
                fl!("terminal-resume-same")
            } else {
                fl!("terminal-resume-new")
            };
            let detail = match &tab.worktree {
                Some(branch) => format!("{how} · {branch}"),
                None => how,
            };
            pick = pick.item(Some(Icon::Terminal), label, detail, Message::ResumeOne(i));
        }
        ctx.pick(pick);
    }

    /// Abre de novo um agente da sessão anterior, na mesma pasta (ou worktree): na mesma conversa quando o agente
    /// sabe retomar (Claude Code, Codex), senão numa conversa nova.
    fn resume(&mut self, tab: saved::Tab, ctx: &mut Context) -> Task<Message> {
        let before = self.agents.len();
        let (shown_before, split_before) = (self.shown, self.split);
        // O título é o nome do lançador (`"Nome · branch"` numa worktree).
        let launcher = tab.title.split(" · ").next().unwrap_or_default();
        let resume = tea_core::coding_agents::resume_with(launcher, &tab.command, tab.session.as_deref(), &user_launchers());
        let command = resume.clone().unwrap_or_else(|| tab.command.clone());
        // O agente que retoma a conversa a redesenha; o que abre uma nova mostra o texto da vez anterior.
        if resume.is_none() {
            self.next_preamble = tab.text.clone().unwrap_or_default();
        }
        let task = self.launch_agent(&tab.title, &command, tab.worktree.as_deref(), tab.editor, ctx);
        if self.agents.len() > before
            && let Some(agent) = self.agents.last_mut()
        {
            // Guarda o comando de abrir, não o de retomar: a próxima retomada parte dele.
            agent.command = tab.command;
            agent.session = tab.session;
            agent.resumed_at = resume.is_some().then(Instant::now);
            if let Some(name) = tab.name {
                self.names.insert(agent.term.id, name);
            }
            // Abrir mostra o agente; volta ao que estava se não era ele a aba da tela, e ele volta ao lado se
            // estava lá.
            let id = agent.term.id;
            if !tab.active && shown_before != Shown::Request && self.shells.len() + self.agents.len() > 1 {
                self.shown = shown_before;
                self.split = split_before;
            }
            if let Some(right) = tab.beside
                && self.current().is_some_and(|t| t.id != id)
            {
                self.split = Some(Split { other: id, right });
            }
        }
        task
    }

    /// Procura no terminal da tela e marca se achou.
    fn find_in_current(&mut self, older: bool) {
        let Some(text) = self.find.clone() else { return };
        let Some(term) = self.current_mut() else { return };
        let found = term.handle(iced_term::Command::ProxyToBackend(iced_term::BackendCommand::Search { text: text.clone(), older }));
        self.find_missing = !text.is_empty() && found != Action::SearchResult(true);
    }

    fn find_toggle(&mut self) -> Task<Message> {
        if self.find.take().is_some() {
            if let Some(term) = self.current_mut() {
                term.handle(iced_term::Command::ProxyToBackend(iced_term::BackendCommand::ClearSelection));
            }
            self.find_missing = false;
            return self.focus_current();
        }
        if self.current().is_none() {
            return Task::none();
        }
        self.find = Some(String::new());
        Task::batch([operation::focus(find_input_id()), operation::select_all(find_input_id())])
    }

    /// Um evento do alacritty de um terminal: saída, sino ou título mudam o estado da aba.
    fn track(&mut self, id: u64, event: &iced_term::AlacrittyEvent) {
        use iced_term::AlacrittyEvent as E;
        match event {
            E::Wakeup => self.activity.entry(id).or_default().output(Instant::now()),
            E::Bell => self.activity.entry(id).or_default().attention(activity::Attention::Bell),
            E::Title(title) => self.activity.entry(id).or_default().set_title(Some(title)),
            E::ResetTitle => self.activity.entry(id).or_default().set_title(None),
            _ => {}
        }
    }

    /// Depois de cada mensagem: a aba na tela foi vista, os terminais que saíram deixam de ter estado, e o
    /// "rodando" ganha uma revisão se ainda houver algum.
    fn after_update(&mut self, ctx: &mut Context) -> Task<Message> {
        // Terminais do editor que saíram (o processo acabou, o pedido sumiu): a aba sai junto.
        let gone: Vec<u64> = self.docked.keys().filter(|id| !self.all_terms().any(|t| t.id == **id)).copied().collect();
        for id in gone {
            self.left_editor(id, ctx);
        }
        self.reselect();
        if self.split.is_some_and(|s| self.docked.contains_key(&s.other)) {
            self.split = None;
        }
        if let Some(id) = self.current().map(|t| t.id) {
            self.activity.entry(id).or_default().seen();
        }
        for id in &self.editor_shown {
            if self.docked.contains_key(id) {
                self.activity.entry(*id).or_default().seen();
            }
        }
        // O outro lado sumiu, ou virou o mesmo terminal do lado com foco: um lado só.
        if let Some(split) = self.split {
            let current = self.current().map(|t| t.id);
            if current.is_none() || current == Some(split.other) || !self.all_terms().any(|t| t.id == split.other) {
                self.split = None;
            } else {
                self.activity.entry(split.other).or_default().seen();
            }
        }
        if self.activity.len() > self.shells.len() + self.agents.len() + usize::from(self.task.is_some()) {
            let alive: Vec<u64> = self.all_terms().map(|t| t.id).collect();
            self.activity.retain(|id, _| alive.contains(id));
            self.exit_watch.retain(|(id, _)| alive.contains(id));
            self.names.retain(|id, _| alive.contains(id));
        }
        // O nome ou o estado de uma aba do editor mudou: o núcleo redesenha a aba.
        let ids: Vec<u64> = self.docked.keys().copied().collect();
        for id in ids {
            if let Some(tab) = self.editor_tab_for(id, false)
                && self.docked.get(&id) != Some(&tab)
            {
                self.docked.insert(id, tab.clone());
                ctx.editor_tab(tab);
            }
        }
        self.save_tabs();
        let now = Instant::now();
        if self.ticking || !self.activity.values().any(|a| a.ticking(now)) {
            return Task::none();
        }
        self.ticking = true;
        later(Duration::from_millis(500), Message::ActivityTick)
    }

    /// Os agentes do lançador que já gravaram o código de saída (o script ainda espera o Enter).
    fn poll_exits(&mut self, ctx: &mut Context) -> Task<Message> {
        let mut done = Vec::new();
        for (id, path) in &self.exit_watch {
            let Ok(text) = std::fs::read_to_string(path) else { continue };
            let code = serde_json::from_str::<serde_json::Value>(&text)
                .ok()
                .and_then(|v| v.get("code").and_then(serde_json::Value::as_i64))
                .and_then(|n| i32::try_from(n).ok())
                .unwrap_or(1);
            let _ = std::fs::remove_file(path);
            done.push((*id, code));
        }
        for (id, code) in done {
            self.exit_watch.retain(|(i, _)| *i != id);
            self.activity.entry(id).or_default().exited(code);
            // Terminou: não recebe mais o `Ctrl+L`.
            if let Some(agent) = self.agents.iter_mut().find(|a| a.term.id == id) {
                agent.ended = true;
                // Saiu com erro logo depois de retomar: a conversa provavelmente não existe mais.
                if code != 0 && agent.resumed_at.is_some_and(|t| t.elapsed() < RESUME_FAILS_WITHIN) {
                    ctx.notify(fl!("terminal-resume-failed", title = agent.title.as_str(), code = code));
                }
            }
        }
        if self.exit_watch.is_empty() { Task::none() } else { later(TASK_POLL, Message::ExitPoll) }
    }

    /// O que define onde o desenho de um terminal fica: qual terminal (pelo id, não pela posição: fechar uma aba
    /// põe outro terminal no mesmo índice), o que está na tela e se a barra aparece.
    fn layout(&self) -> (Option<u64>, Shown, bool, Option<Split>) {
        (self.current().map(|t| t.id), self.shown, self.showing(), self.split)
    }

    /// O `iced_term` guarda o desenho com a posição na tela dentro; quando a barra aparece ou some, ou outra aba
    /// volta, o desenho velho sairia no lugar antigo (por cima da barra). Reaplicar a fonte limpa esse cache.
    ///
    /// Só no terminal que vai aparecer (RFC 0024, M1.4): os escondidos não desenham, e cada um passa por aqui quando
    /// volta para a tela. Trocar de aba custa uma grade, não uma por terminal aberto.
    fn redraw_if_moved(&mut self, before: (Option<u64>, Shown, bool, Option<Split>)) {
        // Sem medida ainda, não há desenho velho; e reaplicar a fonte recalcularia o tamanho com o provisório.
        if self.layout() == before || self.size.is_none() {
            return;
        }
        let font = self.font();
        if let Some(term) = self.current_mut() {
            term.handle(iced_term::Command::ChangeFont(font.clone()));
        }
        if let Some(other) = self.split.map(|s| s.other)
            && let Some(term) = self.term_mut(other)
        {
            term.handle(iced_term::Command::ChangeFont(font));
        }
    }

    fn term_mut(&mut self, id: u64) -> Option<&mut Terminal> {
        self.all_terms_mut().find(|t| t.id == id)
    }

    /// Divide o painel: um shell novo ao lado, com o foco. Já dividido: volta a um lado só.
    fn split_toggle(&mut self, ctx: &mut Context) -> Task<Message> {
        if self.split.take().is_some() {
            return self.focus_current();
        }
        let Some(before) = self.current().map(|t| t.id) else { return self.show_shell(ctx) };
        if !self.start(ctx) {
            return Task::none();
        }
        self.split = Some(Split { other: before, right: false });
        ctx.show_panel(PANEL);
        self.focus_current()
    }

    /// O usuário mexeu no terminal `id` (clicou, digitou, selecionou). Se é o do outro lado, o foco passa para lá.
    fn focus_side(&mut self, id: u64) {
        let Some(split) = self.split else { return };
        if split.other != id {
            return;
        }
        let Some(current) = self.current().map(|t| t.id) else { return };
        let Some((shown, _)) = self.tabs().into_iter().find(|(_, t)| *t == id) else { return };
        self.shown = shown;
        self.split = Some(Split { other: current, right: !split.right });
    }

    fn on_event_inner(&mut self, event: &CoreEvent, ctx: &mut Context) -> Task<Message> {
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        if let CoreEvent::PanelsVisible(shown) = event {
            self.runs.visible = shown.contains(&runs_panel::RUNS);
            return Task::none();
        }
        // Aberto pela barra de ícones: já sobe o shell e pega o teclado.
        if let CoreEvent::PanelShown(PANEL) = event {
            if !self.showing() {
                if !self.pending.is_empty() {
                    self.shown = Shown::Request;
                } else if !self.shells.is_empty() {
                    self.shown = Shown::Shell(self.shells.len() - 1);
                } else if self.task.is_some() {
                    self.shown = Shown::Task;
                } else if !self.start(ctx) {
                    return Task::none();
                }
            }
            return self.focus_current();
        }
        if let CoreEvent::RunTask { name, command, cwd, done } = event {
            return self.run_task(name, command, cwd, done, ctx);
        }
        if let CoreEvent::LaunchAgent { title, command, worktree, intro, in_editor } = event {
            // O Claude Code abre numa conversa com id escolhido aqui: é ela que volta ao reabrir (RFC 0024, M2).
            let (command, session) = match tea_core::coding_agents::with_new_session(command) {
                Some((with_id, id)) => (with_id, Some(id)),
                None => (command.clone(), None),
            };
            let before = self.agents.len();
            let task = self.launch_agent_with(title, &command, worktree.as_deref(), intro.as_ref(), *in_editor, ctx);
            if self.agents.len() > before
                && let Some(agent) = self.agents.last_mut()
            {
                agent.session = session;
            }
            return task;
        }
        if let CoreEvent::SendToAgent { text } = event {
            return self.send_to_agent(text, ctx);
        }
        if let CoreEvent::EditorTabClose { key } = event {
            return self.close_id_asking(*key, ctx);
        }
        if let CoreEvent::EditorTabs { shown, active } = event {
            let newly: Vec<u64> = shown.iter().filter(|id| !self.editor_shown.contains(id)).copied().collect();
            let focus = (*active != self.editor_active).then_some(*active).flatten();
            self.editor_shown = shown.clone();
            self.editor_active = *active;
            // Volta à tela em outro lugar: o desenho guardado tem a posição antiga (ver `redraw_if_moved`).
            if self.size.is_some() {
                let font = self.font();
                for id in newly {
                    if let Some(term) = self.term_mut(id) {
                        term.handle(iced_term::Command::ChangeFont(font.clone()));
                    }
                }
            }
            return match focus.and_then(|id| self.all_terms().find(|t| t.id == id)) {
                Some(term) => TerminalView::focus(term.widget_id().clone()),
                None => Task::none(),
            };
        }
        if let CoreEvent::ConfigReloaded = event {
            let config = terminal_config(&self.root);
            self.scrollback = config.scrollback;
            self.keep_scrollback = config.keep_scrollback;
            self.persist = config.persist;
            self.persist_days = config.persist_days;
        }
        if let CoreEvent::Closing = event {
            self.save_tabs();
            self.save_texts();
            self.forget_finished();
        }
        if let CoreEvent::Appearance { theme, font_size, code_font } = event {
            self.theme = theme.clone();
            self.font_size = *font_size;
            self.code_font = *code_font;
            let font = self.font();
            for term in self.all_terms_mut() {
                term.handle(iced_term::Command::ChangeTheme(Box::new(palette_for(theme))));
                term.handle(iced_term::Command::ChangeFont(font.clone()));
            }
        }
        Task::none()
    }

    fn on_command_inner(&mut self, command: &str, ctx: &mut Context) -> Task<Message> {
        match command {
            #[cfg(any(target_os = "linux", target_os = "macos"))]
            "terminal.runs" => {
                ctx.toggle_panel(runs_panel::RUNS);
                Task::none()
            }
            "terminal.focus" => self.show_shell(ctx),
            "terminal.new" => {
                if !self.start(ctx) {
                    return Task::none();
                }
                ctx.show_panel(PANEL);
                self.focus_current()
            }
            "terminal.close" => self.close_asking(ctx),
            "terminal.next" => self.cycle(true, ctx),
            "terminal.prev" => self.cycle(false, ctx),
            "terminal.goto" => {
                self.pick_tab(ctx);
                Task::none()
            }
            "terminal.next_attention" => self.next_attention(ctx),
            "terminal.split" => self.split_toggle(ctx),
            "terminal.resume" => {
                if self.to_resume.is_empty() {
                    ctx.notify(fl!("terminal-resume-nothing"));
                } else {
                    self.pick_resume(ctx);
                }
                Task::none()
            }
            "terminal.orphans" => {
                self.find_orphans();
                self.warn_other_hosts(ctx);
                if self.orphans.is_empty() {
                    ctx.notify(fl!("terminal-orphans-nothing"));
                } else {
                    self.ask_orphans(ctx);
                }
                Task::none()
            }
            "terminal.find" => {
                ctx.show_panel(PANEL);
                if self.find.is_some() {
                    return Task::batch([operation::focus(find_input_id()), operation::select_all(find_input_id())]);
                }
                self.find_toggle()
            }
            "terminal.rename" => {
                if let Some(id) = self.current().map(|t| t.id) {
                    self.ask_rename(id, ctx);
                }
                Task::none()
            }
            // Do menu da aba do editor: renomeia a aba com o foco no editor.
            "terminal.rename_editor" => {
                if let Some(id) = self.editor_active.filter(|id| self.docked.contains_key(id)) {
                    self.ask_rename(id, ctx);
                }
                Task::none()
            }
            "terminal.to_editor" => match self.current().map(|t| t.id) {
                Some(id) => {
                    self.dock(id, true, ctx);
                    Task::none()
                }
                None => {
                    ctx.notify(fl!("terminal-nothing-to-move"));
                    Task::none()
                }
            },
            "terminal.to_panel" => match self.editor_active.filter(|id| self.docked.contains_key(id)) {
                Some(id) => self.undock(id, ctx),
                None => {
                    ctx.notify(fl!("terminal-not-in-editor"));
                    Task::none()
                }
            },
            "terminal.restart" => {
                if !self.restart(ctx) {
                    return Task::none();
                }
                ctx.show_panel(PANEL);
                self.focus_current()
            }
            _ => Task::none(),
        }
    }

    fn update_inner(&mut self, message: Message, ctx: &mut Context) -> Task<Message> {
        match message {
            #[cfg(any(target_os = "linux", target_os = "macos"))]
            Message::Runs(m) => return self.runs_update(m, ctx),
            Message::Start => {
                if self.start(ctx) {
                    return self.focus_current();
                }
            }
            Message::ShowShell(i) => {
                if let Some(id) = self.shells.get(i).map(|s| s.term.id) {
                    if self.split.is_some_and(|sp| sp.other == id) {
                        self.focus_side(id);
                    } else {
                        self.shown = Shown::Shell(i);
                    }
                }
                return self.focus_current();
            }
            Message::ShowTask => {
                if let Some(id) = self.task.as_ref().map(|t| t.term.id) {
                    if self.split.is_some_and(|sp| sp.other == id) {
                        self.focus_side(id);
                    } else {
                        self.shown = Shown::Task;
                    }
                }
                return self.focus_current();
            }
            Message::CloseTask => {
                // Soltar o terminal encerra a tarefa, se ainda rodava.
                forget_host(self.task.take().and_then(|t| t.host));
                return self.after_removal(ctx);
            }
            Message::CloseCurrent => return self.close_asking(ctx),
            Message::FindToggle => return self.find_toggle(),
            Message::SplitToggle => return self.split_toggle(ctx),
            Message::ToEditor => {
                if let Some(id) = self.current().map(|t| t.id) {
                    self.dock(id, true, ctx);
                }
            }
            Message::ResumeAll => {
                let tabs = std::mem::take(&mut self.to_resume);
                let tasks: Vec<_> = tabs.into_iter().map(|t| self.resume(t, ctx)).collect();
                // Depois da retomada, os órfãos (um diálogo por vez).
                self.ask_orphans(ctx);
                return Task::batch(tasks);
            }
            Message::ResumeNone => {
                self.to_resume.clear();
                self.ask_orphans(ctx);
            }
            Message::ResumePick => self.pick_resume(ctx),
            Message::ResumeOne(i) => {
                if i < self.to_resume.len() {
                    let tab = self.to_resume.remove(i);
                    self.ask_orphans(ctx);
                    return self.resume(tab, ctx);
                }
            }
            Message::OrphansAttach(ids) => return self.attach_orphans(&ids, ctx),
            Message::OrphansKill(ids) => {
                for id in &ids {
                    forget_host(Some(*id));
                }
                self.orphans.retain(|(o, ..)| !ids.contains(o));
            }
            Message::FindText(text) => {
                // Do começo de novo: tira a seleção da busca anterior e acha a ocorrência mais nova.
                if let Some(term) = self.current_mut() {
                    term.handle(iced_term::Command::ProxyToBackend(iced_term::BackendCommand::ClearSelection));
                }
                self.find = Some(text);
                self.find_in_current(true);
            }
            Message::FindNext(older) => self.find_in_current(older),
            Message::ShowId(id) => return self.show_id(id, ctx),
            Message::AskRename(id) => self.ask_rename(id, ctx),
            Message::Rename(id, name) => {
                let name: String = name.chars().filter(|c| !c.is_control()).collect();
                let name = name.trim();
                if name.is_empty() {
                    self.names.remove(&id);
                } else {
                    self.names.insert(id, name.chars().take(40).collect());
                }
            }
            Message::CloseId(id) => return self.close_id(id, ctx),
            Message::Requests(found) => return self.requests(found, ctx),
            Message::ShowAgent(i) => {
                if let Some(id) = self.agents.get(i).map(|a| a.term.id) {
                    if self.split.is_some_and(|sp| sp.other == id) {
                        self.focus_side(id);
                    } else {
                        self.shown = Shown::Agent(i);
                    }
                    self.clock += 1;
                    self.agents[i].used = self.clock;
                }
                return self.focus_current();
            }
            Message::PasteTick => {
                let now = Instant::now();
                for agent in &mut self.agents {
                    if agent.paste_due(now)
                        && let Some((text, _)) = agent.paste.take()
                    {
                        agent.paste_now(&text);
                    }
                }
                if self.agents.iter().any(|a| a.paste.is_some()) {
                    return later(Duration::from_millis(250), Message::PasteTick);
                }
            }
            Message::TaskPoll => return self.poll_task(ctx),
            // O `after_update` decide se precisa de outro.
            Message::ActivityTick => self.ticking = false,
            Message::ExitPoll => return self.poll_exits(ctx),
            Message::Signals(signals) => {
                let ours = std::process::id();
                for (owner, id, signal) in signals {
                    // Um terminal religado do host: os hooks dele falam com o valor da IDE que o abriu.
                    let id = if owner == ours {
                        id
                    } else {
                        let value = tab_hooks::env_value(owner, id);
                        let Some((&here, _)) = self.hooks.iter().find(|(_, v)| **v == value) else { continue };
                        here
                    };
                    // Só abas que existem: um sinal atrasado de uma aba fechada não cria estado.
                    if !self.all_terms().any(|t| t.id == id) {
                        continue;
                    }
                    let why = match signal {
                        tab_hooks::Signal::Asked => activity::Attention::Asked,
                        tab_hooks::Signal::TurnDone => activity::Attention::TurnDone,
                    };
                    self.activity.entry(id).or_default().attention(why);
                }
            }
            Message::ShowRequest => {
                if !self.pending.is_empty() {
                    self.shown = Shown::Request;
                }
            }
            Message::Allow(request) => return self.allow(*request, ctx),
            Message::Refuse(name) => return self.refuse(&name, ctx),
            Message::AllowAll(requests) => {
                let tasks: Vec<_> = requests.into_iter().map(|r| self.allow(r, ctx)).collect();
                return Task::batch(tasks);
            }
            Message::RefuseAll(names) => {
                for name in &names {
                    if let Some(request) = self.pending.remove(name) {
                        let _ = agents::write_status(&self.root, name, &agents::State::Refused);
                        self.handled.insert(name.clone(), Ok(request));
                    }
                }
                return self.after_removal(ctx);
            }
            Message::Term(iced_term::Event::BackendCall(id, cmd)) => {
                if let iced_term::BackendCommand::Resize(Some(size), _) = &cmd {
                    self.size = Some(*size);
                }
                if let iced_term::BackendCommand::ProcessAlacrittyEvent(event) = &cmd {
                    self.track(id, event);
                }
                // Vem do widget (não do processo): o usuário mexeu neste terminal.
                if matches!(
                    cmd,
                    iced_term::BackendCommand::Write(_)
                        | iced_term::BackendCommand::SelectStart(..)
                        | iced_term::BackendCommand::MouseReport(..)
                ) {
                    self.focus_side(id);
                }
                if let Some(task) = self.task.as_mut().filter(|t| t.term.id == id) {
                    // A tarefa terminou e o Enter fechou: volta para um shell.
                    let action = task.term.handle(iced_term::Command::ProxyToBackend(cmd));
                    if action == Action::Shutdown {
                        forget_host(self.task.take().and_then(|t| t.host));
                        if self.docked.contains_key(&id) {
                            self.left_editor(id, ctx);
                            self.reselect();
                            return Task::none();
                        }
                        return self.after_removal(ctx);
                    }
                    self.follow_link(action, ctx);
                    return Task::none();
                }
                if let Some(i) = self.agents.iter().position(|a| a.term.id == id) {
                    if matches!(cmd, iced_term::BackendCommand::ProcessAlacrittyEvent(_)) {
                        self.agents[i].last_output = Some(Instant::now());
                    }
                    // Terminou e o Enter fechou (o script já gravou o código no status).
                    let action = self.agents[i].term.handle(iced_term::Command::ProxyToBackend(cmd));
                    if action == Action::Shutdown {
                        let agent = self.agents.remove(i);
                        forget_host(agent.host);
                        self.drop_worktree(&agent, ctx);
                        if let Shown::Agent(s) = self.shown
                            && s > i
                        {
                            self.shown = Shown::Agent(s - 1);
                        }
                        if self.docked.contains_key(&id) {
                            self.left_editor(id, ctx);
                            self.reselect();
                            return Task::none();
                        }
                        return self.after_removal(ctx);
                    }
                    self.follow_link(action, ctx);
                    return Task::none();
                }
                // Evento atrasado de um shell que já saiu: nenhum com esse id.
                let Some(i) = self.shells.iter().position(|s| s.term.id == id) else { return Task::none() };
                let action = self.shells[i].term.handle(iced_term::Command::ProxyToBackend(cmd));
                if action == Action::Shutdown {
                    let number = self.shells[i].number;
                    self.shells.remove(i).forget();
                    // A aba que estava na tela à direita desta escorrega uma posição.
                    if let Shown::Shell(s) = self.shown
                        && s > i
                    {
                        self.shown = Shown::Shell(s - 1);
                    }
                    ctx.notify(fl!("terminal-ended-n", number = number));
                    if self.docked.contains_key(&id) {
                        self.left_editor(id, ctx);
                        self.reselect();
                        return Task::none();
                    }
                    return self.after_removal(ctx);
                }
                self.follow_link(action, ctx);
            }
        }
        Task::none()
    }
}

impl Extension for TerminalExtension {
    type Message = Message;

    fn id(&self) -> &'static str {
        "terminal"
    }

    fn activate(&mut self, ctx: &mut Context) -> Task<Message> {
        self.root = ctx.root().to_path_buf();
        let config = terminal_config(&self.root);
        self.scrollback = config.scrollback;
        self.keep_scrollback = config.keep_scrollback;
        self.persist = config.persist;
        self.persist_days = config.persist_days;
        self.saved_path = saved_path(&self.root);
        let mut restored = Task::none();
        if let Some(path) = self.saved_path.clone() {
            let saved = saved::Saved::load(&path, &self.root);
            // Os textos só valem uma vez (e somem mesmo com `keep_scrollback` desligado depois de gravar).
            let count = saved.as_ref().map_or(0, |s| s.tabs.len());
            let texts = saved::take_texts(&saved::Saved::text_dir(&path), count, |when| {
                fl!("terminal-previous-session", when = when)
            });
            if let Some(mut saved) = saved {
                self.last_saved = Some(saved.clone());
                if self.keep_scrollback {
                    for (tab, text) in saved.tabs.iter_mut().zip(texts) {
                        tab.text = text;
                    }
                }
                restored = self.restore(saved, ctx);
            }
        }
        if self.last_saved.is_none() {
            self.find_orphans();
            self.warn_other_hosts(ctx);
            self.ask_orphans(ctx);
        }
        ctx.register_panel_hidden(PANEL, "Terminal", Slot::Bottom);
        ctx.panel_icon(PANEL, Icon::Terminal);
        ctx.register_command("terminal.focus", fl!("cmd-terminal-focus"));
        ctx.register_command("terminal.new", fl!("cmd-terminal-new"));
        ctx.register_command("terminal.close", fl!("cmd-terminal-close"));
        ctx.register_command("terminal.restart", fl!("cmd-terminal-restart"));
        ctx.register_command("terminal.next", fl!("cmd-terminal-next"));
        ctx.register_command("terminal.prev", fl!("cmd-terminal-prev"));
        ctx.register_command("terminal.goto", fl!("cmd-terminal-goto"));
        ctx.register_command("terminal.next_attention", fl!("cmd-terminal-next-attention"));
        ctx.register_command("terminal.rename", fl!("cmd-terminal-rename"));
        ctx.register_command("terminal.find", fl!("cmd-terminal-find"));
        ctx.register_command("terminal.split", fl!("cmd-terminal-split"));
        ctx.register_command("terminal.to_editor", fl!("cmd-terminal-to-editor"));
        ctx.register_command("terminal.to_panel", fl!("cmd-terminal-to-panel"));
        ctx.register_command("terminal.resume", fl!("cmd-terminal-resume"));
        ctx.register_command("terminal.orphans", fl!("cmd-terminal-orphans"));
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        {
            ctx.register_panel_hidden(runs_panel::RUNS, fl!("runs-title"), Slot::Bottom);
            ctx.panel_icon(runs_panel::RUNS, Icon::ListTree);
            ctx.register_panel(runs_panel::RUNS_BAR, fl!("runs-title"), Slot::Status);
            ctx.register_command("terminal.runs", fl!("cmd-terminal-runs"));
        }
        restored
    }

    fn on_event(&mut self, event: &CoreEvent, ctx: &mut Context) -> Task<Message> {
        let before = self.layout();
        let task = self.on_event_inner(event, ctx);
        self.redraw_if_moved(before);
        Task::batch([task, self.after_update(ctx)])
    }

    fn on_command(&mut self, command: &str, ctx: &mut Context) -> Task<Message> {
        let before = self.layout();
        let task = self.on_command_inner(command, ctx);
        self.redraw_if_moved(before);
        Task::batch([task, self.after_update(ctx)])
    }

    fn update(&mut self, message: Message, ctx: &mut Context) -> Task<Message> {
        // O retrato das execuções chega a cada 1,5 s e não mexe em aba nenhuma.
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        if let Message::Runs(runs_panel::RunsMsg::Snapshot(_)) = &message {
            return self.update_inner(message, ctx);
        }
        let before = self.layout();
        let task = self.update_inner(message, ctx);
        self.redraw_if_moved(before);
        Task::batch([task, self.after_update(ctx)])
    }

    fn view(&self, panel: PanelId) -> Element<'_, Message> {
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        match panel {
            runs_panel::RUNS => return self.runs_view(),
            runs_panel::RUNS_BAR => return self.runs_bar_view(),
            _ => {}
        }
        let _ = panel;
        let body: Element<'_, Message> = match self.current() {
            None if self.showing() => self.request_view(),
            // Com chave: cada terminal tem o próprio estado no widget (o tamanho que já avisou ao shell). Sem ela,
            // o terminal que entra herdava o tamanho do anterior e nunca recebia o seu.
            Some(term) => {
                let here = keyed_column([(term.id, TerminalView::show(term).map(Message::Term))]).height(Fill).width(Fill);
                match self.split.and_then(|sp| self.all_terms().find(|t| t.id == sp.other).map(|t| (sp, t))) {
                    None => here.into(),
                    Some((sp, other)) => {
                        let there = keyed_column([(other.id, TerminalView::show(other).map(Message::Term))]).height(Fill).width(Fill);
                        let line = container(space::vertical()).width(1).height(Fill).style(|t: &Theme| {
                            container::Style::default().background(t.extended_palette().background.strong.color)
                        });
                        if sp.right { row![here, line, there].into() } else { row![there, line, here].into() }
                    }
                }
            }
            None => container(
                column![
                    text(fl!("terminal-not-running")).size(13).style(text::secondary),
                    button(text(fl!("terminal-start")).size(13)).on_press(Message::Start).padding([3, 10]),
                ]
                .spacing(8)
                .align_x(iced::Center),
            )
            .center(Fill)
            .into(),
        };
        // Sem terminal: só o botão de iniciar. Com um ou mais, a barra (o `+` fica sempre à mão).
        if !self.showing() {
            return body;
        }
        let now = Instant::now();
        // Cada aba: o ponto do estado (RFC 0024, M1.1), o nome e, parando o mouse, o que o ponto quer dizer e o
        // título que o programa mandou. Na aba da tela, só o fim aparece: o resto ela já mostra. Duplo clique
        // renomeia.
        // As abas rolam de lado quando não cabem; os botões ficam sempre à vista, à direita (como no editor).
        let mut tabs = row![].spacing(4).align_y(iced::Center);
        for (shown, id) in self.tabs() {
            let other = self.split.is_some_and(|sp| sp.other == id);
            let on = self.shown == shown || other;
            let kind = match (self.shown == shown, other) {
                (true, _) if self.split.is_some() => tea_core::style::Tab::Active,
                (true, _) | (_, true) => tea_core::style::Tab::Shown,
                _ => tea_core::style::Tab::Idle,
            };
            let state = match self.state_of(id, now) {
                activity::State::Running | activity::State::Unseen if on => activity::State::Idle,
                s => s,
            };
            let mut content = row![].spacing(5).align_y(iced::Center);
            if state != activity::State::Idle {
                content = content.push(text("●").size(9).style(move |t: &Theme| text::Style { color: Some(state_color(t, state)) }));
            }
            content = content.push(text(self.tab_label(shown, id)).size(12));
            let msg = match shown {
                Shown::Shell(i) => Message::ShowShell(i),
                Shown::Task => Message::ShowTask,
                Shown::Agent(i) => Message::ShowAgent(i),
                Shown::Request => Message::ShowRequest,
            };
            // O `mouse_area` fica dentro do botão: por fora, o botão capturaria o clique e o duplo clique nunca
            // chegaria. Ele seleciona ao soltar e renomeia no duplo clique; o botão só dá a aparência (passar o mouse).
            let inner = mouse_area(container(content).padding([2, 10])).on_release(msg.clone()).on_double_click(Message::AskRename(id));
            let b = button(inner).on_press(msg).padding(0).style(move |t: &iced::Theme, st| tea_core::style::tab(t, st, kind));
            let mut tip: Vec<String> = Vec::new();
            let what = Self::state_text(state);
            if !what.is_empty() {
                tip.push(what);
            }
            if let Some(title) = self.activity.get(&id).and_then(activity::Activity::title) {
                tip.push(title.to_string());
            }
            tabs = tabs.push(if tip.is_empty() { b.into() } else { icons::with_tip(b, tip.join(" · ")) });
        }
        if !self.pending.is_empty() {
            let on = self.shown == Shown::Request;
            tabs = tabs.push(
                button(text(fl!("terminal-tab-request", count = self.pending.len())).size(12))
                    .on_press(Message::ShowRequest)
                    .padding([2, 10])
                    .style(if on { button::primary } else { button::secondary }),
            );
        }
        let tabs = tea_core::style::scrollable(tabs)
            .direction(scrollable::Direction::Horizontal(scrollable::Scrollbar::new().width(2).scroller_width(2)))
            .width(Fill);
        let mut bar = row![tabs].spacing(4).align_y(iced::Center);
        if self.current().is_some() {
            bar = bar.push(icons::toggle_button(Icon::Search, fl!("cmd-terminal-find"), self.find.is_some(), Message::FindToggle));
        }
        bar = bar.push(icons::toggle_button(Icon::SplitHorizontal, fl!("cmd-terminal-split"), self.split.is_some(), Message::SplitToggle));
        if self.current().is_some() {
            bar = bar.push(icons::icon_button(Icon::LinkExternal, fl!("terminal-to-editor-tip"), Some(Message::ToEditor)));
        }
        bar = bar.push(icons::icon_button(Icon::Add, fl!("cmd-terminal-new"), Some(Message::Start)));
        // O pedido se recusa pelo botão dele, não pelo ×.
        if self.shown != Shown::Request {
            let close = if self.shown == Shown::Task { fl!("terminal-close-task") } else { fl!("terminal-close") };
            bar = bar.push(icons::icon_button(Icon::Close, close, Some(Message::CloseCurrent)));
        }
        let find: Option<Element<'_, Message>> = match (&self.find, self.current()) {
            (Some(query), Some(_)) => {
                let input = text_input(&fl!("terminal-find-placeholder"), query)
                    .id(find_input_id())
                    .on_input(Message::FindText)
                    .on_submit(Message::FindNext(true))
                    .size(12)
                    .padding(3)
                    .width(260);
                let mut line = row![
                    input,
                    icons::icon_button(Icon::ArrowUp, fl!("terminal-find-older"), Some(Message::FindNext(true))),
                    icons::icon_button(Icon::ArrowDown, fl!("terminal-find-newer"), Some(Message::FindNext(false))),
                ]
                .spacing(4)
                .align_y(iced::Center);
                if self.find_missing {
                    line = line.push(text(fl!("terminal-find-none")).size(12).style(text::danger));
                }
                line = line.push(space::horizontal());
                line = line.push(icons::icon_button(Icon::Close, fl!("terminal-find-close"), Some(Message::FindToggle)));
                Some(line.into())
            }
            _ => None,
        };
        match find {
            Some(find) => column![bar, find, body].spacing(2).into(),
            None => column![bar, body].spacing(2).into(),
        }
    }

    fn tab_view(&self, key: u64) -> Option<Element<'_, Message>> {
        if !self.docked.contains_key(&key) {
            return None;
        }
        let term = self.all_terms().find(|t| t.id == key)?;
        Some(keyed_column([(term.id, TerminalView::show(term).map(Message::Term))]).height(Fill).width(Fill).into())
    }

    fn subscription(&self) -> Subscription<Message> {
        let terms = self.shells.iter().map(|s| &s.term).chain(self.task.iter().map(|t| &t.term)).chain(self.agents.iter().map(|a| &a.term));
        let mut subs: Vec<Subscription<Message>> = terms.map(|t| t.subscription().map(Message::Term)).collect();
        if !self.root.as_os_str().is_empty() {
            subs.push(Subscription::run_with(self.root.clone(), watch_requests));
        }
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        subs.push(self.runs_subscription());
        Subscription::batch(subs)
    }
}

/// Olha a pasta dos pedidos (só `stat`); quando algo muda, lê tudo e manda. Termina quando a subscription some.
#[allow(clippy::ptr_arg)] // `Subscription::run_with` exige `fn(&D)` com o mesmo tipo dos dados.
fn watch_requests(root: &PathBuf) -> mpsc::UnboundedReceiver<Message> {
    let (tx, rx) = mpsc::unbounded();
    let root = root.clone();
    std::thread::spawn(move || {
        let mut last = None;
        loop {
            if tx.is_closed() {
                return;
            }
            let now = agents::signature(&root);
            if last.as_ref() != Some(&now) {
                last = Some(now);
                if tx.unbounded_send(Message::Requests(agents::scan(&root))).is_err() {
                    return;
                }
            }
            let signals = tab_hooks::take(&root, std::process::id());
            if !signals.is_empty() && tx.unbounded_send(Message::Signals(signals)).is_err() {
                return;
            }
            std::thread::sleep(AGENTS_POLL);
        }
    });
    rx
}

fn find_input_id() -> Id {
    Id::new("terminal-find")
}

/// A cor do ponto de cada estado, tirada do tema.
fn state_color(theme: &Theme, state: activity::State) -> Color {
    let p = theme.extended_palette();
    match state {
        activity::State::Idle | activity::State::Unseen => p.background.base.text.scale_alpha(0.55),
        activity::State::Running => p.primary.base.color,
        activity::State::Attention(_) => p.warning.base.color,
        activity::State::Exited(0) => p.success.base.color,
        activity::State::Exited(_) => p.danger.base.color,
    }
}

fn hex(c: Color) -> String {
    let [r, g, b, _] = c.into_rgba8();
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// Cores do terminal a partir do tema da IDE: fundo, texto e as cores de destaque.
fn palette_for(theme: &Theme) -> ColorPalette {
    let p = theme.extended_palette();
    let base = ColorPalette::default();
    let mut out = ColorPalette {
        foreground: hex(p.background.base.text),
        background: hex(p.background.base.color),
        red: hex(p.danger.base.color),
        green: hex(p.success.base.color),
        yellow: hex(p.warning.base.color),
        blue: hex(p.primary.base.color),
        ..base
    };
    if !p.is_dark {
        // As cores padrão são pensadas para fundo escuro: "preto" e "branco" invertem.
        out.black = "#3b3b3b".into();
        out.white = "#7a7a7a".into();
        out.bright_black = "#6b6b6b".into();
        out.bright_white = "#2b2b2b".into();
        out.yellow = "#a06d00".into();
        out.bright_yellow = "#8a5d00".into();
        out.cyan = "#1f7f86".into();
        out.bright_cyan = "#176a70".into();
        out.dim_foreground = "#6b6b6b".into();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_follows_theme_background() {
        let dark = palette_for(&Theme::TokyoNight);
        let light = palette_for(&Theme::Light);
        assert_eq!(dark.background, hex(Theme::TokyoNight.extended_palette().background.base.color));
        assert_eq!(light.background, hex(Theme::Light.extended_palette().background.base.color));
        assert_ne!(dark.foreground, light.foreground);
        assert!(dark.background.starts_with('#') && dark.background.len() == 7);
    }

    /// O script da tarefa: o comando roda com `&&` e variáveis, e o fim mostra o código de saída.
    #[cfg(unix)]
    #[test]
    fn task_script_reports_exit_code() {
        let out = std::process::Command::new("/bin/sh")
            .args(["-c", TASK_SCRIPT, "sh", "X=oi; echo $X && exit 3", "[fim: ", "]"])
            .stdin(std::process::Stdio::null())
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(text.contains("$ X=oi; echo $X && exit 3"), "{text}");
        assert!(text.contains("oi\n"), "{text}");
        assert!(text.contains("[fim: 3]"), "{text}");
    }

    /// O script grava o código num arquivo antes de esperar o Enter, para a IDE saber que a tarefa acabou.
    #[cfg(unix)]
    #[test]
    fn task_script_writes_the_exit_code_before_waiting() {
        let dir = std::env::temp_dir().join(format!("idetea-task-status-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let status = dir.join("task.json");
        let mut child = std::process::Command::new("/bin/sh")
            .args(["-c", TASK_SCRIPT, "sh", "echo oi; exit 3", "[fim: ", "]", status.to_str().unwrap()])
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let _stdin = child.stdin.take();
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while !status.exists() && std::time::Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(30));
        }
        let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&status).unwrap()).unwrap();
        assert_eq!(v["code"], 3);
        assert_eq!(v["state"], "exited");
        assert!(!dir.join("task.json.tmp").exists());
        // Ainda espera o Enter: o processo não saiu.
        assert!(child.try_wait().unwrap().is_none(), "o script continua no read");
        let _ = child.kill();
        let _ = child.wait();
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn status(root: &Path, name: &str) -> String {
        agents::read_status(root, name).map(|d| d.state).unwrap_or_default()
    }

    /// RFC 0024, 2b: o pedido com `"ide"` de outra IDE aberta fica para ela (nem `pending` grava); de uma IDE que já
    /// fechou, esta atende.
    #[cfg(unix)]
    #[test]
    fn a_request_from_another_open_ide_is_left_to_it() {
        let root = std::env::temp_dir().join(format!("idetea-agent-origin-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join(agents::DIR)).unwrap();
        let put = |ide: u32| {
            let doc = serde_json::json!({"format": agents::FORMAT, "version": 1, "command": "echo oi", "ide": ide});
            std::fs::write(root.join(agents::DIR).join("pedido.json"), doc.to_string()).unwrap();
        };
        let mut ext = TerminalExtension::new();
        let _ = ext.activate(&mut Context::new(&root, None));
        // O processo que roda os testes: aberto e não é "esta IDE".
        put(std::os::unix::process::parent_id());
        let _ = ext.update(Message::Requests(agents::scan(&root)), &mut Context::new(&root, None));
        assert!(ext.pending.is_empty());
        assert_eq!(status(&root, "pedido"), "", "nem marca pending: a outra IDE é que responde");
        // A IDE de origem fechou (pid que não existe): esta pergunta.
        put(u32::MAX - 1);
        let _ = ext.update(Message::Requests(agents::scan(&root)), &mut Context::new(&root, None));
        assert_eq!(ext.pending.len(), 1);
        assert_eq!(status(&root, "pedido"), "pending");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Pedido chega, espera o usuário (status `pending`), é recusado ou permitido; apagar o pedido encerra o terminal;
    /// um pedido regravado enquanto espera troca o que aparece, e a cópia velha na tela não roda mais.
    #[test]
    fn agent_requests_wait_for_the_user() {
        let root = std::env::temp_dir().join(format!("idetea-agent-flow-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join(agents::DIR)).unwrap();
        let put = |name: &str, command: &str| {
            let doc = serde_json::json!({"format": agents::FORMAT, "version": 1, "title": name, "command": command});
            std::fs::write(root.join(agents::DIR).join(format!("{name}.json")), doc.to_string()).unwrap();
        };
        let mut ext = TerminalExtension::new();
        let _ = ext.activate(&mut Context::new(&root, None));

        put("um", "echo um");
        put("dois", "echo dois");
        let _ = ext.update(Message::Requests(agents::scan(&root)), &mut Context::new(&root, None));
        assert_eq!(ext.shown, Shown::Request);
        assert_eq!(ext.pending.len(), 2);
        assert_eq!((status(&root, "um"), status(&root, "dois")), ("pending".into(), "pending".into()));
        assert!(root.join(agents::DIR).join(".gitignore").exists());

        // Recusado: não volta a perguntar enquanto o arquivo existir.
        let _ = ext.update(Message::Refuse("dois".into()), &mut Context::new(&root, None));
        assert_eq!(status(&root, "dois"), "refused");
        let _ = ext.update(Message::Requests(agents::scan(&root)), &mut Context::new(&root, None));
        assert_eq!(ext.pending.keys().collect::<Vec<_>>(), ["um"]);

        // Regravado enquanto espera: a cópia antiga (a que estava na tela) não roda.
        let old = ext.pending["um"].clone();
        put("um", "sleep 30");
        let _ = ext.update(Message::Requests(agents::scan(&root)), &mut Context::new(&root, None));
        assert_eq!(ext.pending["um"].command, "sleep 30");
        let _ = ext.update(Message::Allow(Box::new(old)), &mut Context::new(&root, None));
        assert!(ext.agents.is_empty());
        assert_eq!(status(&root, "um"), "pending");

        let new = ext.pending["um"].clone();
        let _ = ext.update(Message::Allow(Box::new(new)), &mut Context::new(&root, None));
        assert_eq!(ext.agents.len(), 1);
        assert_eq!(ext.shown, Shown::Agent(0));
        assert!(ext.pending.is_empty());

        // Na lista do usuário: roda sem perguntar. Fora dela (mesmo começando igual), pergunta.
        ext.allow_list = || vec!["echo *".into()];
        put("livre", "echo livre");
        put("preso", "echo x; touch nao");
        let _ = ext.update(Message::Requests(agents::scan(&root)), &mut Context::new(&root, None));
        assert!(ext.agents.iter().any(|a| a.name == "livre"), "permitido pela lista");
        assert_ne!(status(&root, "livre"), "pending");
        assert_eq!(ext.pending.keys().collect::<Vec<_>>(), ["preso"]);
        assert_eq!(ext.shown, Shown::Request);
        let _ = ext.update(Message::Refuse("preso".into()), &mut Context::new(&root, None));
        for name in ["livre", "preso"] {
            let _ = std::fs::remove_file(root.join(agents::DIR).join(format!("{name}.json")));
        }
        let _ = ext.update(Message::Requests(agents::scan(&root)), &mut Context::new(&root, None));
        ext.allow_list = user_allow_list;
        // `echo livre` pode ter terminado antes: aí a aba ficou e quem fecha é o usuário.
        while let Some(i) = ext.agents.iter().position(|a| a.name == "livre") {
            ext.shown = Shown::Agent(i);
            let _ = ext.close_current(&mut Context::new(&root, None));
        }

        // O agente apaga o pedido: o terminal fecha.
        std::fs::remove_file(root.join(agents::DIR).join("um.json")).unwrap();
        let _ = ext.update(Message::Requests(agents::scan(&root)), &mut Context::new(&root, None));
        assert!(ext.agents.is_empty());

        // Já terminou quando o pedido some (o `idetea run` limpa logo): a aba fica até o usuário fechar.
        put("cinco", "sleep 30");
        let _ = ext.update(Message::Requests(agents::scan(&root)), &mut Context::new(&root, None));
        let req = ext.pending["cinco"].clone();
        let _ = ext.update(Message::Allow(Box::new(req)), &mut Context::new(&root, None));
        let doc = agents::status_json(&agents::State::Exited(0), std::process::id(), &serde_json::Map::new());
        std::fs::write(agents::status_path(&root, "cinco"), doc).unwrap();
        let _ = ext.update(Message::Requests(agents::scan(&root)), &mut Context::new(&root, None));
        std::fs::remove_file(root.join(agents::DIR).join("cinco.json")).unwrap();
        std::fs::remove_file(agents::status_path(&root, "cinco")).unwrap();
        let _ = ext.update(Message::Requests(agents::scan(&root)), &mut Context::new(&root, None));
        assert_eq!(ext.agents.len(), 1, "a aba fica");
        assert!(ext.agents[0].detached);
        // O mesmo nome pedido de novo é outro pedido (a aba velha não o segura).
        put("cinco", "sleep 30");
        let _ = ext.update(Message::Requests(agents::scan(&root)), &mut Context::new(&root, None));
        assert!(ext.pending.contains_key("cinco"));
        let _ = ext.update(Message::Refuse("cinco".into()), &mut Context::new(&root, None));
        ext.shown = Shown::Agent(0);
        let _ = ext.close_current(&mut Context::new(&root, None));
        assert!(ext.agents.is_empty());
        assert_eq!(status(&root, "cinco"), "refused", "fechar a aba velha não mexe no pedido novo");
        std::fs::remove_file(root.join(agents::DIR).join("cinco.json")).unwrap();
        let _ = ext.update(Message::Requests(agents::scan(&root)), &mut Context::new(&root, None));

        // Pedido recusado e regravado igual, sem a IDE ver o arquivo sumir: apagar o status basta para perguntar de novo.
        assert_eq!(status(&root, "dois"), "refused");
        std::fs::remove_file(agents::status_path(&root, "dois")).unwrap();
        let _ = ext.update(Message::Requests(agents::scan(&root)), &mut Context::new(&root, None));
        assert!(ext.pending.contains_key("dois"));
        assert_eq!(status(&root, "dois"), "pending");
        let _ = ext.update(Message::Refuse("dois".into()), &mut Context::new(&root, None));

        // Um `invalid` corrigido (regravado, sem apagar o status) é perguntado.
        put("quatro", "");
        let _ = ext.update(Message::Requests(agents::scan(&root)), &mut Context::new(&root, None));
        assert_eq!(status(&root, "quatro"), "invalid");
        put("quatro", "echo quatro");
        let _ = ext.update(Message::Requests(agents::scan(&root)), &mut Context::new(&root, None));
        assert_eq!(status(&root, "quatro"), "pending");
        let _ = ext.update(Message::Refuse("quatro".into()), &mut Context::new(&root, None));

        // Outra IDE (esta, reaberta) vê um `running` de quem fechou: vira `lost`, sem perguntar.
        put("tres", "echo tres");
        let doc = agents::status_json(&agents::State::Running, 4_194_400, &serde_json::Map::new());
        std::fs::write(agents::status_path(&root, "tres"), doc).unwrap();
        let _ = ext.update(Message::Requests(agents::scan(&root)), &mut Context::new(&root, None));
        assert_eq!(status(&root, "tres"), "lost");
        assert!(ext.pending.is_empty());
        // Sem mudança, uma nova olhada não pergunta nada de novo.
        let _ = ext.update(Message::Requests(agents::scan(&root)), &mut Context::new(&root, None));
        assert!(ext.pending.is_empty());
    }

    /// Clicar na tela do pedido: "Permitir" roda o pedido que está na tela, "Recusar" recusa esse mesmo.
    #[test]
    fn the_buttons_act_on_the_request_on_screen() {
        let root = std::env::temp_dir().join(format!("idetea-agent-click-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join(agents::DIR)).unwrap();
        let put = |name: &str| {
            let doc = serde_json::json!({"format": agents::FORMAT, "version": 1, "title": name, "command": "true"});
            std::fs::write(root.join(agents::DIR).join(format!("{name}.json")), doc.to_string()).unwrap();
        };
        put("ola");
        let mut ext = TerminalExtension::new();
        let _ = ext.activate(&mut Context::new(&root, None));
        let _ = ext.update(Message::Requests(agents::scan(&root)), &mut Context::new(&root, None));

        let click = |ext: &TerminalExtension, label: String| -> Vec<Message> {
            let mut ui = iced_test::simulator(ext.view(PANEL));
            ui.click(label.as_str()).unwrap();
            ui.into_messages().collect()
        };
        let msgs = click(&ext, fl!("agent-request-allow"));
        assert!(matches!(msgs.as_slice(), [Message::Allow(r)] if r.name == "ola"), "{msgs:?}");
        for m in msgs {
            let _ = ext.update(m, &mut Context::new(&root, None));
        }
        // `true` termina logo: o script pode já ter gravado `exited`.
        assert!(["running", "exited"].contains(&status(&root, "ola").as_str()));

        put("recusar");
        let _ = ext.update(Message::Requests(agents::scan(&root)), &mut Context::new(&root, None));
        let _ = ext.update(Message::ShowRequest, &mut Context::new(&root, None));
        let msgs = click(&ext, fl!("agent-request-refuse"));
        assert!(matches!(msgs.as_slice(), [Message::Refuse(n)] if n == "recusar"), "{msgs:?}");
    }

    /// RFC 0030: a mensagem inicial vai no comando que roda, nunca no guardado na aba (a retomada não a manda de
    /// novo); um agente que não a aceita por argumento a recebe colada, sem Enter.
    #[cfg(unix)]
    #[test]
    fn the_first_message_runs_with_the_agent_but_is_not_kept() {
        let root = std::env::temp_dir().join(format!("idetea-agent-intro-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let mut ext = TerminalExtension::new();
        let _ = ext.activate(&mut Context::new(&root, None));
        let intro = Some(tea_core::Intro { text: "Use o painel".into(), prompt: None });
        // Caminhos que não existem: nenhum agente de verdade sobe no teste.
        for command in ["/nao/existe/claude", "/nao/existe/aider"] {
            let event = CoreEvent::LaunchAgent { title: command.into(), command: command.into(), worktree: None, intro: intro.clone(), in_editor: false };
            let _ = ext.on_event(&event, &mut Context::new(&root, None));
        }
        let claude = &ext.agents[0];
        assert!(claude.command.starts_with("/nao/existe/claude --session-id "), "{}", claude.command);
        assert!(!claude.command.contains("painel"), "a retomada usa este comando: {}", claude.command);
        assert!(claude.paste.is_none(), "foi por argumento");
        let aider = &ext.agents[1];
        assert_eq!(aider.command, "/nao/existe/aider");
        assert_eq!(aider.paste.as_ref().map(|(t, _)| t.as_str()), Some("Use o painel"));
        assert!(ext.next_preamble.is_empty(), "a nota da primeira linha foi para a aba");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// RFC 0029: com vários pedidos esperando, a tela lista todos; "Permitir todos" roda só as cópias que estavam na
    /// tela (um pedido regravado depois fica esperando), e "Recusar todos" recusa os que sobraram.
    #[cfg(unix)]
    #[test]
    fn allow_all_runs_the_copies_on_screen() {
        let root = std::env::temp_dir().join(format!("idetea-agent-batch-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join(agents::DIR)).unwrap();
        let put = |name: &str, command: &str| {
            let doc = serde_json::json!({"format": agents::FORMAT, "version": 1, "title": name, "command": command});
            std::fs::write(root.join(agents::DIR).join(format!("{name}.json")), doc.to_string()).unwrap();
        };
        for name in ["a", "b", "c"] {
            put(name, "true");
        }
        let mut ext = TerminalExtension::new();
        let _ = ext.activate(&mut Context::new(&root, None));
        let _ = ext.update(Message::Requests(agents::scan(&root)), &mut Context::new(&root, None));
        assert_eq!(ext.pending.len(), 3);

        let click = |ext: &TerminalExtension, label: String| -> Vec<Message> {
            let mut ui = iced_test::simulator(ext.view(PANEL));
            ui.click(label.as_str()).unwrap();
            ui.into_messages().collect()
        };
        let msgs = click(&ext, fl!("agent-request-allow-all", count = 3));
        assert!(matches!(msgs.as_slice(), [Message::AllowAll(r)] if r.len() == 3), "{msgs:?}");
        // "c" muda depois do clique e chega "d": nenhum dos dois roda.
        put("c", "sleep 30");
        put("d", "true");
        let _ = ext.update(Message::Requests(agents::scan(&root)), &mut Context::new(&root, None));
        for m in msgs {
            let _ = ext.update(m, &mut Context::new(&root, None));
        }
        for name in ["a", "b"] {
            assert!(["running", "exited"].contains(&status(&root, name).as_str()), "{name}");
        }
        assert_eq!(ext.pending.keys().collect::<Vec<_>>(), ["c", "d"]);
        assert_eq!(ext.pending["c"].command, "sleep 30");
        assert_eq!(ext.agents.len(), 2);

        let _ = ext.update(Message::ShowRequest, &mut Context::new(&root, None));
        let msgs = click(&ext, fl!("agent-request-refuse-all"));
        assert!(matches!(msgs.as_slice(), [Message::RefuseAll(n)] if n == &["c", "d"]), "{msgs:?}");
        for m in msgs {
            let _ = ext.update(m, &mut Context::new(&root, None));
        }
        assert!(ext.pending.is_empty());
        assert_eq!((status(&root, "c"), status(&root, "d")), ("refused".into(), "refused".into()));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// O script do agente grava o status `exited` com o código, num JSON que a IDE lê.
    #[cfg(unix)]
    #[test]
    fn a_helper_runs_in_its_worktree_and_answers_in_a_file() {
        let root = std::env::temp_dir().join(format!("idetea-agent-worktree-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join(agents::DIR)).unwrap();
        let git = |args: &[&str]| {
            assert!(std::process::Command::new("git").args(args).current_dir(&root).output().unwrap().status.success(), "{args:?}");
        };
        git(&["init", "-q"]);
        git(&["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-q", "--allow-empty", "-m", "início"]);
        let doc = serde_json::json!({"format": agents::FORMAT, "version": 1, "title": "Ajudante", "worktree": "agente/ajudante",
                                     "command": "pwd > \"$IDETEA_ANSWER\""});
        std::fs::write(root.join(agents::DIR).join("ajudante.json"), doc.to_string()).unwrap();
        let mut ext = TerminalExtension::new();
        let _ = ext.activate(&mut Context::new(&root, None));
        let _ = ext.update(Message::Requests(agents::scan(&root)), &mut Context::new(&root, None));
        let request = ext.pending["ajudante"].clone();
        assert_eq!(request.worktree.as_deref(), Some("agente/ajudante"));
        let _ = ext.update(Message::Allow(Box::new(request)), &mut Context::new(&root, None));
        let dir = worktree::path(&root, "ajudante");
        assert!(dir.join(".git").exists(), "a IDE criou o worktree");
        let on_disk: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(agents::status_path(&root, "ajudante")).unwrap()).unwrap();
        assert_eq!(on_disk["branch"], "agente/ajudante");
        assert_eq!(on_disk["worktree"], ".idetea/worktrees/ajudante");
        assert_eq!(on_disk["answer"], ".idetea/agents/ajudante.answer.md");
        // O comando roda no worktree e escreve a resposta na raiz do projeto.
        let answer = agents::answer_path(&root, "ajudante");
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        while !answer.exists() && std::time::Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(50));
        }
        let pwd = std::fs::read_to_string(&answer).unwrap();
        assert_eq!(Path::new(pwd.trim()).canonicalize().unwrap(), dir.canonicalize().unwrap());
        // O agente apaga o pedido depois do fim: a aba fica para o usuário ver; ao fechá-la, o worktree (limpo) sai e
        // o branch fica.
        while status(&root, "ajudante") != "exited" && std::time::Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(50));
        }
        let _ = ext.update(Message::Requests(agents::scan(&root)), &mut Context::new(&root, None));
        std::fs::remove_file(root.join(agents::DIR).join("ajudante.json")).unwrap();
        let _ = ext.update(Message::Requests(agents::scan(&root)), &mut Context::new(&root, None));
        assert_eq!(ext.agents.len(), 1);
        assert!(dir.exists(), "o worktree espera a aba fechar");
        ext.shown = Shown::Agent(0);
        let _ = ext.close_current(&mut Context::new(&root, None));
        assert!(ext.agents.is_empty());
        assert!(!dir.exists());
        let branches = std::process::Command::new("git").args(["branch", "--list"]).current_dir(&root).output().unwrap();
        assert!(String::from_utf8_lossy(&branches.stdout).contains("agente/ajudante"));
        // Um branch que não vale é recusado ao ler.
        let bad = serde_json::json!({"format": agents::FORMAT, "version": 1, "worktree": "a;b", "command": "true"});
        std::fs::write(root.join(agents::DIR).join("ruim.json"), bad.to_string()).unwrap();
        let _ = ext.update(Message::Requests(agents::scan(&root)), &mut Context::new(&root, None));
        assert_eq!(status(&root, "ruim"), "invalid");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// RFC 0024, M1.3: dividir abre um shell ao lado com o foco; mexer no outro lado traz o foco; fechar um lado junta.
    #[cfg(unix)]
    #[test]
    fn split_keeps_two_terminals_on_screen() {
        let root = std::env::temp_dir().join(format!("idetea-split-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let mut ext = TerminalExtension::new();
        let _ = ext.activate(&mut Context::new(&root, None));
        assert!(ext.start(&mut Context::new(&root, None)));
        let first = ext.shells[0].term.id;
        let _ = ext.on_command("terminal.split", &mut Context::new(&root, None));
        let second = ext.shells[1].term.id;
        assert_eq!(ext.current().map(|t| t.id), Some(second), "o novo fica com o foco");
        assert_eq!(ext.split, Some(Split { other: first, right: false }), "o antigo à esquerda");
        // Clicar na aba do outro lado troca o foco de lado, sem mudar o que cada lado mostra.
        let _ = ext.update(Message::ShowShell(0), &mut Context::new(&root, None));
        assert_eq!(ext.current().map(|t| t.id), Some(first));
        assert_eq!(ext.split, Some(Split { other: second, right: true }));
        // Uma terceira aba vai para o lado com o foco; o outro continua.
        assert!(ext.start(&mut Context::new(&root, None)));
        let _ = ext.update(Message::ActivityTick, &mut Context::new(&root, None));
        assert_eq!(ext.split.map(|s| s.other), Some(second));
        // Fechar o terminal do outro lado: um lado só.
        let _ = ext.update(Message::CloseId(second), &mut Context::new(&root, None));
        assert_eq!(ext.split, None);
        // E o comando de novo junta.
        let _ = ext.on_command("terminal.split", &mut Context::new(&root, None));
        assert!(ext.split.is_some());
        let _ = ext.on_command("terminal.split", &mut Context::new(&root, None));
        assert_eq!(ext.split, None);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// RFC 0024: o terminal vai para uma aba do editor (sai do painel, o painel mostra outro), o nome e o fim dele
    /// chegam à aba, e ele volta ao painel pelo comando. Reabrindo, volta ao editor.
    #[cfg(unix)]
    #[cfg(target_os = "linux")]
    #[test]
    fn the_runs_panel_sees_what_a_shell_runs_and_stops_it() {
        use runs_panel::{RUNS, RunsMsg};
        let root = std::env::temp_dir().join(format!("idetea-runs-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let mut ext = TerminalExtension::new();
        let _ = ext.activate(&mut Context::new(&root, None));
        // Abrir o painel de execuções não sobe um shell (só o do terminal sobe).
        let _ = ext.on_event(&CoreEvent::PanelShown(RUNS), &mut Context::new(&root, None));
        assert!(ext.shells.is_empty());
        let _ = ext.on_event(&CoreEvent::PanelsVisible(vec![RUNS]), &mut Context::new(&root, None));
        assert!(ext.runs.visible);

        assert!(ext.start(&mut Context::new(&root, None)));
        ext.shells[0].term.handle(iced_term::Command::ProxyToBackend(iced_term::BackendCommand::Write(b"sleep 37\n".to_vec())));
        let roots = ext.runs_roots();
        assert_eq!(roots.len(), 1);
        let mut sampler = runs::Sampler::default();
        let mut found = None;
        for _ in 0..100 {
            let snap = sampler.sample(&roots, std::process::id(), true);
            if let Some(r) = snap.groups[0].rows.iter().find(|r| r.cmd == "sleep 37") {
                found = Some((r.key(), snap.clone()));
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        let (key, snap) = found.expect("o sleep aparece no grupo do shell");
        // Só as linhas da árvore: os shells de outros testes (mesmo pid e mesmos ids) caem no "fora da árvore".
        assert_eq!(snap.groups[0].rows.iter().filter(|r| r.depth == 0).count(), 1);
        let _ = ext.update(Message::Runs(RunsMsg::Snapshot(std::sync::Arc::new(snap))), &mut Context::new(&root, None));
        let _ = ext.update(Message::Runs(RunsMsg::Stop(vec![key])), &mut Context::new(&root, None));
        let mut gone = false;
        for _ in 0..100 {
            if sampler.sample(&roots, std::process::id(), false).find(key).is_none() {
                gone = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        assert!(gone, "o Parar encerrou o sleep");
        assert!(ext.shells[0].term.shell_pid().is_some_and(tea_core::os::process_alive), "o shell continua");
        ext.shells.remove(0).forget();
    }

    #[test]
    fn a_terminal_moves_to_the_editor_and_back() {
        use tea_core::Request;
        let root = std::env::temp_dir().join(format!("idetea-to-editor-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let mut ext = TerminalExtension::new();
        let _ = ext.activate(&mut Context::new(&root, None));
        assert!(ext.start(&mut Context::new(&root, None)));
        assert!(ext.start(&mut Context::new(&root, None)));
        let (first, second) = (ext.shells[0].term.id, ext.shells[1].term.id);
        let editor_tab = |requests: &[Request], key: u64| {
            requests.iter().find_map(|r| match r {
                Request::EditorTab(t) if t.key == key => Some(t.clone()),
                _ => None,
            })
        };
        let closed = |requests: &[Request], key: u64| requests.iter().any(|r| matches!(r, Request::CloseEditorTab { key: k } if *k == key));

        let mut ctx = Context::new(&root, None);
        let _ = ext.on_command("terminal.to_editor", &mut ctx);
        let tab = editor_tab(&ctx.into_requests(), second).expect("a aba do editor");
        assert!(tab.focus && tab.icon == Icon::Terminal);
        assert_eq!(ext.current().map(|t| t.id), Some(first), "o painel mostra o outro");
        assert_eq!(ext.tabs().iter().map(|(_, id)| *id).collect::<Vec<_>>(), vec![first]);
        assert!(ext.tab_view(second).is_some() && ext.tab_view(first).is_none());
        assert_eq!(ext.snapshot().tabs.iter().map(|t| t.editor).collect::<Vec<_>>(), vec![false, true]);

        // O núcleo diz que a aba está na tela, com o foco; renomear pelo menu dela muda o título da aba.
        let _ = ext.on_event(&CoreEvent::EditorTabs { shown: vec![second], active: Some(second) }, &mut Context::new(&root, None));
        let mut ctx = Context::new(&root, None);
        let _ = ext.on_command("terminal.rename_editor", &mut ctx);
        assert!(ctx.into_requests().iter().any(|r| matches!(r, Request::Pick(_))));
        let mut ctx = Context::new(&root, None);
        let _ = ext.update(Message::Rename(second, "agente".into()), &mut ctx);
        assert_eq!(editor_tab(&ctx.into_requests(), second).map(|t| t.title), Some("agente".into()));

        // De volta ao painel, na tela.
        let mut ctx = Context::new(&root, None);
        let _ = ext.on_command("terminal.to_panel", &mut ctx);
        assert!(closed(&ctx.into_requests(), second));
        assert_eq!(ext.current().map(|t| t.id), Some(second));
        assert!(ext.docked.is_empty());

        // Fechar a aba do editor encerra o terminal (um shell, sem perguntar); o painel continua no dele.
        let _ = ext.on_command("terminal.to_editor", &mut Context::new(&root, None));
        let mut ctx = Context::new(&root, None);
        let _ = ext.on_event(&CoreEvent::EditorTabClose { key: second }, &mut ctx);
        assert!(closed(&ctx.into_requests(), second));
        assert_eq!(ext.shells.len(), 1);
        assert_eq!(ext.current().map(|t| t.id), Some(first));

        // O último terminal do painel vai para o editor: o painel se esconde.
        let mut ctx = Context::new(&root, None);
        let _ = ext.on_command("terminal.to_editor", &mut ctx);
        let requests = ctx.into_requests();
        assert!(requests.iter().any(|r| matches!(r, Request::PanelVisibility { visible: Some(false), .. })));
        assert!(!ext.showing());

        // Reabrindo: volta ao editor, sem pegar o foco.
        let saved = ext.snapshot();
        let mut again = TerminalExtension::new();
        let _ = again.activate(&mut Context::new(&root, None));
        let mut ctx = Context::new(&root, None);
        let _ = again.restore(saved, &mut ctx);
        let id = again.shells[0].term.id;
        assert!(!editor_tab(&ctx.into_requests(), id).expect("volta ao editor").focus);
        assert!(again.docked.contains_key(&id) && again.current().is_none());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Os shells voltam na pasta onde estavam, com a aba da tela e o lado do painel dividido; uma pasta que sumiu
    /// vira a raiz.
    #[cfg(target_os = "linux")]
    #[test]
    fn shells_come_back_in_their_folder_with_the_active_tab_and_the_split() {
        let root = std::env::temp_dir().join(format!("idetea-restore-dirs-{}", std::process::id()));
        let sub = root.join("crates/app");
        std::fs::create_dir_all(&sub).unwrap();
        let root = root.canonicalize().unwrap();
        let sub = sub.canonicalize().unwrap();
        let mut ext = TerminalExtension::new();
        let _ = ext.activate(&mut Context::new(&root, None));
        let shell = |dir: Option<PathBuf>, active: bool, beside: Option<bool>| saved::Tab { dir, active, beside, ..saved::Tab::default() };
        let saved = saved::Saved {
            root: root.clone(),
            tabs: vec![
                shell(None, false, None),
                shell(Some(sub.clone()), true, None),
                shell(Some(root.join("sumiu")), false, Some(true)),
            ],
        };
        let _ = ext.restore(saved, &mut Context::new(&root, None));
        assert_eq!(ext.shown, Shown::Shell(1), "a aba que estava na tela");
        assert_eq!(ext.split, Some(Split { other: ext.shells[2].term.id, right: true }));
        let pid = |i: usize| ext.shells[i].term.shell_pid().unwrap();
        assert_eq!(tea_core::os::process_cwd(pid(1)), Some(sub.clone()), "na pasta onde estava");
        assert_eq!(tea_core::os::process_cwd(pid(2)), Some(root.clone()), "a pasta sumiu: a raiz");
        let now = ext.snapshot();
        let flags: Vec<_> = now.tabs.iter().map(|t| (t.dir.clone(), t.active, t.beside)).collect();
        assert_eq!(flags, vec![(None, false, None), (Some(sub), true, None), (None, false, Some(true))]);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// RFC 0024, M1.2: a próxima/anterior dão a volta; o nome dado vale mais que o padrão e vazio volta a ele.
    #[cfg(unix)]
    #[test]
    fn tabs_cycle_and_rename() {
        let root = std::env::temp_dir().join(format!("idetea-tabs-cycle-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let mut ext = TerminalExtension::new();
        let _ = ext.activate(&mut Context::new(&root, None));
        for _ in 0..3 {
            assert!(ext.start(&mut Context::new(&root, None)));
        }
        assert_eq!(ext.shown, Shown::Shell(2));
        let _ = ext.on_command("terminal.next", &mut Context::new(&root, None));
        assert_eq!(ext.shown, Shown::Shell(0), "dá a volta");
        let _ = ext.on_command("terminal.prev", &mut Context::new(&root, None));
        assert_eq!(ext.shown, Shown::Shell(2));
        let id = ext.shells[1].term.id;
        let _ = ext.update(Message::Rename(id, "  servidor\n ".into()), &mut Context::new(&root, None));
        assert_eq!(ext.tab_label(Shown::Shell(1), id), "servidor");
        let _ = ext.update(Message::Rename(id, "   ".into()), &mut Context::new(&root, None));
        assert_eq!(ext.tab_label(Shown::Shell(1), id), fl!("terminal-tab-n", number = 2));
        let _ = ext.update(Message::ShowId(id), &mut Context::new(&root, None));
        assert_eq!(ext.shown, Shown::Shell(1));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// RFC 0024, M1.1: uma tarefa que falha deixa a aba com o código.
    #[cfg(unix)]
    #[test]
    fn a_failed_task_shows_its_exit_code() {
        let root = std::env::temp_dir().join(format!("idetea-task-exit-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let mut ext = TerminalExtension::new();
        let _ = ext.activate(&mut Context::new(&root, None));
        let _ = ext.run_task("falha", "exit 4", &root.clone(), "{code}", &mut Context::new(&root, None));
        let path = ext.task.as_ref().unwrap().status_path.clone();
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        while !path.exists() && std::time::Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(50));
        }
        let _ = ext.update(Message::TaskPoll, &mut Context::new(&root, None));
        let id = ext.task.as_ref().unwrap().term.id;
        assert_eq!(ext.activity[&id].state(Instant::now()), activity::State::Exited(4));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// RFC 0024, M1.1: um pedido que falha deixa a aba com o código (vermelha), também depois de o pedido sumir.
    #[cfg(unix)]
    #[test]
    fn a_failed_request_shows_its_exit_code() {
        let root = std::env::temp_dir().join(format!("idetea-agent-exit-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join(agents::DIR)).unwrap();
        let doc = serde_json::json!({"format": agents::FORMAT, "version": 1, "title": "Falha", "command": "exit 3"});
        std::fs::write(root.join(agents::DIR).join("falha.json"), doc.to_string()).unwrap();
        let mut ext = TerminalExtension::new();
        let _ = ext.activate(&mut Context::new(&root, None));
        let _ = ext.update(Message::Requests(agents::scan(&root)), &mut Context::new(&root, None));
        let request = ext.pending["falha"].clone();
        let _ = ext.update(Message::Allow(Box::new(request)), &mut Context::new(&root, None));
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        while status(&root, "falha") != "exited" && std::time::Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(50));
        }
        let _ = ext.update(Message::Requests(agents::scan(&root)), &mut Context::new(&root, None));
        let id = ext.agents[0].term.id;
        assert_eq!(ext.activity[&id].state(Instant::now()), activity::State::Exited(3));
        // Como o `idetea run`: apaga o pedido e o status.
        std::fs::remove_file(root.join(agents::DIR).join("falha.json")).unwrap();
        std::fs::remove_file(agents::status_path(&root, "falha")).unwrap();
        let _ = ext.update(Message::Requests(agents::scan(&root)), &mut Context::new(&root, None));
        assert_eq!(ext.activity[&id].state(Instant::now()), activity::State::Exited(3));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[cfg(unix)]
    #[test]
    fn agent_script_writes_the_exit_code() {
        let dir = std::env::temp_dir().join(format!("idetea-agent-script-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let status = dir.join("x.status.json");
        let out = std::process::Command::new("/bin/sh")
            .args(["-c", AGENT_SCRIPT, "sh", "echo oi; exit 7", status.to_str().unwrap(), "4321", "[fim: ", "]", r#","branch":"a/b""#])
            .stdin(std::process::Stdio::null())
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(text.contains("oi\n") && text.contains("[fim: 7]"), "{text}");
        let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&status).unwrap()).unwrap();
        assert_eq!(v["state"], "exited");
        assert_eq!(v["code"], 7);
        assert_eq!(v["ide"], 4321);
        assert_eq!(v["format"], agents::STATUS_FORMAT);
        assert_eq!(v["branch"], "a/b", "o script grava os campos extras do status");
        assert!(!dir.join("x.status.json.tmp").exists());
    }
}
