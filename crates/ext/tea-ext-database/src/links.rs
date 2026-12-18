//! Qual conexão cada arquivo `.sql` usa. Fica no estado do usuário, fora do projeto: um repositório clonado não
//! escolhe em que banco o SQL dele roda.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    files: BTreeMap<String, String>,
}

#[derive(Default)]
pub struct Links {
    /// Onde gravar; `None` só vale nesta sessão.
    path: Option<PathBuf>,
    saved: Saved,
    /// O texto que ainda não é um arquivo.
    untitled: Option<String>,
}

impl Links {
    pub fn load(path: Option<PathBuf>) -> Self {
        let saved = path.as_ref().and_then(|p| std::fs::read_to_string(p).ok()).and_then(|t| toml::from_str(&t).ok());
        Self { path, saved: saved.unwrap_or_default(), untitled: None }
    }

    pub fn get(&self, file: Option<&Path>) -> Option<&str> {
        match file {
            Some(f) => self.saved.files.get(f.to_string_lossy().as_ref()).map(String::as_str),
            None => self.untitled.as_deref(),
        }
    }

    pub fn set(&mut self, file: Option<&Path>, connection: &str) {
        match file {
            Some(f) => {
                self.saved.files.insert(f.to_string_lossy().into_owned(), connection.to_string());
                self.save();
            }
            None => self.untitled = Some(connection.to_string()),
        }
    }

    /// Uma conexão mudou de nome, ou foi apagada (`None`).
    pub fn renamed(&mut self, old: &str, new: Option<&str>) {
        let change = |c: &mut String| match new {
            Some(new) if c == old => {
                *c = new.to_string();
                true
            }
            _ => c != old,
        };
        self.saved.files.retain(|_, c| change(c));
        self.untitled = self.untitled.take().and_then(|mut c| change(&mut c).then_some(c));
        self.save();
    }

    fn save(&self) {
        let (Some(path), Ok(text)) = (&self.path, toml::to_string(&self.saved)) else { return };
        // Sem gravar, a ligação ainda vale até fechar a IDE.
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(path, text);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_survive_and_follow_the_connection() {
        let path = std::env::temp_dir().join(format!("idetea-ligacoes-{}/a.toml", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let (a, b) = (Path::new("/p/a.sql"), Path::new("/p/b.sql"));
        let mut l = Links::load(Some(path.clone()));
        l.set(Some(a), "dev");
        l.set(Some(b), "prod");
        l.set(None, "dev");
        l.renamed("dev", Some("local"));
        assert_eq!((l.get(Some(a)), l.get(Some(b)), l.get(None)), (Some("local"), Some("prod"), Some("local")));
        l.renamed("prod", None);
        let l = Links::load(Some(path));
        assert_eq!((l.get(Some(a)), l.get(Some(b)), l.get(None)), (Some("local"), None, None));
    }
}
