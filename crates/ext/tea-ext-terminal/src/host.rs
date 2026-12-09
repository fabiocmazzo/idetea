//! Terminais no `idetea pty-host` (RFC 0024, M3, `[terminal] persist`): abrir, religar, encerrar e achar os que
//! nenhuma aba reclamou. A conexão vira um [`iced_term::remote::Remote`], e o `iced_term` a lê como leria um PTY.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use iced_term::remote::{Remote, RemoteControl};
use serde_json::json;
use tea_pty_host::Client;

/// Um terminal do host, pronto para virar uma aba.
pub struct Opened {
    /// O id dele no host (fica nas abas salvas).
    pub id: u64,
    pub remote: Remote,
    /// O que ele mostrou antes de esta aba ligar (vai como `preamble`).
    pub buffered: Vec<u8>,
}

/// O socket do host deste usuário e o binário que o sobe (esta mesma IDE).
fn endpoint() -> Result<(PathBuf, PathBuf), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    Ok((tea_pty_host::socket_path()?, exe))
}

/// Abre `program` no host (subindo o host se preciso), na pasta `cwd`, e liga a ele. O programa recebe o ambiente
/// desta IDE, não o de quem subiu o host, mais `env`. `title` é o nome com que ele aparece na lista dos órfãos. O host
/// o encerra depois de `days` dias sem nenhuma aba ligada (0: nunca).
pub fn spawn(
    program: &str,
    args: &[String],
    cwd: &Path,
    env: &HashMap<String, String>,
    project: &Path,
    title: &str,
    days: u32,
) -> Result<Opened, String> {
    let (path, exe) = endpoint()?;
    let mut client = tea_pty_host::ensure(&path, &exe)?;
    let mut all: HashMap<String, String> = std::env::vars().collect();
    all.extend(env.iter().map(|(k, v)| (k.clone(), v.clone())));
    let answer = client
        .request(&json!({"op": "spawn", "program": program, "args": args, "cwd": cwd, "env": all,
                         "cols": 80, "rows": 24, "project": project, "title": title,
                         "expire_secs": u64::from(days) * 86_400}))
        .map_err(|e| e.to_string())?;
    let Some(id) = answer["id"].as_u64() else {
        return Err(answer["error"].as_str().unwrap_or("spawn").to_string());
    };
    attach_with(&path, client, id).inspect_err(|_| kill(id))
}

/// Liga de novo ao terminal `id` do host, se ele ainda roda (e não está ligado em outra janela).
pub fn attach(id: u64) -> Result<Opened, String> {
    let (path, _) = endpoint()?;
    let mut client = Client::connect(&path).map_err(|e| e.to_string())?;
    let list = client.request(&json!({"op": "list"})).map_err(|e| e.to_string())?;
    let running = list["terminals"].as_array().into_iter().flatten().any(|t| t["id"] == id && t["running"] == true);
    if !running {
        return Err(format!("o terminal {id} não roda mais no host"));
    }
    attach_with(&path, client, id)
}

fn attach_with(path: &Path, control: Client, id: u64) -> Result<Opened, String> {
    let attached = Client::attach(path, id, false).map_err(|e| e.to_string())?;
    let size = (attached.cols, attached.rows);
    let remote = Remote {
        data: attached.stream,
        pid: pid_of(path, id),
        size: Some(size),
        control: Box::new(Control { client: control, id, last: Some(size) }),
    };
    Ok(Opened { id, remote, buffered: attached.buffered })
}

fn pid_of(path: &Path, id: u64) -> Option<u32> {
    let list = Client::connect(path).ok()?.request(&json!({"op": "list"})).ok()?;
    let t = list["terminals"].as_array()?.iter().find(|t| t["id"] == id)?.clone();
    t["pid"].as_u64().and_then(|p| u32::try_from(p).ok())
}

/// Encerra o terminal `id` do host e o esquece (fechar a aba). Sem host, não há o que encerrar.
pub fn kill(id: u64) {
    let Ok((path, _)) = endpoint() else { return };
    if let Ok(mut c) = Client::connect(&path) {
        let _ = c.request(&json!({"op": "kill", "id": id}));
    }
}

/// Um terminal do host que nenhuma aba reclamou.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Orphan {
    pub id: u64,
    /// O nome que a aba tinha (vazio num shell).
    pub title: String,
    /// O `IDETEA_TERMINAL` que ele recebeu (vazio se não recebeu).
    pub hook: String,
}

/// Os terminais do projeto que ainda rodam no host sem nenhuma aba ligada e que não estão em `known` (os que esta
/// IDE já religou). Sem host rodando, nenhum: não sobe um só para olhar.
pub fn orphans(project: &Path, known: &[u64]) -> Vec<Orphan> {
    match tea_pty_host::socket_path() {
        Ok(path) => orphans_at(&path, project, known),
        Err(_) => Vec::new(),
    }
}

