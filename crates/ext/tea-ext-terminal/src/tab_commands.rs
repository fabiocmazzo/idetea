//! O motivo de cada comando de um agente no painel de execuções (RFC 0031, depois da primeira versão).
//!
//! O hook `PreToolUse` do Claude Code (`idetea hook pre-tool-use`, instalado por `idetea mascot setup-hooks`) recebe,
//! antes de cada comando da ferramenta Bash, o comando e a descrição curta que o próprio agente escreve ("Run the
//! terminal tests"). Rodando numa aba da IDE (com `IDETEA_TERMINAL`), grava os dois em
//! `.idetea/terminals/commands/<valor>-<id>.json`.
//!
//! O hook roda antes do processo existir, então não sabe o pid. O painel liga a nota ao processo pelo texto: o shell
//! que o agente abre leva o comando na própria linha de comando (o Claude Code usa `eval '<comando>'`, com as aspas
//! simples escapadas como `'"'"'`). Sem casar, nada muda: a linha continua com a linha de comando.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::Value;

/// Uma nota gravada pelo hook.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Note {
    pub path: PathBuf,
    /// O `IDETEA_TERMINAL` da aba.
    pub value: String,
    pub command: String,
    pub description: Option<String>,
    /// Quando o hook rodou (antes do processo nascer).
    pub at: SystemTime,
}

/// Descrição maior que isto é cortada.
const MAX_DESCRIPTION: usize = 200;
/// Comando maior que isto não vira nota (não daria para achar na linha de comando, que o sistema também corta).
const MAX_COMMAND: usize = 64 * 1024;
/// A entrada do hook maior que isto é ignorada.
const MAX_INPUT: u64 = 1024 * 1024;

pub fn dir(root: &Path) -> PathBuf {
    crate::tab_hooks::dir(root).join("commands")
}

/// O `id` vira parte do nome do arquivo: só letras, dígitos, `_` e `-`.
fn safe_id(id: &str) -> Option<&str> {
    (!id.is_empty() && id.len() <= 80 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')).then_some(id)
}

/// Grava a nota de um comando para a aba de `value`. Um valor ou id que não vale é ignorado.
pub fn write(root: &Path, value: &str, id: &str, command: &str, description: Option<&str>) -> std::io::Result<()> {
    let (Some(_), Some(id)) = (crate::tab_hooks::owner_and_id(value), safe_id(id)) else { return Ok(()) };
    if command.trim().is_empty() || command.len() > MAX_COMMAND {
        return Ok(());
    }
    let dir = dir(root);
    std::fs::create_dir_all(&dir)?;
    let ignore = crate::tab_hooks::dir(root).join(".gitignore");
    if !ignore.exists() {
        let _ = std::fs::write(ignore, "*\n");
    }
    let at = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as u64;
    let description = description.map(str::trim).filter(|d| !d.is_empty()).map(|d| d.chars().take(MAX_DESCRIPTION).collect::<String>());
    let body = serde_json::json!({
        "format": "idetea-terminal-command", "version": 1,
        "command": command, "description": description, "at_ms": at,
    });
    let name = format!("{value}-{id}.json");
    let tmp = dir.join(format!(".{name}.tmp"));
    std::fs::write(&tmp, body.to_string() + "\n")?;
    std::fs::rename(&tmp, dir.join(name))
}

/// `idetea hook pre-tool-use`: lê a entrada do hook (JSON no stdin) e grava a nota. Nunca falha: um hook que falha
/// atrapalharia o agente. Sem `IDETEA_TERMINAL` (fora da IDE), não faz nada.
pub fn run_hook(args: &[String], cwd: &Path) -> i32 {
    if args.first().map(String::as_str) != Some("pre-tool-use") {
        return 0;
    }
    let Ok(value) = std::env::var(crate::tab_hooks::ENV) else { return 0 };
    let mut input = String::new();
    let _ = std::io::Read::read_to_string(&mut std::io::Read::take(std::io::stdin(), MAX_INPUT), &mut input);
    let Ok(v) = serde_json::from_str::<Value>(&input) else { return 0 };
    let root = std::env::var_os(crate::tab_hooks::ROOT_ENV).map(PathBuf::from).filter(|r| r.is_dir()).unwrap_or_else(|| {
        let cwd = v.get("cwd").and_then(Value::as_str).map_or_else(|| cwd.to_path_buf(), PathBuf::from);
        project_root(&cwd)
    });
    if let Some((id, command, description)) = from_input(&v) {
        let _ = write(&root, &value, &id, &command, description.as_deref());
    }
    0
}

/// O id, o comando e a descrição de uma chamada à ferramenta Bash.
fn from_input(v: &Value) -> Option<(String, String, Option<String>)> {
    if v.get("tool_name").and_then(Value::as_str) != Some("Bash") {
        return None;
    }
    let input = v.get("tool_input")?;
    let command = input.get("command").and_then(Value::as_str)?.to_string();
    let description = input.get("description").and_then(Value::as_str).map(str::to_string);
    let id = v
        .get("tool_use_id")
        .and_then(Value::as_str)
        .and_then(safe_id)
        .map_or_else(|| format!("{}-{}", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis()), str::to_string);
    Some((id, command, description))
}

fn project_root(cwd: &Path) -> PathBuf {
    cwd.ancestors().find(|d| d.join(".idetea").is_dir() || d.join(".git").exists()).unwrap_or(cwd).to_path_buf()
}

/// As notas na pasta (as que não dá para ler são ignoradas).
pub fn read(root: &Path) -> Vec<Note> {
    let Ok(entries) = std::fs::read_dir(dir(root)) else { return Vec::new() };
    let mut out = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(stem) = path.file_name().and_then(|n| n.to_str()).and_then(|n| n.strip_suffix(".json")) else { continue };
        if stem.starts_with('.') {
            continue;
        }
        // `<pid>-<id do terminal>-<id da chamada>`
        let mut parts = stem.splitn(3, '-');
        let (Some(pid), Some(term)) = (parts.next(), parts.next()) else { continue };
        let value = format!("{pid}-{term}");
        if crate::tab_hooks::owner_and_id(&value).is_none() {
            continue;
        }
        if entry.metadata().is_ok_and(|m| m.len() > MAX_COMMAND as u64 * 2) {
            continue;
        }
        let Some(v) = std::fs::read_to_string(&path).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) else { continue };
        let Some(command) = v.get("command").and_then(Value::as_str).filter(|c| !c.trim().is_empty()) else { continue };
        let at = v.get("at_ms").and_then(Value::as_u64).map_or(UNIX_EPOCH, |ms| UNIX_EPOCH + Duration::from_millis(ms));
        let description = v.get("description").and_then(Value::as_str).map(str::to_string);
        out.push(Note { path, value, command: command.to_string(), description, at });
    }
    out.sort_by_key(|n| (n.at, n.path.clone()));
    out
}

