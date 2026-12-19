//! Uma consulta e o resultado dela: as páginas, a grade, o tempo e salvar em arquivo.

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use iced::widget::{button, column, container, row, text};
use iced::{Element, Fill, Font, Theme};
use tea_core::icons::{Icon, icon};
use tea_db_host::codes;
use tea_editor::{GridMessage, ResultGrid};

use crate::client::Problem;
use crate::session::{Column, Page, Row};

pub const PAGE: usize = 500;
/// Quanto texto a grade segura na memória. Daí em diante, só salvando em arquivo.
const MAX_BYTES: usize = 16 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    Csv,
    Tsv,
    Jsonl,
}

impl Format {
    pub const ALL: [Format; 3] = [Format::Csv, Format::Tsv, Format::Jsonl];

    pub fn extension(self) -> &'static str {
        match self {
            Format::Csv => "csv",
            Format::Tsv => "tsv",
            Format::Jsonl => "jsonl",
        }
    }

    /// Nulo e texto vazio ficam iguais no CSV e no TSV; o JSONL os distingue.
    pub fn header(self, names: &[String], out: &mut String) {
        if self != Format::Jsonl {
            self.line(names, &[], &names.iter().cloned().map(Some).collect::<Vec<_>>(), out);
        }
    }

    pub fn line(self, names: &[String], numeric: &[bool], row: &[Option<String>], out: &mut String) {
        match self {
            Format::Csv => {
                for (i, cell) in row.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    let cell = cell.as_deref().unwrap_or_default();
                    if cell.contains([',', '"', '\n', '\r']) {
                        out.push('"');
                        out.push_str(&cell.replace('"', "\"\""));
                        out.push('"');
                    } else {
                        out.push_str(cell);
                    }
                }
            }
            // Como a vista de tabela lê: tabulação e quebra de linha viram escapes.
            Format::Tsv => {
                for (i, cell) in row.iter().enumerate() {
                    if i > 0 {
                        out.push('\t');
                    }
                    for c in cell.as_deref().unwrap_or_default().chars() {
                        match c {
                            '\t' => out.push_str("\\t"),
                            '\n' => out.push_str("\\n"),
                            '\r' => out.push_str("\\r"),
                            '\\' => out.push_str("\\\\"),
                            c => out.push(c),
                        }
                    }
                }
            }
            Format::Jsonl => {
                out.push('{');
                for (i, (name, cell)) in names.iter().zip(row).enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    out.push_str(&serde_json::Value::from(name.as_str()).to_string());
                    out.push(':');
                    match cell {
                        None => out.push_str("null"),
                        // O número vai com os dígitos que o banco mandou, sem passar por um `f64`.
                        Some(v) if numeric.get(i) == Some(&true) && serde_json::from_str::<serde_json::Number>(v).is_ok() => out.push_str(v),
                        Some(v) => out.push_str(&serde_json::Value::from(v.as_str()).to_string()),
                    }
                }
                out.push('}');
            }
        }
        out.push('\n');
    }
}

/// O tipo é um número (o nome que cada banco dá)?
pub fn is_numeric(kind: &str) -> bool {
    let k = kind.to_lowercase();
    let word: &str = k.split(|c: char| !c.is_ascii_alphabetic()).next().unwrap_or_default();
    matches!(word, "int" | "integer" | "bigint" | "smallint" | "mediumint" | "tinyint" | "numeric" | "decimal" | "float" | "double" | "real")
}

/// Nomes sem repetir: um `join` traz dois `id`, e cada linha vira um objeto.
pub fn unique_names(columns: &[Column]) -> Vec<String> {
    let mut out: Vec<String> = Vec::with_capacity(columns.len());
    for c in columns {
        let base = if c.name.is_empty() { "?" } else { c.name.as_str() };
        let name = (1..).map(|n| if n == 1 { base.to_string() } else { format!("{base} ({n})") }).find(|n| !out.contains(n));
        out.extend(name);
    }
    out
}

struct Export {
    out: BufWriter<File>,
    /// O arquivo só ganha o nome dele quando termina.
    part: PathBuf,
    path: PathBuf,
    format: Format,
    rows: usize,
}

impl Export {
    fn create(path: PathBuf, format: Format) -> std::io::Result<Self> {
        let mut name = path.file_name().unwrap_or_default().to_os_string();
        name.push(format!(".{}.part", std::process::id()));
        let part = path.with_file_name(name);
        Ok(Self { out: BufWriter::new(File::create(&part)?), part, path, format, rows: 0 })
    }

