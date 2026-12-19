//! `idetea db …`: o lado do agente. Grava o pedido, espera a IDE e imprime a resposta.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::{Map, Value, json};

use super::{Answer, FORMAT, INVALID, POLL, REFUSED, SILENCE};
use crate::connection::{Connection, Kind};

const EXIT_FAILED: i32 = 1;
const EXIT_INVALID: i32 = 2;
const EXIT_NOT_OPEN: i32 = 3;
const EXIT_TIMEOUT: i32 = 4;
const EXIT_REFUSED: i32 = 5;
const EXIT_LOST: i32 = 6;

const LIMIT: usize = 200;
pub const MAX_LIMIT: usize = 10_000;
const MAX_TIME: u64 = 60;
/// Quanto esperar a IDE pegar o pedido.
const TAKE: Duration = Duration::from_secs(5);

#[derive(Debug, PartialEq)]
struct Args {
    /// Os campos próprios do pedido.
    ask: Map<String, Value>,
    source: Option<String>,
    reason: Option<String>,
    timeout: Duration,
}

/// O que há de errado nos argumentos, já escrito.
type Bad = String;

fn bad(arg: &str) -> Bad {
    fl!("db-bad-arg", arg = arg.to_string())
}

fn parse(args: &[String], cwd: &Path) -> Result<Args, Bad> {
    let mut free: Vec<&str> = Vec::new();
    let mut given: Map<String, Value> = Map::new();
    let mut write = false;
    let mut it = args.iter();
    let Some(op) = it.next().map(String::as_str) else { return Err(String::new()) };
    let (max, flags): (usize, &[&str]) = match op {
        "list" => (0, &[]),
        "schema" => (2, &[]),
        "query" => (2, &["--format", "--limit", "--max-time", "--write"]),
        "add" => (1, &["--kind", "--host", "--port", "--database", "--user", "--tls", "--ca", "--password-env", "--path", "--url"]),
        "-h" | "--help" => return Err(String::new()),
        other => return Err(bad(other)),
    };
    let mut only_free = false;
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--" if !only_free => only_free = true,
            "-h" | "--help" if !only_free => return Err(String::new()),
            // Um comentário de SQL também começa com dois traços, mas tem um espaço ou uma quebra.
            flag if !only_free && flag.starts_with("--") && !flag.contains(char::is_whitespace) => {
                if !flags.contains(&flag) && !["--source", "--reason", "--timeout"].contains(&flag) {
                    return Err(bad(flag));
                }
                if flag == "--write" {
                    write = true;
                    continue;
                }
                let value = it.next().ok_or_else(|| bad(flag))?;
                given.insert(flag.trim_start_matches('-').replace('-', "_"), value.as_str().into());
            }
            word => free.push(word),
        }
    }
    if let Some(extra) = free.get(max) {
        return Err(bad(extra));
    }
    let mut take = |key: &str| given.remove(key).and_then(|v| v.as_str().map(str::to_string));
    let number = |key: &str, text: Option<String>, default: u64, max: u64| -> Result<u64, Bad> {
        let Some(text) = text else { return Ok(default) };
        text.parse().ok().filter(|n| (1..=max).contains(n)).ok_or_else(|| bad(&format!("--{key} {text} (1–{max})")))
    };
    let timeout = Duration::from_secs(number("timeout", take("timeout"), 600, 86_400)?);
    let (source, reason) = (take("source"), take("reason"));
    let name = free.first().map(|s| s.to_string());
    let need = |v: Option<String>, what: &str| v.filter(|s| !s.trim().is_empty()).ok_or_else(|| fl!("db-missing", what = what.to_string()));
    let ask = match op {
        "list" => json!({ "op": "list" }),
        "schema" => json!({ "op": "schema", "connection": need(name, "<connection>")?, "table": free.get(1) }),
        "query" => {
            let output = take("format").unwrap_or_else(|| "jsonl".into());
            if !["jsonl", "csv", "tsv"].contains(&output.as_str()) {
                return Err(bad(&format!("--format {output}")));
            }
            let limit = number("limit", take("limit"), LIMIT as u64, MAX_LIMIT as u64)?;
            let max_time = number("max-time", take("max_time"), MAX_TIME, 3600)?;
            let connection = need(name, "<connection>")?;
            let sql = need(free.get(1).map(|s| s.to_string()), "<sql>")?;
            json!({ "op": "query", "connection": connection, "sql": sql, "write": write, "limit": limit, "output": output, "max_time": max_time })
        }
        _ => {
            let connection = connection(&mut take, cwd)?;
            json!({ "op": "add", "name": need(name, "<name>")?, "connection": connection })
        }
    };
    let Value::Object(ask) = ask else { return Err(String::new()) };
    Ok(Args { ask, source, reason, timeout })
}

