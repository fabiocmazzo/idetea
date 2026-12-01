//! Os agentes de código que a IDE conhece (RFC 0016): o lançador os procura no PATH, e o `Ctrl+L` sabe que eles
//! aceitam colagem entre marcadores (*bracketed paste*).

/// O binário (que é também o comando) e o nome mostrado.
pub const KNOWN: &[(&str, &str)] = &[
    ("claude", "Claude Code"),
    ("codex", "Codex"),
    ("gemini", "Gemini CLI"),
    ("opencode", "OpenCode"),
    ("aider", "Aider"),
    ("cursor-agent", "Cursor Agent"),
];

/// O comando abre um agente conhecido (pela primeira palavra, sem a pasta e sem `.exe`).
pub fn is_known(command: &str) -> bool {
    let first = command.split_whitespace().next().unwrap_or_default();
    // As duas barras: o comando pode ser de Windows num config lido em outro sistema.
    let file = first.rsplit(['/', '\\']).next().unwrap_or_default();
    let bin = file.strip_suffix(".exe").or_else(|| file.strip_suffix(".EXE")).unwrap_or(file);
    KNOWN.iter().any(|(b, _)| *b == bin)
}

/// O binário de um comando (a primeira palavra, sem a pasta e sem `.exe`).
fn binary(command: &str) -> &str {
    let first = command.split_whitespace().next().unwrap_or_default();
    let file = first.rsplit(['/', '\\']).next().unwrap_or_default();
    file.strip_suffix(".exe").or_else(|| file.strip_suffix(".EXE")).unwrap_or(file)
}

/// O comando já diz qual conversa abrir (ou roda sem conversa): a IDE não põe outra.
fn picks_conversation(command: &str) -> bool {
    command.split_whitespace().skip(1).any(|w| {
        matches!(w, "-r" | "-c" | "-p" | "--resume" | "--continue" | "--print" | "--session-id" | "resume")
            || w.starts_with("--resume=")
            || w.starts_with("--session-id=")
    })
}

/// Abre o agente numa conversa com id escolhido pela IDE, para depois retomar exatamente ela (RFC 0024, M2). Só o
/// Claude Code aceita isso (`--session-id <uuid>`); para os outros, `None` e o comando fica como está.
pub fn with_new_session(command: &str) -> Option<(String, String)> {
    if binary(command) != "claude" || picks_conversation(command) {
        return None;
    }
    let id = uuid::Uuid::new_v4().to_string();
    Some((format!("{} --session-id {id}", command.trim()), id))
}

/// Quem já recebeu a mensagem inicial num projeto (RFC 0030): o binário de um agente conhecido (`claude`), senão o
/// nome do lançador. Dois lançadores do Claude contam como um só.
pub fn intro_key(name: &str, command: &str) -> String {
    let bin = binary(command);
    if KNOWN.iter().any(|(b, _)| *b == bin) { bin.to_string() } else { name.trim().to_string() }
}

/// Um argumento só para o shell que roda o comando do agente: entre aspas simples no `sh`; no `cmd.exe` do Windows,
/// entre aspas duplas, sem `"` e `%` dentro (que o `cmd` interpretaria) e sem quebras de linha.
pub fn shell_word(text: &str) -> String {
    if cfg!(windows) {
        let clean: String = text.chars().map(|c| match c {
            '"' => '\'',
            '%' | '\n' | '\r' => ' ',
            c => c,
        }).collect();
        format!("\"{clean}\"")
    } else {
        format!("'{}'", text.replace('\'', r"'\''"))
    }
}

