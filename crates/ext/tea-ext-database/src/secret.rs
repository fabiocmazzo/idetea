//! As senhas, no chaveiro do sistema (Secret Service no Linux, Keychain no macOS, Credential Manager no Windows).
//!
//! O chaveiro pode parar para pedir que a pessoa o destranque: tudo aqui roda fora da thread da interface.

use crate::client::Problem;
use crate::connection::{Connection, Kind, PasswordFrom};

const SERVICE: &str = "idetea";

/// Uma senha, que não aparece em `{:?}`: as mensagens das extensões podem ir para um log.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Secret(String);

impl Secret {
    pub fn new(s: impl Into<String>) -> Self {
        Self(s.into())
    }

    pub fn reveal(&self) -> &str {
        &self.0
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(if self.0.is_empty() { "Secret(vazia)" } else { "Secret(…)" })
    }
}

fn entry(account: &str) -> Result<keyring::Entry, Problem> {
    if let Err(e) = keyring::Entry::store_status() {
        return Err(Problem::Keychain(e.to_string()));
    }
    keyring::Entry::new(SERVICE, account).map_err(|e| Problem::Keychain(e.to_string()))
}

pub fn store(account: &str, password: &Secret) -> Result<(), Problem> {
    entry(account)?.set_password(password.reveal()).map_err(|e| Problem::Keychain(e.to_string()))
}

pub fn load(account: &str) -> Result<Option<Secret>, Problem> {
    match entry(account)?.get_password() {
        Ok(p) => Ok(Some(Secret(p))),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(e) => Err(Problem::Keychain(e.to_string())),
    }
}

pub fn forget(account: &str) -> Result<(), Problem> {
    match entry(account)?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(Problem::Keychain(e.to_string())),
    }
}

/// A senha para conectar agora. `typed` é a que está no formulário. Sem nenhuma guardada, conecta sem senha: há
/// servidores que não pedem, e os outros dizem que faltou.
pub fn resolve(c: &Connection, typed: Option<&Secret>) -> Result<Option<Secret>, Problem> {
    if c.kind == Kind::Sqlite {
        return Ok(None);
    }
    match c.password {
        PasswordFrom::Env => match std::env::var(&c.password_env) {
            Ok(v) => Ok(Some(Secret(v))),
            Err(_) => Err(Problem::MissingEnv(c.password_env.clone())),
        },
        _ if typed.is_some_and(|t| !t.is_empty()) => Ok(typed.cloned()),
        PasswordFrom::Keychain => load(&c.account()),
        PasswordFrom::Ask => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_password_is_not_printed() {
        let s = Secret::new("segredo");
        assert!(!format!("{s:?} {:?}", Some(&s)).contains("segredo"));
    }

    #[test]
    fn the_source_decides() {
        let typed = Secret::new("digitada");
        let mut c = Connection { password: PasswordFrom::Ask, ..Connection::default() };
        assert_eq!(resolve(&c, Some(&typed)).unwrap(), Some(typed.clone()));
        assert_eq!(resolve(&c, None).unwrap(), None);
        c.password = PasswordFrom::Env;
        c.password_env = "IDETEA_TESTE_QUE_NAO_EXISTE".into();
        assert!(matches!(resolve(&c, Some(&typed)), Err(Problem::MissingEnv(_))));
        c.kind = Kind::Sqlite;
        assert_eq!(resolve(&c, Some(&typed)).unwrap(), None);
    }

    /// No chaveiro de verdade, então fora do `cargo test` comum. No Linux, num chaveiro só para ele (sem as duas pastas
    /// à parte, o `--unlock` mexeria no seu):
    /// `d=$(mktemp -d); XDG_DATA_HOME=$d XDG_RUNTIME_DIR=$d dbus-run-session -- sh -c
    /// 'printf x | gnome-keyring-daemon --unlock --components=secrets; cargo test -p tea-ext-database -- --ignored'`
    #[test]
    #[ignore = "usa o chaveiro do sistema"]
    fn the_keychain_round_trip() {
        let account = "postgres://teste@idetea.invalid:1";
        assert_eq!(load(account).unwrap(), None);
        store(account, &Secret::new("ação 1")).unwrap();
        store(account, &Secret::new("ação 2")).unwrap();
        assert_eq!(load(account).unwrap(), Some(Secret::new("ação 2")));
        forget(account).unwrap();
        forget(account).unwrap();
        assert_eq!(load(account).unwrap(), None);
    }
}