/// A conexão proposta. Nenhuma opção leva a senha: quem a digita é a pessoa.
fn connection(take: &mut impl FnMut(&str) -> Option<String>, cwd: &Path) -> Result<Value, Bad> {
    let mut c = match take("url") {
        Some(url) => {
            let (c, password) = Connection::from_url(&url).ok_or_else(|| fl!("database-bad-url"))?;
            if password.is_some() {
                return Err(fl!("db-url-password"));
            }
            c
        }
        None => Connection { host: "localhost".into(), tls: crate::connection::Tls::Off, ..Connection::default() },
    };
    let path = take("path");
    match take("kind").as_deref() {
        Some("postgres" | "postgresql") => c.kind = Kind::Postgres,
        Some("mysql" | "mariadb") => c.kind = Kind::Mysql,
        Some("sqlite") => c.kind = Kind::Sqlite,
        Some(other) => return Err(bad(&format!("--kind {other}"))),
        None if path.is_some() => c.kind = Kind::Sqlite,
        None => {}
    }
    let absolute = |p: &str| cwd.join(p).to_string_lossy().into_owned();
    if let Some(p) = path {
        c.path = p;
    }
    if c.kind == Kind::Sqlite {
        if c.path.is_empty() {
            return Err(fl!("db-missing", what = "--path"));
        }
        return Ok(json!({ "kind": "sqlite", "path": absolute(&c.path) }));
    }
    if let Some(h) = take("host") {
        c.tls = if crate::connection::is_local(&h) { crate::connection::Tls::Off } else { crate::connection::Tls::Verify };
        c.host = h;
    }
    if let Some(p) = take("port") {
        c.port = Some(p.parse().ok().filter(|p| *p > 0).ok_or_else(|| bad(&format!("--port {p}")))?);
    }
    c.database = take("database").unwrap_or(c.database);
    c.user = take("user").unwrap_or(c.user);
    let tls = match take("tls") {
        Some(t) if ["verify", "unverified", "off"].contains(&t.as_str()) => t,
        Some(t) => return Err(bad(&format!("--tls {t}"))),
        None => c.tls.id().into(),
    };
    let ca = take("ca").map_or(c.ca, |p| absolute(&p));
    let env = take("password_env");
    let password = if env.is_some() { "env" } else { "keychain" };
    Ok(json!({
        "kind": c.kind.id(), "host": c.host, "port": c.port, "database": c.database, "user": c.user, "tls": tls, "ca": ca,
        "password": password, "password_env": env.unwrap_or_default(),
    }))
}

/// A raiz do projeto: a pasta (desta ou de cima) que já tem `.idetea/`, senão a de cima com `.git`, senão esta.
fn project_root(cwd: &Path) -> PathBuf {
    let up = |name: &str| cwd.ancestors().find(|d| d.join(name).exists());
    up(".idetea").or_else(|| up(".git")).unwrap_or(cwd).to_path_buf()
}

/// A IDE da aba onde o agente roda, se ela tem este projeto aberto (as variáveis são da extensão do terminal).
fn origin_ide(root: &Path) -> Option<u32> {
    let pid = std::env::var("IDETEA_TERMINAL").ok()?.split_once('-')?.0.parse().ok()?;
    let theirs = PathBuf::from(std::env::var_os("IDETEA_ROOT")?).canonicalize().ok()?;
    (pid > 0 && theirs == root.canonicalize().ok()?).then_some(pid)
}