/// O comando entre aspas simples, como um shell o escreveria (`'it'"'"'s'`).
fn single_quoted(command: &str) -> String {
    format!("'{}'", command.replace('\'', r#"'"'"'"#))
}

/// A linha de comando de um processo traz `command`: ele mesmo, ou entre aspas simples (o `eval '…'` do Claude Code).
pub fn in_cmdline(cmdline: &str, command: &str) -> bool {
    let command = command.trim();
    !command.is_empty() && (cmdline.contains(command) || cmdline.contains(&single_quoted(command)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("idetea-tab-commands-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        root
    }

    #[test]
    fn a_note_round_trips() {
        let root = temp("round");
        write(&root, "42-7", "toolu_01ABC", "cargo test -p x", Some("  Run the tests  ")).unwrap();
        let notes = read(&root);
        assert_eq!(notes.len(), 1);
        assert_eq!(notes[0].value, "42-7");
        assert_eq!(notes[0].command, "cargo test -p x");
        assert_eq!(notes[0].description.as_deref(), Some("Run the tests"));
        assert!(notes[0].at > UNIX_EPOCH);
        assert!(crate::tab_hooks::dir(&root).join(".gitignore").exists());
        // As notas não atrapalham os sinais das abas, na pasta de cima.
        assert!(crate::tab_hooks::take(&root, 42).is_empty());
        assert_eq!(read(&root).len(), 1);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn bad_values_and_ids_are_ignored() {
        let root = temp("bad");
        for (value, id) in [("../x", "a"), ("1-2", "../a"), ("1-2", "a/b"), ("1-2", ""), ("x-1", "a")] {
            write(&root, value, id, "ls", None).unwrap();
        }
        write(&root, "1-2", "a", "   ", None).unwrap();
        assert!(!dir(&root).exists(), "nada foi gravado");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn only_bash_calls_become_notes() {
        let v: Value = serde_json::json!({
            "hook_event_name": "PreToolUse", "tool_name": "Bash", "tool_use_id": "toolu_1",
            "tool_input": {"command": "npm run dev", "description": "Start the dev server"}
        });
        assert_eq!(from_input(&v), Some(("toolu_1".into(), "npm run dev".into(), Some("Start the dev server".into()))));
        let edit = serde_json::json!({"tool_name": "Edit", "tool_input": {"file_path": "a"}});
        assert_eq!(from_input(&edit), None);
        // Sem id (ou um id estranho), um nome próprio; sem descrição, só o comando.
        let bare = serde_json::json!({"tool_name": "Bash", "tool_use_id": "a/b", "tool_input": {"command": "ls"}});
        let (id, command, description) = from_input(&bare).unwrap();
        assert!(safe_id(&id).is_some());
        assert_eq!((command.as_str(), description), ("ls", None));
    }

    #[test]
    fn the_command_is_found_in_the_shell_line() {
        let wrapper = |cmd: &str| format!("/usr/bin/zsh -c source snap.sh && eval {} && pwd -P >| /tmp/cwd", single_quoted(cmd));
        assert!(in_cmdline(&wrapper("cargo test"), "cargo test"));
        let quoted = r#"printf '%s\n' "it's" | grep -c x"#;
        assert!(in_cmdline(&wrapper(quoted), quoted));
        assert!(in_cmdline("bash -lc npm run dev", "npm run dev"), "um agente que passa o comando direto");
        assert!(!in_cmdline(&wrapper("cargo build"), "cargo test"));
        assert!(!in_cmdline("zsh", "  "));
    }
}