/// O comando que abre o agente já com a mensagem inicial (RFC 0030). `prompt`: o de um lançador próprio, com `{}`
/// no lugar da mensagem; senão, o jeito de cada agente conhecido. `None`: não dá por argumento (o Aider, um
/// lançador sem `prompt`, um comando que já escolhe a conversa ou roda sem ela); aí a mensagem é colada.
pub fn with_message(command: &str, text: &str, prompt: Option<&str>) -> Option<String> {
    if let Some(template) = prompt.filter(|p| p.contains("{}")) {
        return Some(template.trim().replace("{}", &shell_word(text)));
    }
    // O `--session-id` que a IDE põe abre uma conversa nova: a mensagem vai. Retomar ou rodar sem conversa, não.
    let resumes = command.split_whitespace().skip(1).any(|w| {
        matches!(w, "-r" | "-c" | "-p" | "--resume" | "--continue" | "--print" | "resume") || w.starts_with("--resume=")
    });
    if resumes {
        return None;
    }
    let command = command.trim();
    let word = shell_word(text);
    match binary(command) {
        "claude" | "codex" | "cursor-agent" => Some(format!("{command} {word}")),
        "opencode" => Some(format!("{command} --prompt {word}")),
        "gemini" => Some(format!("{command} -i {word}")),
        _ => None,
    }
}

/// O comando que retoma a conversa de um agente aberto pelo lançador `name` com `command`: o `resume` desse
/// lançador, se houver; senão, o que a IDE sabe de Claude Code e Codex ([`resume_command`]). O lançador é achado
/// pelo nome e pelo comando juntos (dois lançadores podem ter o mesmo comando); sem um com esse nome, pelo comando.
pub fn resume_with(
    name: &str,
    command: &str,
    session: Option<&str>,
    launchers: &std::collections::BTreeMap<String, crate::config::Launcher>,
) -> Option<String> {
    let same = |l: &crate::config::Launcher| l.command().trim() == command.trim();
    let launcher = match launchers.get(name).filter(|l| same(l)) {
        Some(l) => Some(l),
        None if launchers.contains_key(name) => None,
        None => launchers.values().find(|l| same(l)),
    };
    launcher.and_then(|l| l.resume()).map(str::to_string).or_else(|| resume_command(command, session))
}

