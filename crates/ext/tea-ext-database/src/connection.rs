//! As conexões configuradas, em `connections.toml`, na pasta de configuração do usuário.
//!
//! Só ali, e nunca no config do projeto: um repositório clonado não pode apontar uma conexão sua para outro servidor.
//! A senha não passa por este arquivo (ver [`crate::secret`]).

use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use toml_edit::{DocumentMut, Item, Table, value};

use crate::secret::Secret;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Sqlite,
    #[default]
    Postgres,
    /// MySQL e MariaDB.
    Mysql,
}

impl Kind {
    pub const ALL: [Kind; 3] = [Kind::Postgres, Kind::Mysql, Kind::Sqlite];

    pub fn id(self) -> &'static str {
        match self {
            Kind::Sqlite => "sqlite",
            Kind::Postgres => "postgres",
            Kind::Mysql => "mysql",
        }
    }

    pub fn port(self) -> u16 {
        if self == Kind::Mysql { 3306 } else { 5432 }
    }
}

impl std::fmt::Display for Kind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Kind::Sqlite => "SQLite",
            Kind::Postgres => "PostgreSQL",
            Kind::Mysql => "MySQL / MariaDB",
        })
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tls {
    #[default]
    Verify,
    Unverified,
    Off,
}

impl Tls {
    pub fn id(self) -> &'static str {
        match self {
            Tls::Verify => "verify",
            Tls::Unverified => "unverified",
            Tls::Off => "off",
        }
    }
}

/// De onde vem a senha.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PasswordFrom {
    #[default]
    Keychain,
    Env,
    Ask,
}

impl PasswordFrom {
    fn id(self) -> &'static str {
        match self {
            PasswordFrom::Keychain => "keychain",
            PasswordFrom::Env => "env",
            PasswordFrom::Ask => "ask",
        }
    }
}

/// O que os agentes podem fazer numa conexão. Só a pessoa muda.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Access {
    /// Nem sabem dela.
    Off,
    /// Cada consulta espera a aprovação.
    #[default]
    Ask,
    /// Leem sem perguntar. Só vale com a conexão em somente leitura.
    Read,
}

