//! Os pedidos dos agentes (`idetea db …`), por arquivos em `.idetea/db/`.
//!
//! - `<id>.json`: o pedido. Quem pede renova a data dele enquanto espera; parado, o pedido deixa de valer.
//! - `<id>.taken`: a IDE que o pegou, que também renova a data. Só uma pega, mesmo com duas abertas no projeto.
//! - `<id>.answer.json`: a resposta, que pode ter dados do banco. Só o usuário a lê, e quem pediu a apaga.
//!
//! O que vale é o que a IDE leu ao pegar o pedido: mudar o arquivo depois não muda o que ela mostra nem o que roda. Um
//! pedido cuja data não anda (esquecido, ou dentro de um repositório clonado) nunca é atendido.

pub mod cli;
pub mod log;
pub mod panel;
pub mod run;

use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use iced::futures::channel::mpsc;
use serde::{Deserialize, Serialize};

use crate::connection::Connection;
use crate::results::Format;

const FORMAT: &str = "idetea-db";
/// De quanto em quanto tempo cada lado olha a pasta e renova as datas.
const POLL: Duration = Duration::from_millis(200);
/// Sem sinal por este tempo, o outro lado se foi.
const SILENCE: Duration = Duration::from_secs(10);
/// Sem sinal por este tempo e com o processo terminado (um Ctrl+C), não há o que esperar: o cartão sai logo do painel, e
/// ninguém clica nele pensando que é o pedido seguinte. Só o processo não basta: num contêiner, o número dele é outro.
const DEAD: Duration = Duration::from_secs(1);
/// O maior pedido. Cabe qualquer SQL que dê para conferir na tela.
const MAX_REQUEST: u64 = 200 * 1024;