    fn write(&mut self, names: &[String], numeric: &[bool], rows: &[Row]) -> std::io::Result<()> {
        let mut text = String::new();
        for row in rows {
            self.format.line(names, numeric, row, &mut text);
        }
        self.rows += rows.len();
        self.out.write_all(text.as_bytes())
    }

    fn finish(&mut self) -> std::io::Result<()> {
        self.out.flush()?;
        std::fs::rename(&self.part, &self.path)
    }
}

impl Drop for Export {
    fn drop(&mut self) {
        // Terminado, ele já tem o outro nome.
        let _ = std::fs::remove_file(&self.part);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Running,
    Cancelling,
    Idle,
}

#[derive(Debug, Clone)]
pub enum Msg {
    Cancel,
    More,
    Save(Format),
    Grid(GridMessage),
}

/// O que fazer depois de uma página.
#[derive(Debug, PartialEq, Eq)]
pub enum Next {
    Nothing,
    /// Pedir a próxima: salvando em arquivo, até acabar.
    More,
    Saved { path: PathBuf, rows: usize, complete: bool, cut: usize },
    SaveFailed(String),
}

pub struct Run {
    pub id: u64,
    pub connection: String,
    sql: String,
    read_only: bool,
    /// O `id` dela no host.
    pub query: Option<u64>,
    started: Instant,
    took: Duration,
    state: State,
    names: Vec<String>,
    numeric: Vec<bool>,
    pages: Vec<Arc<Page>>,
    rows: usize,
    bytes: usize,
    cut: usize,
    /// O banco tem mais linhas, e o resultado está aberto lá.
    more: bool,
    /// Linhas que foram só para um arquivo.
    skipped: bool,
    affected: Option<u64>,
    problem: Option<Problem>,
    grid: Option<ResultGrid>,
    export: Option<Export>,
}

impl Run {
    pub fn new(id: u64, connection: String, sql: String, read_only: bool) -> Self {
        Self {
            id,
            connection,
            sql,
            read_only,
            query: None,
            started: Instant::now(),
            took: Duration::ZERO,
            state: State::Running,
            names: Vec::new(),
            numeric: Vec::new(),
            pages: Vec::new(),
            rows: 0,
            bytes: 0,
            cut: 0,
            more: false,
            skipped: false,
            affected: None,
            problem: None,
            grid: None,
            export: None,
        }
    }

    pub fn busy(&self) -> bool {
        self.state != State::Idle
    }

    pub fn cancelling(&self) -> bool {
        self.state == State::Cancelling
    }

    /// `false`: não há o que cancelar.
    pub fn cancel(&mut self) -> bool {
        let can = self.state == State::Running;
        if can {
            self.state = State::Cancelling;
        }
        can
    }

    /// Vai pedir a próxima página. `false`: não há mais, ou já está pedindo.
    pub fn ask_more(&mut self) -> bool {
        let can = self.more && !self.busy() && self.bytes < MAX_BYTES;
        if can {
            self.start_waiting();
        }
        can
    }

    fn start_waiting(&mut self) {
        self.state = State::Running;
        self.started = Instant::now();
    }

    pub fn page(&mut self, page: &Arc<Page>) -> Next {
        self.took = self.started.elapsed();
        let cancelling = self.state == State::Cancelling;
        self.state = State::Idle;
        if let Some(columns) = &page.columns {
            self.names = unique_names(columns);
            self.numeric = columns.iter().map(|c| c.kind.as_deref().is_some_and(is_numeric)).collect();
        }
        self.more = page.more;
        self.affected = page.affected.or(self.affected);
        self.cut += page.cut.len();
        if let Some(export) = &mut self.export {
            self.skipped = true;
            if let Err(e) = export.write(&self.names, &self.numeric, &page.rows) {
                self.export = None;
                return Next::SaveFailed(e.to_string());
            }
            if page.more && !cancelling {
                self.start_waiting();
                return Next::More;
            }
            if cancelling {
                // A página chegou antes do cancelamento; o arquivo pela metade não fica.
                self.export = None;
                return Next::Nothing;
            }
            return self.finish_export();
        }
        self.rows += page.rows.len();
        self.bytes += page.rows.iter().flatten().flatten().map(String::len).sum::<usize>();
        self.pages.push(page.clone());
        if !self.names.is_empty() {
            let mut text = String::new();
            for row in self.pages.iter().flat_map(|p| &p.rows) {
                Format::Jsonl.line(&self.names, &self.numeric, row, &mut text);
            }
            match &mut self.grid {
                Some(grid) => grid.set(&text),
                None => self.grid = Some(ResultGrid::new(self.names.clone(), &text)),
            }
        }
        Next::Nothing
    }