/// O comando que retoma a conversa de um agente aberto com `command` (na mesma pasta). `session`: o id que a IDE
/// escolheu, quando escolheu. `None`: o agente não tem como retomar; abre uma conversa nova.
pub fn resume_command(command: &str, session: Option<&str>) -> Option<String> {
    let command = command.trim();
    match binary(command) {
        "claude" => {
            // Tira o `--session-id <id>` que a IDE pôs: o `--resume` é que diz a conversa.
            let mut words: Vec<&str> = Vec::new();
            let mut skip = false;
            for w in command.split_whitespace() {
                if skip {
                    skip = false;
                    continue;
                }
                if w == "--session-id" {
                    skip = true;
                    continue;
                }
                if w.starts_with("--session-id=") {
                    continue;
                }
                words.push(w);
            }
            let rest = words[1..].join(" ");
            let first = words[0];
            let how = match session {
                Some(id) => format!("--resume {id}"),
                // Sem id: a conversa mais recente nesta pasta.
                None => "--continue".to_string(),
            };
            Some(if rest.is_empty() { format!("{first} {how}") } else { format!("{first} {how} {rest}") })
        }
        // O `codex resume --last` pega a conversa mais recente desta pasta (filtra pela pasta).
        "codex" => {
            let first = command.split_whitespace().next().unwrap_or("codex");
            Some(format!("{first} resume --last"))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_launcher_resume_wins_over_the_built_in_one() {
        let text = r#"
            "Aider" = "aider"
            "Meu" = { command = "meu-agente --rapido", resume = "meu-agente --continue" }
            "Claude" = { command = "claude --model opus", resume = "  " }
        "#;
        let launchers: std::collections::BTreeMap<String, crate::config::Launcher> = toml::from_str(text).unwrap();
        assert_eq!(resume_with("Meu", " meu-agente --rapido ", None, &launchers).as_deref(), Some("meu-agente --continue"));
        assert_eq!(resume_with("Aider", "aider", None, &launchers), None, "sem resume: conversa nova");
        // `resume` vazio não conta: vale o que a IDE sabe do Claude.
        assert_eq!(resume_with("Claude", "claude --model opus", None, &launchers).as_deref(), Some("claude --continue --model opus"));
        // Uma aba numa worktree tem outro título: acha pelo comando.
        assert_eq!(resume_with("Meu · fix/x", "meu-agente --rapido", None, &launchers).as_deref(), Some("meu-agente --continue"));
    }

    #[test]
    fn two_launchers_with_the_same_command_are_told_apart_by_name() {
        let text = r#"
            "Agente" = { command = "agente", resume = "agente --continue" }
            "Sem resume" = "agente"
        "#;
        let launchers: std::collections::BTreeMap<String, crate::config::Launcher> = toml::from_str(text).unwrap();
        assert_eq!(resume_with("Agente", "agente", None, &launchers).as_deref(), Some("agente --continue"));
        assert_eq!(resume_with("Sem resume", "agente", None, &launchers), None, "o do nome, não o primeiro com o comando");
        let bad: Result<std::collections::BTreeMap<String, crate::config::Launcher>, _> =
            toml::from_str(r#""X" = { command = "x", resmue = "x -c" }"#);
        assert!(bad.is_err(), "campo com erro de digitação é recusado");
    }

    use super::*;

    #[test]
    fn the_first_message_goes_as_each_agent_takes_it() {
        let msg = "Use o painel; it's fine";
        let q = shell_word(msg);
        if !cfg!(windows) {
            assert_eq!(q, r"'Use o painel; it'\''s fine'");
        }
        assert_eq!(with_message("claude --session-id 1", msg, None), Some(format!("claude --session-id 1 {q}")));
        assert_eq!(with_message("/usr/bin/codex", msg, None), Some(format!("/usr/bin/codex {q}")));
        assert_eq!(with_message("opencode", msg, None), Some(format!("opencode --prompt {q}")));
        assert_eq!(with_message("gemini", msg, None), Some(format!("gemini -i {q}")));
        assert_eq!(with_message("aider", msg, None), None, "o --message do Aider roda uma vez e sai");
        assert_eq!(with_message("meu-agente", msg, None), None);
        assert_eq!(with_message("claude --continue", msg, None), None, "já escolhe a conversa");
        assert_eq!(with_message("claude -p", msg, None), None, "roda sem conversa");
        assert_eq!(with_message("meu-agente", msg, Some("meu-agente --ask {}")), Some(format!("meu-agente --ask {q}")));
        assert_eq!(with_message("meu-agente", msg, Some("meu-agente --ask")), None, "sem {{}} não serve");
        assert_eq!(intro_key("Claude (Opus)", "claude --model opus"), "claude");
        assert_eq!(intro_key(" Meu ", "meu-agente"), "Meu");
    }

    #[test]
    fn claude_gets_a_session_id_and_resumes_it() {
        let (cmd, id) = with_new_session("claude --model opus").unwrap();
        assert_eq!(cmd, format!("claude --model opus --session-id {id}"));
        assert_eq!(uuid::Uuid::parse_str(&id).map(|u| u.get_version_num()), Ok(4));
        assert_eq!(resume_command(&cmd, Some(&id)).unwrap(), format!("claude --resume {id} --model opus"));
        assert_eq!(resume_command("claude", None).unwrap(), "claude --continue");
        assert_eq!(resume_command("/usr/bin/claude --session-id=abc", Some("abc")).unwrap(), "/usr/bin/claude --resume abc");
    }

    #[test]
    fn only_claude_without_a_chosen_conversation_gets_an_id() {
        assert!(with_new_session("codex").is_none());
        assert!(with_new_session("claude --resume x").is_none());
        assert!(with_new_session("claude -c").is_none());
        assert!(with_new_session("my-agent claude").is_none());
    }

    #[test]
    fn codex_resumes_the_last_one_here_and_others_cannot() {
        assert_eq!(resume_command("codex --model o3", None).unwrap(), "codex resume --last");
        assert_eq!(resume_command("gemini", None), None);
        assert_eq!(resume_command("aider --yes", None), None);
    }

    #[test]
    fn known_by_the_first_word() {
        assert!(is_known("claude --model opus"));
        assert!(is_known("/usr/local/bin/codex"));
        assert!(is_known(r"C:\Tools\gemini.exe -m x"));
        assert!(!is_known("my-agent claude"));
        assert!(!is_known(""));
    }
}