fn orphans_at(path: &Path, project: &Path, known: &[u64]) -> Vec<Orphan> {
    let Ok(mut client) = Client::connect(path) else { return Vec::new() };
    let Ok(list) = client.request(&json!({"op": "list", "project": project})) else { return Vec::new() };
    let terms = list["terminals"].as_array().cloned().unwrap_or_default();
    terms
        .iter()
        .filter(|t| t["running"] == true && t["attached"] == false)
        .filter_map(|t| {
            let text = |k: &str| t[k].as_str().unwrap_or_default().to_string();
            Some(Orphan { id: t["id"].as_u64()?, title: text("title"), hook: text("hook") })
        })
        .filter(|o| !known.contains(&o.id))
        .collect()
}

/// O lado de controle de uma aba: o tamanho da janela e, no fim, o código de saída.
struct Control {
    client: Client,
    id: u64,
    /// O último tamanho mandado: o `iced_term` pede um resize a cada evento, e só uma mudança vai ao host.
    last: Option<(u16, u16)>,
}

impl RemoteControl for Control {
    fn resize(&mut self, cols: u16, rows: u16) {
        if self.last == Some((cols, rows)) {
            return;
        }
        if self.client.request(&json!({"op": "resize", "id": self.id, "cols": cols, "rows": rows})).is_ok() {
            self.last = Some((cols, rows));
        }
    }