fn publish(root: &Path, id: &str, a: &Args) -> std::io::Result<()> {
    let dir = super::dir(root);
    std::fs::create_dir_all(&dir)?;
    let ignore = dir.join(".gitignore");
    if !ignore.exists() {
        std::fs::write(ignore, "*\n")?;
    }
    let mut v = json!({ "format": FORMAT, "version": 1, "ide": origin_ide(root), "pid": std::process::id(), "source": a.source, "reason": a.reason });
    if a.source.is_none() {
        v["source"] = "agent".into();
    }
    for (key, value) in &a.ask {
        v[key] = value.clone();
    }
    super::write_whole(&super::request_path(root, id), &v.to_string())
}

/// Espera a resposta, dando sinal de vida. `Err`: o código de saída, com a explicação.
fn wait(root: &Path, id: &str, timeout: Duration, take: Duration) -> Result<Answer, (i32, String)> {
    let start = Instant::now();
    let (mut taken, mut signal, mut told) = (None, start, false);
    loop {
        std::thread::sleep(POLL);
        if let Ok(text) = std::fs::read_to_string(super::answer_path(root, id)) {
            return serde_json::from_str(&text).map_err(|e| (EXIT_LOST, e.to_string()));
        }
        super::touch(&super::request_path(root, id));
        let now = super::modified(&super::taken_path(root, id));
        if now != taken {
            (taken, signal) = (now, Instant::now());
        }
        if start.elapsed() >= timeout {
            return Err((EXIT_TIMEOUT, fl!("db-timeout")));
        }
        if taken.is_none() && start.elapsed() >= take {
            return Err((EXIT_NOT_OPEN, fl!("db-no-ide", root = root.display().to_string())));
        }
        if taken.is_some() && signal.elapsed() >= SILENCE {
            return Err((EXIT_LOST, fl!("db-lost")));
        }
        if taken.is_some() && !told && start.elapsed() >= Duration::from_secs(2) {
            told = true;
            eprintln!("{}", fl!("db-waiting"));
        }
    }
}

/// Imprime a resposta: as linhas na saída, o resto no erro.
fn show(a: &Answer, out: &mut impl Write, err: &mut impl Write) -> i32 {
    if let Some(code) = &a.code {
        let _ = writeln!(err, "{}", a.error);
        return match code.as_str() {
            REFUSED => EXIT_REFUSED,
            INVALID => EXIT_INVALID,
            _ => EXIT_FAILED,
        };
    }
    let _ = out.write_all(a.text.as_bytes()).and_then(|()| out.flush());
    if let (Some(n), None) = (a.affected, a.rows) {
        let _ = writeln!(err, "{}", fl!("database-affected", count = n));
    }
    if a.more {
        let _ = writeln!(err, "{}", fl!("db-more", count = a.rows.unwrap_or_default()));
    }
    if a.cut > 0 {
        let _ = writeln!(err, "{}", fl!("database-cut", count = a.cut));
    }
    0
}