pub const REFUSED: &str = "refused";
pub const INVALID: &str = "invalid";
pub const FAILED: &str = "failed";

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "op", rename_all = "lowercase")]
pub enum Ask {
    List,
    Schema {
        connection: String,
        table: Option<String>,
    },
    Query {
        connection: String,
        sql: String,
        #[serde(default)]
        write: bool,
        limit: usize,
        output: Format,
        /// Segundos até cancelar a consulta.
        max_time: u64,
    },
    Add {
        name: String,
        connection: Box<Connection>,
    },
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Request {
    #[serde(skip)]
    pub id: String,
    format: String,
    version: u32,
    /// A IDE de cuja aba o pedido saiu.
    ide: Option<u32>,
    /// O processo que espera a resposta.
    pid: Option<u32>,
    #[serde(default)]
    pub source: String,
    pub reason: Option<String>,
    #[serde(flatten)]
    pub ask: Ask,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Answer {
    /// Um dos códigos deste módulo, se não deu certo.
    pub code: Option<String>,
    pub error: String,
    /// O que o comando imprime.
    pub text: String,
    pub rows: Option<usize>,
    pub more: bool,
    pub cut: usize,
    pub affected: Option<u64>,
}

impl Answer {
    pub fn text(text: impl Into<String>) -> Self {
        Self { text: text.into(), ..Self::default() }
    }

    pub fn error(code: &str, error: impl Into<String>) -> Self {
        Self { code: Some(code.into()), error: error.into(), ..Self::default() }
    }
}

#[derive(Debug, Clone)]
pub enum Event {
    New(Box<Request>),
    /// Quem pediu desistiu ou terminou.
    Gone(String),
}

fn dir(root: &Path) -> PathBuf {
    root.join(".idetea").join("db")
}

fn request_path(root: &Path, id: &str) -> PathBuf {
    dir(root).join(format!("{id}.json"))
}

fn taken_path(root: &Path, id: &str) -> PathBuf {
    dir(root).join(format!("{id}.taken"))
}

fn answer_path(root: &Path, id: &str) -> PathBuf {
    dir(root).join(format!("{id}.answer.json"))
}

fn private() -> std::fs::OpenOptions {
    let mut options = std::fs::OpenOptions::new();
    options.write(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options
}

/// Grava pelo temporário, para o outro lado nunca ver meio arquivo.
fn write_whole(path: &Path, text: &str) -> std::io::Result<()> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let tmp = path.with_file_name(format!(".{name}.tmp"));
    let _ = std::fs::remove_file(&tmp);
    private().create_new(true).open(&tmp)?.write_all(text.as_bytes())?;
    std::fs::rename(&tmp, path).inspect_err(|_| drop(std::fs::remove_file(&tmp)))
}

/// Renova a data. `false`: o arquivo não está mais lá.
fn touch(path: &Path) -> bool {
    std::fs::OpenOptions::new().write(true).open(path).and_then(|f| f.set_modified(SystemTime::now())).is_ok()
}

fn modified(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

/// Responde, se alguém ainda espera.
pub fn answer(root: &Path, id: &str, answer: &Answer) {
    if request_path(root, id).exists()
        && let Ok(text) = serde_json::to_string(answer)
        && let Err(e) = write_whole(&answer_path(root, id), &text)
    {
        eprintln!("idetea: {}: {e}", answer_path(root, id).display());
    }
}

fn read(root: &Path, id: &str) -> Result<Request, String> {
    let path = request_path(root, id);
    if std::fs::metadata(&path).map_err(|e| e.to_string())?.len() > MAX_REQUEST {
        return Err(fl!("database-agent-too-big"));
    }
    let text = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let mut r: Request = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    if r.format != FORMAT || r.version != 1 {
        return Err(format!("format: {} {}", r.format, r.version));
    }
    r.id = id.into();
    r.source = visible(r.source.trim()).chars().take(60).collect();
    if r.source.is_empty() {
        r.source = "agent".into();
    }
    r.reason = r.reason.map(|s| visible(s.trim()).chars().take(500).collect()).filter(|s: &String| !s.is_empty());
    Ok(r)
}

/// Troca por um código o que não se vê ou muda a ordem do texto na tela: a pessoa aprova o que está lendo.
pub fn visible(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        let hidden = matches!(c, '\u{ad}' | '\u{61c}' | '\u{180e}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}' | '\u{e0000}'..='\u{e007f}');
        if hidden || (c.is_control() && !matches!(c, '\n' | '\t')) {
            if c != '\r' {
                out.extend(c.escape_unicode());
            }
        } else {
            out.push(c);
        }
    }
    out
}

struct Seen {
    modified: Option<SystemTime>,
    /// Quando a data andou pela última vez, no relógio desta IDE.
    changed: Instant,
    ours: bool,
    pid: Option<u32>,
}

struct Watch {
    root: PathBuf,
    ide: u32,
    seen: HashMap<String, Seen>,
}

impl Watch {
    fn new(root: &Path, ide: u32) -> Self {
        Self { root: root.to_path_buf(), ide, seen: HashMap::new() }
    }

    fn remove(&self, id: &str) {
        for path in [answer_path(&self.root, id), request_path(&self.root, id), taken_path(&self.root, id)] {
            let _ = std::fs::remove_file(path);
        }
    }

    fn take(&self, id: &str) -> Option<Request> {
        let request = read(&self.root, id);
        if let Ok(r) = &request
            && r.ide.is_some_and(|p| p != self.ide && tea_core::os::process_alive(p))
        {
            return None;
        }
        private().create_new(true).open(taken_path(&self.root, id)).ok()?;
        match request {
            Ok(r) => Some(r),
            Err(e) => {
                answer(&self.root, id, &Answer::error(INVALID, fl!("database-agent-invalid", error = e)));
                None
            }
        }
    }

    fn look(&mut self, now: Instant) -> Vec<Event> {
        let mut out = Vec::new();
        let mut requests = Vec::new();
        let mut others = Vec::new();
        for entry in std::fs::read_dir(dir(&self.root)).into_iter().flatten().flatten() {
            let name = entry.file_name();
            let Some(name) = name.to_str() else { continue };
            let valid = |id: &str| !id.is_empty() && id.len() <= 64 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
            if let Some(id) = name.strip_suffix(".answer.json").or_else(|| name.strip_suffix(".taken")).filter(|id| valid(id)) {
                others.push(id.to_string());
            } else if let Some(id) = name.strip_suffix(".json").filter(|id| valid(id)) {
                requests.push(id.to_string());
            }
        }
        for id in &requests {
            let modified = modified(&request_path(&self.root, id));
            let Some(seen) = self.seen.get_mut(id) else {
                self.seen.insert(id.clone(), Seen { modified, changed: now, ours: false, pid: None });
                continue;
            };
            if seen.modified != modified {
                (seen.modified, seen.changed) = (modified, now);
                if seen.ours {
                    touch(&taken_path(&self.root, id));
                } else if let Some(r) = self.take(id) {
                    if let Some(seen) = self.seen.get_mut(id) {
                        (seen.ours, seen.pid) = (true, r.pid);
                    }
                    out.push(Event::New(Box::new(r)));
                }
            } else if now.duration_since(seen.changed)
                > if seen.pid.is_some_and(|p| !tea_core::os::process_alive(p)) { DEAD } else { SILENCE }
            {
                self.remove(id);
            }
        }
        // Sem o pedido, uma resposta não tem quem a leia: os dados não ficam no disco.
        for id in others.iter().filter(|id| !requests.contains(id)) {
            self.remove(id);
        }
        self.seen.retain(|id, seen| {
            let there = request_path(&self.root, id).exists();
            if !there && seen.ours {
                out.push(Event::Gone(id.clone()));
            }
            there
        });
        out
    }
}

/// Olha a pasta dos pedidos. Termina quando a subscription some.
#[allow(clippy::ptr_arg)] // `Subscription::run_with` exige `fn(&D)` com o mesmo tipo dos dados.
pub fn watch(root: &PathBuf) -> mpsc::UnboundedReceiver<Event> {
    let (tx, rx) = mpsc::unbounded();
    let mut watch = Watch::new(root, std::process::id());
    std::thread::spawn(move || {
        while !tx.is_closed() {
            for event in watch.look(Instant::now()) {
                let _ = tx.unbounded_send(event);
            }
            std::thread::sleep(POLL);
        }
    });
    rx
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("idetea-db-pedidos-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(dir(&root)).unwrap();
        root
    }

    fn put(root: &Path, id: &str, extra: &str) {
        let text = format!(r#"{{"format":"idetea-db","version":1,"op":"list"{extra}}}"#);
        std::fs::write(request_path(root, id), text).unwrap();
    }

    /// Quem pede dá sinal de vida.
    fn alive(root: &Path, id: &str, n: u64) {
        let at = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000 + n);
        std::fs::OpenOptions::new().write(true).open(request_path(root, id)).unwrap().set_modified(at).unwrap();
    }

    #[test]
    fn only_a_living_request_is_taken_and_once() {
        let root = root("vivo");
        put(&root, "a", "");
        let now = Instant::now();
        let (mut one, mut two) = (Watch::new(&root, 1), Watch::new(&root, 2));
        assert!(one.look(now).is_empty() && two.look(now).is_empty());
        assert!(one.look(now).is_empty(), "um arquivo parado não é um pedido");
        alive(&root, "a", 1);
        assert!(matches!(&one.look(now)[..], [Event::New(r)] if r.id == "a" && r.ask == Ask::List && r.source == "agent"));
        assert!(two.look(now).is_empty(), "a outra IDE não o pega também");
        alive(&root, "a", 2);
        assert!(one.look(now).is_empty() && two.look(now).is_empty());

        answer(&root, "a", &Answer::text("x"));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(std::fs::metadata(answer_path(&root, "a")).unwrap().permissions().mode() & 0o777, 0o600);
        }
        // Quem pediu morreu sem ler: nada fica no disco.
        let later = now + SILENCE + Duration::from_secs(1);
        assert!(matches!(&one.look(later)[..], [Event::Gone(id)] if id == "a"));
        assert_eq!(std::fs::read_dir(dir(&root)).unwrap().count(), 0);
        answer(&root, "a", &Answer::text("x"));
        assert!(!answer_path(&root, "a").exists(), "sem pedido não há resposta");
    }

    #[test]
    #[cfg(unix)]
    fn an_interrupted_agent_leaves_at_once() {
        let root = root("interrompido");
        let mut gone = std::process::Command::new("true").spawn().unwrap();
        gone.wait().unwrap();
        put(&root, "morto", &format!(r#","pid":{}"#, gone.id()));
        put(&root, "vivo", &format!(r#","pid":{}"#, std::process::id()));
        let mut w = Watch::new(&root, 1);
        let now = Instant::now();
        w.look(now);
        alive(&root, "morto", 1);
        alive(&root, "vivo", 1);
        assert_eq!(w.look(now).len(), 2);
        // Com a data andando, o número do processo não decide nada.
        alive(&root, "morto", 2);
        let later = now + DEAD * 2;
        assert!(w.look(later).is_empty());
        assert!(matches!(&w.look(later + DEAD * 2)[..], [Event::Gone(id)] if id == "morto"));
        assert!(request_path(&root, "vivo").exists(), "parado há pouco, mas com o processo vivo");
    }

    #[test]
    fn bad_and_foreign_requests() {
        let root = root("ruim");
        put(&root, "ruim", r#","versao":"#);
        put(&root, "outra", &format!(r#","ide":{}"#, std::process::id()));
        std::fs::write(answer_path(&root, "orfa"), "{}").unwrap();
        let mut w = Watch::new(&root, 1);
        let now = Instant::now();
        w.look(now);
        assert!(!answer_path(&root, "orfa").exists());
        alive(&root, "ruim", 1);
        alive(&root, "outra", 1);
        assert!(w.look(now).is_empty());
        let a: Answer = serde_json::from_str(&std::fs::read_to_string(answer_path(&root, "ruim")).unwrap()).unwrap();
        assert_eq!(a.code.as_deref(), Some(INVALID));
        assert!(!taken_path(&root, "outra").exists(), "é da IDE da aba onde o agente roda");
    }

    #[test]
    fn what_hides_is_shown() {
        assert_eq!(visible("select 1\n\t-- é 漢"), "select 1\n\t-- é 漢");
        assert_eq!(visible("a\u{202e}b\u{200b}\u{1b}[2J\r\n"), "a\\u{202e}b\\u{200b}\\u{1b}[2J\n");
    }
}