    fn exit_code(&mut self) -> Option<i32> {
        let list = self.client.request(&json!({"op": "list"})).ok()?;
        let t = list["terminals"].as_array()?.iter().find(|t| t["id"] == self.id)?.clone();
        if t["running"] == true {
            return None;
        }
        t["code"].as_i64().and_then(|c| i32::try_from(c).ok())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced_term::settings::{BackendSettings, Settings};
    use std::time::{Duration, Instant};

    fn wait_for(term: &iced_term::Terminal, needle: &str) -> bool {
        let end = Instant::now() + Duration::from_secs(10);
        while Instant::now() < end {
            if joined(term).contains(needle) {
                return true;
            }
            std::thread::sleep(Duration::from_millis(30));
        }
        false
    }

    /// O texto da tela com as linhas quebradas emendadas (sem os espaços do fim de cada uma).
    fn joined(term: &iced_term::Terminal) -> String {
        term.text(200).lines().map(str::trim_end).collect()
    }

    fn type_in(term: &mut iced_term::Terminal, text: &str) {
        term.handle(iced_term::Command::ProxyToBackend(iced_term::BackendCommand::Write(text.as_bytes().to_vec())));
    }

    fn terminal(n: u64, opened: Opened) -> iced_term::Terminal {
        let backend = BackendSettings {
            preamble: opened.buffered,
            remote: Some(iced_term::remote::RemoteSlot::new(opened.remote)),
            ..BackendSettings::default()
        };
        iced_term::Terminal::new(n, Settings { backend, ..Settings::default() }).unwrap()
    }

    /// Uma aba do `iced_term` sobre o host: o que se digita chega ao shell e a saída volta; a aba sai (a IDE fechou)
    /// e o shell continua; uma aba nova religa e mostra a tela de antes, reproduzida no tamanho em que foi desenhada
    /// (uma linha que quebrava volta inteira), com o pid do shell. No fim, o código de saída.
    #[test]
    fn a_tab_on_the_host_comes_back_with_its_screen() {
        let dir = std::env::temp_dir().join(format!("idetea-host-tab-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("pty-host.sock");
        let p = path.clone();
        let server = std::thread::spawn(move || tea_pty_host::serve(&p, Duration::from_millis(300)));
        let end = Instant::now() + Duration::from_secs(5);
        while Client::connect(&path).is_err() && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(20));
        }
        let mut c = Client::connect(&path).unwrap();
        let spawned = c.request(&json!({"op": "spawn", "program": "/bin/sh", "env": {"PS1": "$ "}})).unwrap();
        let id = spawned["id"].as_u64().unwrap();

        let mut term = terminal(1, attach_with(&path, Client::connect(&path).unwrap(), id).unwrap());
        assert_eq!(term.shell_pid().map(u64::from), spawned["pid"].as_u64(), "o pid do shell, para a pasta dele");
        // Uma tela estreita, e uma linha que quebra nela.
        let narrow = iced::Size::new(500.0, 300.0);
        term.handle(iced_term::Command::ProxyToBackend(iced_term::BackendCommand::Resize(Some(narrow), None)));
        type_in(&mut term, "stty size; echo ola-$((20+3))\n");
        assert!(wait_for(&term, "ola-23"), "{}", term.text(50));
        // Como o `PROMPT_SP` do zsh: escreve até a borda e volta com `\r`. Só fica certo na largura em que foi
        // escrito: "A" no começo da linha (que quebra) e "C" logo abaixo dele; em outra largura, sai "C…B".
        let cols: usize = term.text(200).lines().map(str::trim).find_map(|l| l.split_once(' ')?.1.parse().ok()).unwrap();
        type_in(&mut term, &format!("printf 'A%{}sB\\rC\\n'\n", cols - 1));
        assert!(wait_for(&term, "ola-23"), "{}", term.text(50));
        let edge = |term: &iced_term::Terminal| {
            let text = term.text(200);
            text.lines().map(str::trim_end).any(|l| l.starts_with("A ") && l.ends_with(" C") && !l.contains('B'))
        };
        let end = Instant::now() + Duration::from_secs(10);
        while !edge(&term) && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(30));
        }
        assert!(edge(&term), "{}", term.text(50));
        let screen = term.text(200);
        let stty = screen.lines().map(str::trim).find(|l| {
            l.split(' ').count() == 2 && l.split(' ').all(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
        });
        let stty = stty.unwrap_or_default().to_string();
        drop(term);

        // A IDE fechou; o shell segue rodando, e a aba nova volta com a tela.
        std::thread::sleep(Duration::from_millis(200));
        let opened = attach_with(&path, Client::connect(&path).unwrap(), id).unwrap();
        assert_eq!(opened.remote.size.map(|(c, r)| format!("{r} {c}")), Some(stty), "o host diz o tamanho do PTY");
        let mut term = terminal(2, opened);
        assert!(wait_for(&term, "ola-23"), "a tela volta: {}", term.text(50));
        assert!(edge(&term), "reproduzida no tamanho em que foi desenhada: {}", term.text(50));
        type_in(&mut term, "echo de-novo; exit 4\n");
        assert!(wait_for(&term, "de-novo"), "{}", term.text(50));
        let end = Instant::now() + Duration::from_secs(10);
        let code = loop {
            let list = c.request(&json!({"op": "list"})).unwrap();
            if list["terminals"][0]["running"] == false || Instant::now() > end {
                break list["terminals"][0]["code"].as_i64();
            }
            std::thread::sleep(Duration::from_millis(30));
        };
        assert_eq!(code, Some(4));
        c.request(&json!({"op": "kill", "id": id})).unwrap();
        drop((c, term));
        assert_eq!(server.join().unwrap(), Ok(()));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Órfãos: os terminais do projeto que rodam sem aba e que esta IDE não religou, com o nome que a aba tinha. Um
    /// ligado, um de outro projeto, um que terminou e um já conhecido ficam de fora.
    #[test]
    fn orphans_are_the_unclaimed_terminals_of_the_project() {
        let dir = std::env::temp_dir().join(format!("idetea-host-orphans-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("pty-host.sock");
        let p = path.clone();
        let server = std::thread::spawn(move || tea_pty_host::serve(&p, Duration::from_millis(300)));
        let end = Instant::now() + Duration::from_secs(5);
        while Client::connect(&path).is_err() && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(20));
        }
        let spawn = |args: &[&str], project: &str, title: &str| {
            let mut c = Client::connect(&path).unwrap();
            let env = json!({"IDETEA_TERMINAL": format!("42-{title}")});
            let request = json!({"op": "spawn", "program": "/bin/sh", "args": args, "project": project, "title": title, "env": env});
            let a = c.request(&request).unwrap();
            a["id"].as_u64().unwrap_or_else(|| panic!("{a}"))
        };
        let build = spawn(&[], "/x/app", "build");
        let shell = spawn(&[], "/x/app", "");
        let attached = spawn(&[], "/x/app", "ligado");
        let known = spawn(&[], "/x/app", "religado");
        let _other = spawn(&[], "/y/outro", "outro");
        let ended = spawn(&["-c", "exit 0"], "/x/app", "terminou");
        let _link = Client::attach(&path, attached, false).unwrap();
        let end = Instant::now() + Duration::from_secs(5);
        let mut c = Client::connect(&path).unwrap();
        while Instant::now() < end {
            let list = c.request(&json!({"op": "list"})).unwrap();
            if list["terminals"].as_array().unwrap().iter().any(|t| t["id"] == ended && t["running"] == false) {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        let found = orphans_at(&path, Path::new("/x/app"), &[known]);
        assert_eq!(
            found,
            vec![
                Orphan { id: build, title: "build".into(), hook: "42-build".into() },
                Orphan { id: shell, title: String::new(), hook: "42-".into() }
            ]
        );
        assert!(orphans_at(&dir.join("nenhum.sock"), Path::new("/x/app"), &[]).is_empty(), "sem host, nenhum");
        for t in c.request(&json!({"op": "list"})).unwrap()["terminals"].as_array().unwrap().clone() {
            c.request(&json!({"op": "kill", "id": t["id"]})).unwrap();
        }
        drop((c, _link));
        assert_eq!(server.join().unwrap(), Ok(()));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