pub fn run(args: &[String], cwd: &Path) -> i32 {
    let mut a = match parse(args, cwd) {
        Ok(a) => a,
        Err(e) if e.is_empty() => {
            println!("{}", fl!("db-usage"));
            return if args.is_empty() { EXIT_INVALID } else { 0 };
        }
        Err(e) => {
            eprintln!("{e}\n\n{}", fl!("db-usage"));
            return EXIT_INVALID;
        }
    };
    if a.ask.get("sql").is_some_and(|s| s == "-") {
        let mut sql = String::new();
        if let Err(e) = std::io::stdin().read_to_string(&mut sql) {
            eprintln!("{e}");
            return EXIT_INVALID;
        }
        a.ask.insert("sql".into(), sql.into());
    }
    let root = project_root(cwd);
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    let id = format!("{nanos:x}-{}", std::process::id());
    if let Err(e) = publish(&root, &id, &a) {
        eprintln!("{}: {e}", super::dir(&root).display());
        return EXIT_INVALID;
    }
    let result = wait(&root, &id, a.timeout, TAKE);
    // A resposta tem dados do banco: sai do disco antes de qualquer outra coisa. O pedido, por último.
    for path in [super::answer_path(&root, &id), super::taken_path(&root, &id), super::request_path(&root, &id)] {
        let _ = std::fs::remove_file(path);
    }
    match result {
        Ok(answer) => show(&answer, &mut std::io::stdout(), &mut std::io::stderr()),
        Err((code, why)) => {
            eprintln!("{why}");
            code
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask(args: &[&str]) -> Result<Value, Bad> {
        let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        parse(&args, Path::new("/p")).map(|a| a.ask.into())
    }

    #[test]
    fn arguments() {
        assert_eq!(ask(&["list"]).unwrap(), json!({ "op": "list" }));
        let q = ask(&["query", "dev", "-- nota\nselect 1", "--limit", "5", "--format", "csv"]).unwrap();
        assert_eq!((&q["sql"], &q["limit"], &q["output"], &q["write"]), (&json!("-- nota\nselect 1"), &json!(5), &json!("csv"), &json!(false)));
        assert_eq!(ask(&["query", "dev", "delete from x", "--write"]).unwrap()["write"], true);
        assert_eq!(ask(&["schema", "dev", "loja"]).unwrap()["table"], "loja");
        for wrong in [
            &["query", "dev"][..],
            &["query", "dev", "select 1", "--limit", "0"],
            &["query", "dev", "select 1", "--limit", "999999"],
            &["query", "dev", "select 1", "--format", "xml"],
            &["list", "--write"],
            &["list", "x"],
            &["nada"],
            &["add"],
            &["add", "x", "--kind", "oracle"],
            &["add", "x", "--kind", "sqlite"],
            &["add", "x", "--password", "segredo"],
        ] {
            assert!(ask(wrong).is_err_and(|e| !e.is_empty()), "{wrong:?}");
        }
    }

    #[test]
    fn a_proposed_connection_has_no_password() {
        let e = ask(&["add", "x", "--url", "postgres://ana:segredo@db.com/loja"]).unwrap_err();
        assert!(!e.contains("segredo"));
        let v = ask(&["add", "x", "--url", "postgres://ana@db.com/loja", "--port", "6000"]).unwrap();
        let c = &v["connection"];
        assert_eq!((&c["host"], &c["port"], &c["tls"], &c["user"]), (&json!("db.com"), &json!(6000), &json!("verify"), &json!("ana")));
        let v = ask(&["add", "x", "--path", "dados/x.db"]).unwrap();
        assert_eq!(v["connection"], json!({ "kind": "sqlite", "path": Path::new("/p").join("dados/x.db") }));
        assert_eq!(ask(&["add", "x", "--user", "a"]).unwrap()["connection"]["tls"], "off");
    }

    #[test]
    fn exits_and_messages() {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let a = Answer { text: "{\"n\":1}\n".into(), rows: Some(1), more: true, ..Answer::default() };
        assert_eq!(show(&a, &mut out, &mut err), 0);
        assert_eq!(String::from_utf8(out).unwrap(), "{\"n\":1}\n", "a saída só tem os dados");
        assert!(String::from_utf8(err).unwrap().contains("--limit"));
        assert_eq!(show(&Answer::error(REFUSED, ""), &mut Vec::new(), &mut Vec::new()), EXIT_REFUSED);
        assert_eq!(show(&Answer::error("failed", ""), &mut Vec::new(), &mut Vec::new()), EXIT_FAILED);
    }

    #[test]
    fn nobody_answers() {
        let root = std::env::temp_dir().join(format!("idetea-db-cli-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let a = Args { ask: Map::new(), source: None, reason: None, timeout: Duration::from_secs(1) };
        publish(&root, "x", &a).unwrap();
        let short = Duration::from_millis(500);
        assert_eq!(wait(&root, "x", Duration::from_secs(9), short).unwrap_err().0, EXIT_NOT_OPEN);
        std::fs::write(super::super::taken_path(&root, "x"), "").unwrap();
        assert_eq!(wait(&root, "x", short, short).unwrap_err().0, EXIT_TIMEOUT);
        super::super::answer(&root, "x", &Answer::text("oi"));
        assert_eq!(wait(&root, "x", short, short).unwrap().text, "oi");
    }
}
