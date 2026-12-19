//! O que os agentes consultaram neste projeto: só o SQL e quantas linhas, nunca os dados. Fica no estado do usuário.

use std::io::Write;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

const KEEP: usize = 200;
const MAX_SQL: usize = 10_000;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Outcome {
    Rows { count: usize, more: bool },
    Changed(u64),
    Done,
    Failed,
    Refused,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    /// Segundos desde 1970.
    pub time: u64,
    pub connection: String,
    pub source: String,
    pub sql: String,
    pub outcome: Outcome,
}

#[derive(Default)]
pub struct Log {
    path: Option<PathBuf>,
    /// Do mais novo para o mais antigo.
    pub entries: Vec<Entry>,
}

pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

impl Log {
    pub fn load(path: Option<PathBuf>) -> Self {
        let text = path.as_ref().and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default();
        let mut entries: Vec<Entry> = text.lines().rev().filter_map(|l| serde_json::from_str(l).ok()).collect();
        if entries.len() > KEEP
            && let Some(path) = &path
        {
            entries.truncate(KEEP);
            let text: String = entries.iter().rev().filter_map(|e| serde_json::to_string(e).ok()).map(|l| l + "\n").collect();
            let _ = super::write_whole(path, &text);
        }
        Self { path, entries }
    }

    pub fn add(&mut self, connection: &str, source: &str, sql: &str, outcome: Outcome) {
        let sql = sql.chars().take(MAX_SQL).collect();
        let entry = Entry { time: now(), connection: connection.into(), source: source.into(), sql, outcome };
        if let Some(path) = &self.path
            && let Ok(line) = serde_json::to_string(&entry)
        {
            let _ = path.parent().map(std::fs::create_dir_all);
            let _ = super::private().append(true).create(true).open(path).and_then(|mut f| f.write_all(format!("{line}\n").as_bytes()));
        }
        self.entries.insert(0, entry);
        self.entries.truncate(KEEP);
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        if let Some(path) = &self.path {
            let _ = std::fs::remove_file(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_newest_come_first_and_the_oldest_leave() {
        let path = std::env::temp_dir().join(format!("idetea-db-log-{}", std::process::id())).join("x.jsonl");
        let _ = std::fs::remove_file(&path);
        let mut log = Log::load(Some(path.clone()));
        for i in 0..KEEP + 5 {
            log.add("dev", "agent", &format!("select {i}\n"), Outcome::Rows { count: i, more: false });
        }
        let again = Log::load(Some(path.clone()));
        assert_eq!((again.entries.len(), again.entries[0].sql.as_str()), (KEEP, "select 204\n"));
        assert_eq!(again.entries, log.entries);
        assert_eq!(std::fs::read_to_string(&path).unwrap().lines().count(), KEEP);
        log.clear();
        assert!(Log::load(Some(path)).entries.is_empty());
    }
}