impl Access {
    pub fn id(self) -> &'static str {
        match self {
            Access::Off => "off",
            Access::Ask => "ask",
            Access::Read => "read",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Connection {
    /// O nome da tabela no arquivo.
    #[serde(skip)]
    pub name: String,
    pub kind: Kind,
    /// O arquivo, no SQLite.
    pub path: String,
    pub host: String,
    pub port: Option<u16>,
    pub user: String,
    pub database: String,
    pub tls: Tls,
    /// Certificados em que confiar, para um servidor com autoridade própria.
    pub ca: String,
    pub password: PasswordFrom,
    /// O nome da variável de ambiente, com `password = "env"`.
    pub password_env: String,
    /// Ausente vale como ligado: uma conexão nunca fica aberta para escrita por esquecimento.
    pub read_only: bool,
    pub agents: Access,
}

impl Default for Connection {
    fn default() -> Self {
        Self {
            name: String::new(),
            kind: Kind::default(),
            path: String::new(),
            host: String::new(),
            port: None,
            user: String::new(),
            database: String::new(),
            tls: Tls::default(),
            ca: String::new(),
            password: PasswordFrom::default(),
            password_env: String::new(),
            read_only: true,
            agents: Access::default(),
        }
    }
}

/// O servidor é esta máquina (ou um socket dela)?
pub fn is_local(host: &str) -> bool {
    host == "localhost" || host == "::1" || host.starts_with("127.") || host.starts_with('/')
}

impl Connection {
    pub fn port(&self) -> u16 {
        self.port.unwrap_or(self.kind.port())
    }

    /// De quem é a senha no chaveiro: do usuário naquele servidor, e não do nome da conexão. Assim, mudar o endereço no
    /// arquivo não manda a senha guardada para outro servidor.
    pub fn account(&self) -> String {
        format!("{}://{}@{}:{}", self.kind.id(), self.user, self.host, self.port())
    }

    /// O acesso que vale para os agentes agora.
    pub fn access(&self) -> Access {
        if self.agents == Access::Read && !self.read_only { Access::Ask } else { self.agents }
    }

    /// Onde ela vai dar, em uma linha.
    pub fn target(&self) -> String {
        if self.kind == Kind::Sqlite {
            return self.path.clone();
        }
        let port = self.port.filter(|p| *p != self.kind.port()).map(|p| format!(":{p}")).unwrap_or_default();
        let database = if self.database.is_empty() { String::new() } else { format!("/{}", self.database) };
        format!("{}@{}{port}{database}", self.user, self.host)
    }

    /// O `connect` do `db-host`.
    pub fn request(&self, password: Option<&Secret>) -> Value {
        if self.kind == Kind::Sqlite {
            return json!({ "id": 1, "op": "connect", "kind": "sqlite", "path": self.path, "read_only": self.read_only });
        }
        let given = |s: &str| (!s.is_empty()).then(|| s.to_string());
        json!({
            "id": 1, "op": "connect", "kind": self.kind.id(), "host": self.host, "port": self.port(), "user": self.user,
            "password": password.map(Secret::reveal), "database": given(&self.database), "tls": self.tls.id(),
            "ca": given(&self.ca), "read_only": self.read_only,
        })
    }

    /// Lê `postgres://usuario:senha@host:porta/banco`, `mysql://…` ou `sqlite:arquivo`. A senha sai à parte.
    pub fn from_url(text: &str) -> Option<(Self, Option<Secret>)> {
        let text = text.trim();
        for prefix in ["sqlite://", "sqlite:"] {
            if let Some(path) = text.strip_prefix(prefix) {
                let path = path.split('?').next().unwrap_or_default().to_string();
                return (!path.is_empty()).then(|| (Self { kind: Kind::Sqlite, path, ..Self::default() }, None));
            }
        }
        let url = url::Url::parse(text).ok()?;
        let kind = match url.scheme() {
            "postgres" | "postgresql" => Kind::Postgres,
            "mysql" | "mariadb" => Kind::Mysql,
            _ => return None,
        };
        let host = url.host_str().filter(|h| !h.is_empty())?.trim_matches(['[', ']']).to_string();
        let mut c = Self {
            kind,
            tls: if is_local(&host) { Tls::Off } else { Tls::Verify },
            host,
            port: url.port().filter(|p| *p != kind.port()),
            user: decode(url.username()),
            database: decode(url.path().trim_start_matches('/')),
            ..Self::default()
        };
        for (key, v) in url.query_pairs() {
            match (key.as_ref(), v.to_lowercase().as_str()) {
                ("sslmode" | "ssl-mode", "disable" | "disabled") => c.tls = Tls::Off,
                // No `psql`, "require" cifra sem conferir quem está do outro lado.
                ("sslmode" | "ssl-mode", "require" | "required") => c.tls = Tls::Unverified,
                ("sslmode" | "ssl-mode", m) if m.starts_with("verify") => c.tls = Tls::Verify,
                ("sslrootcert" | "ssl-ca", _) => c.ca = v.into_owned(),
                _ => {}
            }
        }
        Some((c, url.password().map(|p| Secret::new(decode(p)))))
    }
}

/// Desfaz os `%40` de uma parte da URL.
fn decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = (bytes[i] == b'%').then(|| s.get(i + 1..i + 3)).flatten();
        if let Some(b) = hex.and_then(|h| u8::from_str_radix(h, 16).ok()) {
            out.push(b);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// O `connections.toml`. Cada mudança relê o arquivo e mexe só na conexão dela: comentários, campos que esta versão não
/// conhece e o que outra janela da IDE gravou ficam como estão.
#[derive(Debug, Clone, Default)]
pub struct Store {
    path: PathBuf,
}

const HEADER: &str = "# Conexões de banco de dados da IDE TEA. As senhas não ficam aqui.\n\n";

impl Store {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    /// Ao lado do `config.toml` global.
    pub fn default_path() -> Option<PathBuf> {
        Some(tea_core::config::global_config_path()?.with_file_name("connections.toml"))
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    fn text(&self) -> Result<String, String> {
        match std::fs::read_to_string(&self.path) {
            Ok(t) => Ok(t),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
            Err(e) => Err(e.to_string()),
        }
    }

    pub fn load(&self) -> Result<Vec<Connection>, String> {
        #[derive(Default, Deserialize)]
        #[serde(default)]
        struct File {
            connections: std::collections::BTreeMap<String, Connection>,
        }
        let file: File = toml::from_str(&self.text()?).map_err(|e| e.to_string())?;
        let mut list: Vec<_> = file.connections.into_iter().map(|(name, c)| Connection { name, ..c }).collect();
        list.sort_by_key(|c| c.name.to_lowercase());
        Ok(list)
    }

    fn edit(&self, change: impl FnOnce(&mut Table)) -> Result<(), String> {
        // Salvar roda fora da thread da interface, e apagar, nela: sem esperar a vez, uma mudança desfaria a outra.
        static TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _turn = TURN.lock().unwrap_or_else(|p| p.into_inner());
        // Um arquivo que não dá para ler não é reescrito.
        self.load()?;
        let text = self.text()?;
        let mut doc: DocumentMut = if text.is_empty() { HEADER.parse() } else { text.parse() }.map_err(|e: toml_edit::TomlError| e.to_string())?;
        if doc.get("connections").is_none() {
            let mut t = Table::new();
            t.set_implicit(true);
            doc["connections"] = Item::Table(t);
        }
        change(doc["connections"].as_table_mut().ok_or("[connections]")?);
        self.write(&doc.to_string()).map_err(|e| e.to_string())
    }

    /// Grava num arquivo ao lado e troca, para uma queda no meio não deixar meio arquivo.
    fn write(&self, text: &str) -> std::io::Result<()> {
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        // Um link simbólico (dotfiles) continua sendo um link.
        let path = std::fs::canonicalize(&self.path).unwrap_or_else(|_| self.path.clone());
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create(true).truncate(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let mut file = options.open(&tmp)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        drop(file);
        std::fs::rename(&tmp, &path).inspect_err(|_| drop(std::fs::remove_file(&tmp)))
    }

    /// Grava `c`, no lugar de `old` se ela mudou de nome.
    pub fn save(&self, old: Option<&str>, c: &Connection) -> Result<(), String> {
        self.edit(|all| {
            if let Some(old) = old.filter(|o| *o != c.name)
                && let Some(item) = all.remove(old)
            {
                all.insert(&c.name, item);
            }
            if !all.get(&c.name).is_some_and(Item::is_table) {
                all.insert(&c.name, Item::Table(Table::new()));
            }
            let Some(t) = all[&c.name].as_table_mut() else { return };
            let sqlite = c.kind == Kind::Sqlite;
            let mut set = |key: &str, v: Option<toml_edit::Value>| match v {
                Some(mut v) => {
                    // O comentário na linha faz parte do valor antigo.
                    if let Some(old) = t.get(key).and_then(Item::as_value) {
                        *v.decor_mut() = old.decor().clone();
                    }
                    t[key] = value(v);
                }
                None => drop(t.remove(key)),
            };
            let text = |s: &str, on: bool| (on && !s.is_empty()).then(|| s.into());
            set("kind", Some(c.kind.id().into()));
            set("path", text(&c.path, sqlite));
            set("host", text(&c.host, !sqlite));
            set("port", c.port.filter(|_| !sqlite).map(|p| i64::from(p).into()));
            set("user", text(&c.user, !sqlite));
            set("database", text(&c.database, !sqlite));
            set("tls", text(c.tls.id(), !sqlite));
            set("ca", text(&c.ca, !sqlite && c.tls == Tls::Verify));
            set("password", text(c.password.id(), !sqlite));
            set("password_env", text(&c.password_env, !sqlite && c.password == PasswordFrom::Env));
            set("read_only", Some(c.read_only.into()));
            set("agents", Some(c.agents.id().into()));
        })
    }

    pub fn remove(&self, name: &str) -> Result<(), String> {
        self.edit(|all| drop(all.remove(name)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store(name: &str) -> Store {
        let dir = std::env::temp_dir().join(format!("idetea-conexoes-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        Store::new(dir.join("connections.toml"))
    }

    #[test]
    fn urls_fill_the_form() {
        let (c, p) = Connection::from_url(" postgresql://ana:s%40nha%3A1@db.exemplo.com:6543/loja?sslmode=require ").unwrap();
        assert_eq!((c.kind, c.host.as_str(), c.port, c.user.as_str(), c.database.as_str()), (Kind::Postgres, "db.exemplo.com", Some(6543), "ana", "loja"));
        assert_eq!((c.tls, c.read_only, p.unwrap().reveal()), (Tls::Unverified, true, "s@nha:1"));
        let (c, p) = Connection::from_url("mysql://root@localhost:3306/").unwrap();
        assert_eq!((c.port, c.tls, c.database.as_str(), p.is_none()), (None, Tls::Off, "", true));
        assert_eq!(Connection::from_url("mariadb://a@b/c").unwrap().0.tls, Tls::Verify);
        assert_eq!(Connection::from_url("sqlite:///tmp/a b.db?mode=ro").unwrap().0.path, "/tmp/a b.db");
        for bad in ["", "postgres://", "https://exemplo.com", "loja", "sqlite:"] {
            assert!(Connection::from_url(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn the_file_keeps_what_it_does_not_know() {
        let s = store("guarda");
        assert_eq!(s.load().unwrap(), []);
        let mut c = Connection { name: "dev".into(), host: "localhost".into(), user: "ana".into(), tls: Tls::Off, ..Connection::default() };
        s.save(None, &c).unwrap();
        assert_eq!(s.load().unwrap(), [c.clone()]);
        let text = std::fs::read_to_string(s.path()).unwrap();
        std::fs::write(s.path(), text.replace("user = \"ana\"", "user = \"ana\" # eu\nfuturo = 3") + "\n[connections.outra]\nkind = \"sqlite\"\npath = \"/x\"\n").unwrap();

        c.name = "Dev local".into();
        c.port = Some(5433);
        s.save(Some("dev"), &c).unwrap();
        let text = std::fs::read_to_string(s.path()).unwrap();
        assert!(text.contains("# eu") && text.contains("futuro = 3") && text.contains("port = 5433"), "{text}");
        let names: Vec<_> = s.load().unwrap().into_iter().map(|c| c.name).collect();
        assert_eq!(names, ["Dev local", "outra"]);
        // Sem o campo, somente leitura.
        assert!(s.load().unwrap()[1].read_only);
        s.remove("Dev local").unwrap();
        assert_eq!(s.load().unwrap().len(), 1);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(std::fs::metadata(s.path()).unwrap().permissions().mode() & 0o777, 0o600);
        }
    }

    #[test]
    fn saves_at_the_same_time_do_not_lose_each_other() {
        let s = store("juntas");
        std::thread::scope(|scope| {
            for i in 0..16 {
                let s = &s;
                scope.spawn(move || s.save(None, &Connection { name: format!("c{i}"), ..Connection::default() }).unwrap());
            }
        });
        assert_eq!(s.load().unwrap().len(), 16);
    }

    #[test]
    fn a_broken_file_is_not_overwritten() {
        let s = store("quebrado");
        std::fs::create_dir_all(s.path().parent().unwrap()).unwrap();
        std::fs::write(s.path(), "[connections.dev\n").unwrap();
        assert!(s.load().is_err());
        assert!(s.save(None, &Connection { name: "x".into(), ..Connection::default() }).is_err());
        assert_eq!(std::fs::read_to_string(s.path()).unwrap(), "[connections.dev\n");
    }

    #[test]
    fn the_password_belongs_to_the_server() {
        let a = Connection { name: "a".into(), host: "um".into(), user: "ana".into(), ..Connection::default() };
        let renamed = Connection { name: "b".into(), port: Some(5432), ..a.clone() };
        let moved = Connection { host: "outro".into(), ..a.clone() };
        assert_eq!(a.account(), renamed.account());
        assert_ne!(a.account(), moved.account());
    }
}