    pub fn failed(&mut self, problem: Problem) {
        self.took = self.started.elapsed();
        self.state = State::Idle;
        self.more = false;
        self.export = None;
        self.problem = Some(problem);
    }

    /// Começa a salvar em `path`: o que está na grade e, com o resultado aberto, o resto direto no arquivo.
    pub fn save(&mut self, path: PathBuf, format: Format) -> Next {
        if self.busy() || self.names.is_empty() {
            return Next::Nothing;
        }
        let begin = || -> std::io::Result<Export> {
            let mut export = Export::create(path, format)?;
            let mut header = String::new();
            format.header(&self.names, &mut header);
            export.out.write_all(header.as_bytes())?;
            for page in &self.pages {
                export.write(&self.names, &self.numeric, &page.rows)?;
            }
            Ok(export)
        };
        match begin() {
            Ok(export) => self.export = Some(export),
            Err(e) => return Next::SaveFailed(e.to_string()),
        }
        if self.more {
            self.start_waiting();
            return Next::More;
        }
        self.finish_export()
    }

    fn finish_export(&mut self) -> Next {
        let Some(mut export) = self.export.take() else { return Next::Nothing };
        match export.finish() {
            // Com um erro no meio, ou com linhas que já foram para outro arquivo, este não tem o resultado todo.
            Ok(()) => Next::Saved {
                path: export.path.clone(),
                rows: export.rows,
                complete: self.problem.is_none() && (!self.skipped || export.rows > self.rows),
                cut: self.cut,
            },
            Err(e) => Next::SaveFailed(e.to_string()),
        }
    }

    pub fn grid(&mut self, message: GridMessage, font_size: f32) -> iced::Task<GridMessage> {
        self.grid.as_mut().map_or_else(iced::Task::none, |g| g.update(message, font_size))
    }

    /// Um nome de arquivo para sugerir.
    pub fn file_name(&self, format: Format) -> String {
        let name: String = self.connection.chars().map(|c| if c.is_alphanumeric() || matches!(c, '-' | '_') { c } else { '_' }).collect();
        format!("{name}.{}", format.extension())
    }

    fn status(&self) -> String {
        let seconds = |d: Duration| if d < Duration::from_secs(1) { format!("{} ms", d.as_millis()) } else { format!("{:.1} s", d.as_secs_f32()) };
        if self.busy() {
            let time = seconds(self.started.elapsed());
            return match (&self.export, self.state) {
                (_, State::Cancelling) => fl!("database-cancelling", time = time),
                (Some(e), _) => fl!("database-saving-rows", count = e.rows, time = time),
                _ => fl!("database-running", time = time),
            };
        }
        let mut parts = Vec::new();
        match self.affected {
            Some(n) if self.names.is_empty() => parts.push(fl!("database-affected", count = n)),
            _ if self.names.is_empty() => parts.push(fl!("database-done")),
            _ if self.more || self.skipped => parts.push(fl!("database-rows-partial", count = self.rows)),
            _ => parts.push(fl!("database-rows", count = self.rows)),
        }
        parts.push(seconds(self.took));
        if self.cut > 0 {
            parts.push(fl!("database-cut", count = self.cut));
        }
        if self.more && self.bytes >= MAX_BYTES {
            parts.push(fl!("database-too-much"));
        }
        parts.join(" · ")
    }

    pub fn view<'a>(&'a self, font: Font, font_size: f32, theme: &Theme) -> Element<'a, Msg> {
        let small = |label: String, m: Msg| button(text(label).size(12)).style(button::secondary).padding([3, 10]).on_press(m);
        let access = if self.read_only { icon(Icon::Lock).size(12).style(text::secondary) } else { icon(Icon::Unlock).size(12).style(text::warning) };
        let sql = self.sql.split_whitespace().collect::<Vec<_>>().join(" ");
        let sql: String = sql.chars().take(300).collect();
        let head = row![
            access,
            text(self.connection.as_str()).size(12),
            container(text(sql).size(12).font(font).style(text::secondary).wrapping(text::Wrapping::None)).width(Fill).clip(true),
        ]
        .spacing(8)
        .align_y(iced::Center);

