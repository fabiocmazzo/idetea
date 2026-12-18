//! O lado da IDE do `idetea db-host`.

use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::connection::Connection;
use crate::secret::Secret;

/// Mais que os prazos do próprio host, que dão uma mensagem melhor.
const TIMEOUT: Duration = Duration::from_secs(20);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tested {
    pub version: String,
    pub took: Duration,
}

/// Por que não deu certo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    /// Um dos códigos de [`tea_db_host::codes`].
    Code(String),
    /// A mensagem do banco, como ele a deu.
    Raw(String),
    Keychain(String),
    MissingEnv(String),
    /// O processo auxiliar não subiu ou morreu.
    Host(String),
    /// O `connections.toml` não pôde ser lido ou gravado.
    File(String),
}

/// Este mesmo executável, como `db-host`.
pub fn host() -> Result<Command, Problem> {
    // No Linux, o link do processo serve mesmo depois de a IDE ser reinstalada por cima.
    #[cfg(target_os = "linux")]
    let exe = std::path::PathBuf::from("/proc/self/exe");
    #[cfg(not(target_os = "linux"))]
    let exe = std::env::current_exe().map_err(|e| Problem::Host(e.to_string()))?;
    let mut cmd = Command::new(exe);
    cmd.arg("db-host");
    Ok(cmd)
}

/// Conecta, pergunta a versão e fecha.
pub fn test(mut host: Command, c: &Connection, password: Option<&Secret>) -> Result<Tested, Problem> {
    let failed = |e: std::io::Error| Problem::Host(e.to_string());
    tea_core::os::hide_console(&mut host);
    let start = Instant::now();
    let mut child = host.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(failed)?;
    let (Some(mut stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
        return Err(Problem::Host("stdio".into()));
    };
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut line = String::new();
        let read = BufReader::new(stdout).read_line(&mut line);
        let _ = tx.send(read.map(|_| line));
    });
    let sent = writeln!(stdin, "{}", c.request(password));
    let answer = match sent {
        Ok(()) => rx.recv_timeout(TIMEOUT),
        Err(e) => Ok(Err(e)),
    };
    let took = start.elapsed();
    drop(stdin);
    let _ = child.kill();
    let _ = child.wait();
    let line = answer.map_err(|_| Problem::Code(tea_db_host::codes::TIMEOUT.into()))?.map_err(failed)?;
    let v: Value = serde_json::from_str(&line).map_err(|_| Problem::Host(String::new()))?;
    if v["ok"] == true {
        return Ok(Tested { version: v["version"].as_str().unwrap_or_default().to_string(), took });
    }
    Err(match v["code"].as_str() {
        Some(code) => Problem::Code(code.into()),
        None => Problem::Raw(v["error"].as_str().unwrap_or_default().to_string()),
    })
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    fn fake(script: &str) -> Command {
        let mut cmd = Command::new("/bin/sh");
        cmd.args(["-c", script]);
        cmd
    }

    #[test]
    fn answers_and_failures() {
        let c = Connection::default();
        let ok = test(fake(r#"read l; printf '{"id":1,"ok":true,"version":"X 1"}\n'; sleep 30"#), &c, None).unwrap();
        assert_eq!(ok.version, "X 1");
        assert!(ok.took < Duration::from_secs(5), "não espera o processo terminar");
        let code = test(fake(r#"read l; printf '{"id":1,"ok":false,"code":"certificate","error":"certificate"}\n'"#), &c, None);
        assert_eq!(code, Err(Problem::Code("certificate".into())));
        let raw = test(fake(r#"read l; printf '{"id":1,"ok":false,"code":null,"error":"senha errada"}\n'"#), &c, None);
        assert_eq!(raw, Err(Problem::Raw("senha errada".into())));
        assert!(matches!(test(fake("exit 1"), &c, None), Err(Problem::Host(_))));
        assert!(matches!(test(Command::new("/nao/existe"), &c, None), Err(Problem::Host(_))));
    }

    #[test]
    fn the_password_goes_only_through_stdin() {
        let c = Connection { user: "ana".into(), ..Connection::default() };
        // O processo devolve o que recebeu na entrada, e os próprios argumentos.
        let script = r#"read -r l; case "$l" in *'"password":"segredo"'*) printf '{"ok":true,"version":"%s"}\n' "$*";; esac"#;
        let ok = test(fake(script), &c, Some(&Secret::new("segredo"))).unwrap();
        assert!(!ok.version.contains("segredo"));
    }
}