        let mut bar = row![].spacing(8).align_y(iced::Center);
        if !(self.problem.is_some() && self.names.is_empty()) {
            bar = bar.push(text(self.status()).size(12).style(text::secondary));
        }
        match self.state {
            State::Running => bar = bar.push(small(fl!("database-cancel"), Msg::Cancel)),
            State::Cancelling => {}
            State::Idle => {
                if self.more && self.bytes < MAX_BYTES {
                    bar = bar.push(small(fl!("database-more-rows", count = PAGE), Msg::More));
                }
                if !self.names.is_empty() {
                    bar = bar.push(text(fl!("database-save-as")).size(12).style(text::secondary));
                    for f in Format::ALL {
                        bar = bar.push(small(f.extension().to_uppercase(), Msg::Save(f)));
                    }
                }
            }
        }
        let mut out = column![head, bar].spacing(6);
        if let Some(p) = &self.problem {
            let cancelled = matches!(p, Problem::Code(c) if c == codes::CANCELLED);
            let style = if cancelled { text::secondary } else { text::danger };
            out = out.push(text(crate::problem_text(p)).size(13).style(style).width(Fill));
        }
        let mut page = column![container(out).padding([8, 10])];
        if let Some(grid) = &self.grid {
            page = page.push(grid.view(font, font_size, theme).map(Msg::Grid));
        }
        page.width(Fill).height(Fill).into()
    }
}

/// O que dizer depois de salvar.
pub fn saved_text(path: &Path, rows: usize, complete: bool, cut: usize) -> String {
    let file = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let mut s = if complete { fl!("database-saved", count = rows, file = file) } else { fl!("database-saved-partial", count = rows, file = file) };
    if cut > 0 {
        s.push_str(" · ");
        s.push_str(&fl!("database-cut", count = cut));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(rows: &[[Option<&str>; 3]], more: bool, first: bool) -> Arc<Page> {
        let column = |n: &str, k: &str| Column { name: n.into(), kind: Some(k.into()) };
        Arc::new(Page {
            columns: first.then(|| vec![column("id", "bigint"), column("id", "text"), column("obs", "text")]),
            rows: rows.iter().map(|r| r.iter().map(|c| c.map(Into::into)).collect()).collect(),
            more,
            ..Page::default()
        })
    }

    fn run() -> Run {
        Run::new(1, "Loja: dev".into(), "select 1".into(), true)
    }

    fn file(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("idetea-resultado-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir.join("saida")
    }

    const BIG: &str = "9007199254740993";

    #[test]
    fn each_format_keeps_the_values() {
        let first = page(&[[Some(BIG), Some("a,\"b\"\n\tc\\"), None]], false, true);
        let want = [
            (Format::Csv, format!("id,id (2),obs\n{BIG},\"a,\"\"b\"\"\n\tc\\\",\n")),
            (Format::Tsv, format!("id\tid (2)\tobs\n{BIG}\ta,\"b\"\\n\\tc\\\\\t\n")),
            (Format::Jsonl, format!("{{\"id\":{BIG},\"id (2)\":\"a,\\\"b\\\"\\n\\tc\\\\\",\"obs\":null}}\n")),
        ];
        for (format, text) in want {
            let path = file(format.extension());
            let mut r = run();
            assert_eq!(r.page(&first), Next::Nothing);
            assert_eq!(r.save(path.clone(), format), Next::Saved { path: path.clone(), rows: 1, complete: true, cut: 0 });
            assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
        }
    }

    #[test]
    fn saving_brings_the_rest_without_filling_the_grid() {
        let path = file("resto");
        let mut r = run();
        r.page(&page(&[[Some("1"), None, None]], true, true));
        assert_eq!(r.save(path.clone(), Format::Csv), Next::More);
        assert!(!path.exists(), "o arquivo só aparece inteiro");
        assert_eq!(r.page(&page(&[[Some("2"), None, None]], true, false)), Next::More);
        let done = r.page(&page(&[[Some("3"), None, None]], false, false));
        assert_eq!(done, Next::Saved { path: path.clone(), rows: 3, complete: true, cut: 0 });
        assert_eq!(std::fs::read_to_string(&path).unwrap().lines().count(), 4);
        assert_eq!(r.rows, 1);
        // Salvar de novo só tem o que ficou na grade.
        assert!(matches!(r.save(path, Format::Csv), Next::Saved { rows: 1, complete: false, .. }));
    }

    #[test]
    fn a_cancelled_save_leaves_nothing() {
        let path = file("cancelado");
        let mut r = run();
        r.page(&page(&[[Some("1"), None, None]], true, true));
        r.save(path.clone(), Format::Csv);
        assert!(r.cancel());
        r.failed(Problem::Code(codes::CANCELLED.into()));
        assert_eq!(std::fs::read_dir(path.parent().unwrap()).unwrap().count(), 0);
        assert!(!r.busy());
    }

    #[test]
    fn number_types() {
        for k in ["bigint", "int4", "INTEGER", "int unsigned", "numeric", "decimal(10,2)", "double", "tinyint", "REAL"] {
            assert!(is_numeric(k), "{k}");
        }
        for k in ["text", "interval", "point", "varchar", "date"] {
            assert!(!is_numeric(k), "{k}");
        }
    }
}
