//! "Ensinar os agentes": grava no `AGENTS.md` (e no `CLAUDE.md`, se houver) o texto que explica a um agente de
//! código como perguntar pelo painel. O bloco fica entre marcadores; rodar de novo só troca o que está entre eles.

use std::path::{Path, PathBuf};

pub const BEGIN: &str = "<!-- idetea-ui:begin (IDE TEA: \"Interfaces\" command; edit outside these markers) -->";
pub const END: &str = "<!-- idetea-ui:end -->";
const BEGIN_PREFIX: &str = "<!-- idetea-ui:begin";
/// O `CLAUDE.md` criado junto com um `AGENTS.md` novo: só importa o outro (o texto fica num lugar só).
const CLAUDE_IMPORT: &str = "@AGENTS.md\n";

/// O texto para os agentes. Sempre em inglês (é para agentes lerem); ele pede para conversar no idioma do
/// usuário, então não depende do idioma da IDE.
pub const INSTRUCTIONS: &str = include_str!("../agents/instructions.md");

/// Os comandos `idetea db` (RFC 0032), num bloco à parte: entra só com a extensão de banco de dados ligada, e assim não
/// muda a versão das instruções de quem não a usa.
pub const DATABASE: &str = include_str!("../agents/database.md");
const DATABASE_BEGIN: &str = "<!-- idetea-db:begin (IDE TEA: database extension; edit outside these markers) -->";
const DATABASE_PREFIX: &str = "<!-- idetea-db:begin";
const DATABASE_END: &str = "<!-- idetea-db:end -->";

/// A extensão de banco de dados está ligada neste projeto?
pub fn database_on(root: &Path) -> bool {
    let global = tea_core::config::global_config_path();
    let project = tea_core::config::project_config_path(root);
    tea_core::config::Config::load(global.as_deref(), Some(&project)).extension("database").enabled
}

/// O arquivo com o bloco dos bancos de dados em dia.
fn merge_database(existing: &str) -> String {
    let block = format!("{DATABASE_BEGIN}\n{}\n{DATABASE_END}", DATABASE.replace("\r\n", "\n").trim_end());
    if let Some(b) = existing.find(DATABASE_PREFIX)
        && let Some(e) = existing[b..].find(DATABASE_END).map(|e| b + e)
    {
        return format!("{}{block}{}", &existing[..b], &existing[e + DATABASE_END.len()..]);
    }
    format!("{}\n\n{block}\n", existing.trim_end())
}

/// As versões que esta IDE já teve (`agents/versions.txt`, a última é a atual).
const VERSIONS: &str = include_str!("../agents/versions.txt");

fn known_versions() -> impl Iterator<Item = &'static str> {
    VERSIONS.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#'))
}

/// A versão gravada no bloco de um arquivo (`None`: sem bloco, ou um bloco antigo, sem a linha de versão).
pub fn block_version(existing: &str) -> Option<&str> {
    let b = existing.find(BEGIN_PREFIX)?;
    let e = existing[b..].find(END).map_or(existing.len(), |e| b + e);
    let line = existing[b..e].lines().rev().find_map(|l| l.trim().strip_prefix("Instructions version: `"))?;
    line.strip_suffix('`')
}

/// Como estão as instruções gravadas num arquivo do projeto, comparadas com as desta IDE.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stale {
    /// Bloco sem a linha de versão: de uma IDE antiga.
    Unversioned,
    /// Uma versão que esta IDE já teve: o arquivo está atrasado.
    Older(String),
    /// Uma versão que esta IDE não conhece: gravado por uma IDE mais nova.
    Newer(String),
}

/// Os `AGENTS.md`/`CLAUDE.md` do projeto cujo bloco não é o desta IDE (`ours`). Arquivo sem bloco fica de fora
/// (o projeto pode não usar as instruções); um `CLAUDE.md` que só importa o `AGENTS.md` também.
pub fn stale(root: &Path, ours: &str) -> Vec<(String, Stale)> {
    let mut out = Vec::new();
    for name in ["AGENTS.md", "CLAUDE.md"] {
        let Ok(existing) = std::fs::read_to_string(root.join(name)) else { continue };
        if !existing.contains(BEGIN_PREFIX) {
            continue;
        }
        let state = match block_version(&existing) {
            Some(v) if v == ours => continue,
            Some(v) if known_versions().any(|k| k == v) => Stale::Older(v.to_string()),
            Some(v) => Stale::Newer(v.to_string()),
            None => Stale::Unversioned,
        };
        // Um symlink de um para o outro: o mesmo arquivo, conta uma vez.
        if name == "CLAUDE.md"
            && let (Ok(a), Ok(c)) = (root.join("AGENTS.md").canonicalize(), root.join(name).canonicalize())
            && a == c
        {
            continue;
        }
        out.push((name.to_string(), state));
    }
    out
}

/// Versão de um texto de instruções: 8 dígitos hexadecimais (FNV-1a de 32 bits). Vai no fim do bloco e no `ide`
/// de cada resposta; diferentes, o agente sabe que a IDE tem instruções mais novas que as do arquivo.
pub fn version(text: &str) -> String {
    let hash = text
        .trim_end()
        .bytes()
        .filter(|&b| b != b'\r')
        .fold(0x811c_9dc5_u32, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193));
    format!("{hash:08x}")
}

/// O arquivo com o bloco novo: troca o bloco que já existir ou acrescenta no fim.
pub fn merge(existing: &str, text: &str) -> String {
    let block = format!("{BEGIN}\n{}\n\nInstructions version: `{}`\n{END}", text.trim_end(), version(text));
    if let Some(b) = existing.find(BEGIN_PREFIX)
        && let Some(e) = existing[b..].find(END).map(|e| b + e)
    {
        return format!("{}{block}{}", &existing[..b], &existing[e + END.len()..]);
    }
    let head = existing.trim_end();
    if head.is_empty() { format!("{block}\n") } else { format!("{head}\n\n{block}\n") }
}

/// Um arquivo a gravar.
#[derive(Debug, Clone, PartialEq)]
pub struct Change {
    /// Relativo à raiz, para mostrar.
    pub name: String,
    pub path: PathBuf,
    pub content: String,
    /// O arquivo ainda não existe.
    pub new: bool,
    /// O bloco tem uma versão que esta IDE não conhece: foi gravado por uma IDE mais nova (gravar volta atrás).
    pub newer: Option<String>,
}

/// O que gravar no projeto: os `AGENTS.md`/`CLAUDE.md` que existirem (um symlink para o outro conta uma vez; um
/// `CLAUDE.md` que já importa o `AGENTS.md` com `@AGENTS.md` fica de fora). Sem nenhum dos dois: um `AGENTS.md`
/// novo com o texto e um `CLAUDE.md` novo que só importa o `AGENTS.md` (o Claude Code lê o `CLAUDE.md`; os outros
/// agentes, o `AGENTS.md`). Arquivos que já estão com o texto atual não entram. `database`: com o bloco dos bancos de dados;
/// sem, um que já exista fica como está.
pub fn plan(root: &Path, text: &str, database: bool) -> std::io::Result<Vec<Change>> {
    let merge = |existing: &str, text: &str| if database { merge_database(&merge(existing, text)) } else { merge(existing, text) };
    let real_root = root.canonicalize()?;
    let agents = root.join("AGENTS.md");
    let mut seen: Vec<PathBuf> = Vec::new();
    let mut out = Vec::new();
    let mut any = false;
    for name in ["AGENTS.md", "CLAUDE.md"] {
        let path = root.join(name);
        if std::fs::symlink_metadata(&path).is_err() {
            continue;
        }
        let real = path.canonicalize()?;
        if !real.starts_with(&real_root) || !real.is_file() || seen.contains(&real) {
            continue; // fora do projeto, não é arquivo, ou já contado
        }
        seen.push(real.clone());
        let existing = std::fs::read_to_string(&real)?;
        if name == "CLAUDE.md" && agents.exists() && existing.contains("@AGENTS.md") {
            continue;
        }
        any = true;
        let content = merge(&existing, text);
        if content != existing {
            let ours = version(text);
            let newer = block_version(&existing)
                .filter(|v| *v != ours && !known_versions().any(|k| k == *v))
                .map(str::to_string);
            out.push(Change { name: name.to_string(), path: real, content, new: false, newer });
        }
    }
    if !any {
        out.push(Change { name: "AGENTS.md".to_string(), path: agents, content: merge("", text), new: true, newer: None });
        let claude = root.join("CLAUDE.md");
        out.push(Change { name: "CLAUDE.md".to_string(), path: claude, content: CLAUDE_IMPORT.to_string(), new: true, newer: None });
    }
    Ok(out)
}

/// Grava. Escrita direta (não `rename`): um `AGENTS.md` que é symlink continua symlink.
pub fn apply(changes: &[Change]) -> std::io::Result<()> {
    for c in changes {
        std::fs::write(&c.path, &c.content)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp_root(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("idetea-teach-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn merge_appends_then_replaces() {
        let first = merge("# Projeto\n\nRegras.\n", "texto 1\n");
        let v1 = format!("\n\nInstructions version: `{}`", version("texto 1"));
        let v2 = format!("\n\nInstructions version: `{}`", version("texto 2"));
        assert_eq!(first, format!("# Projeto\n\nRegras.\n\n{BEGIN}\ntexto 1{v1}\n{END}\n"));
        let edited = format!("{first}\n## Depois\nmais coisas\n");
        let second = merge(&edited, "texto 2");
        assert_eq!(second, format!("# Projeto\n\nRegras.\n\n{BEGIN}\ntexto 2{v2}\n{END}\n\n## Depois\nmais coisas\n"));
        assert_eq!(merge(&second, "texto 2"), second, "rodar de novo não muda nada");
        assert_eq!(merge("", "x"), format!("{BEGIN}\nx\n\nInstructions version: `{}`\n{END}\n", version("x")));
        assert_ne!(version("texto 1"), version("texto 2"));
        assert_eq!(version("x\n"), version("x"), "o fim da linha não conta");
    }

    #[test]
    fn plan_picks_the_right_files() {
        let root = tmp_root("plan");
        // Nada: cria o AGENTS.md com o texto e um CLAUDE.md que só importa o AGENTS.md.
        let p = plan(&root, "t", false).unwrap();
        let names: Vec<(&str, bool)> = p.iter().map(|c| (c.name.as_str(), c.new)).collect();
        assert_eq!(names, [("AGENTS.md", true), ("CLAUDE.md", true)]);
        apply(&p).unwrap();
        assert_eq!(std::fs::read_to_string(root.join("CLAUDE.md")).unwrap(), "@AGENTS.md\n");
        assert!(plan(&root, "t", false).unwrap().is_empty(), "já atualizado (o CLAUDE.md importa o AGENTS.md)");

        // CLAUDE.md que importa o AGENTS.md: fica de fora. Sem o import: entra.
        std::fs::write(root.join("CLAUDE.md"), "@AGENTS.md\n").unwrap();
        let p = plan(&root, "t2", false).unwrap();
        assert_eq!(p.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["AGENTS.md"]);
        std::fs::write(root.join("CLAUDE.md"), "# Claude\n").unwrap();
        let p = plan(&root, "t2", false).unwrap();
        assert_eq!(p.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["AGENTS.md", "CLAUDE.md"]);

        // AGENTS.md é symlink para o CLAUDE.md: conta uma vez, e continua symlink depois de gravar.
        #[cfg(unix)]
        {
            std::fs::remove_file(root.join("AGENTS.md")).unwrap();
            std::os::unix::fs::symlink("CLAUDE.md", root.join("AGENTS.md")).unwrap();
            let p = plan(&root, "t3", false).unwrap();
            assert_eq!(p.len(), 1);
            apply(&p).unwrap();
            assert!(std::fs::symlink_metadata(root.join("AGENTS.md")).unwrap().file_type().is_symlink());
            assert!(std::fs::read_to_string(root.join("CLAUDE.md")).unwrap().contains("t3"));
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn the_database_block_is_separate() {
        let root = tmp_root("banco");
        apply(&plan(&root, INSTRUCTIONS, true).unwrap()).unwrap();
        let text = std::fs::read_to_string(root.join("AGENTS.md")).unwrap();
        assert!(text.contains("idetea db query") && text.ends_with(&format!("{DATABASE_END}\n")));
        assert!(stale(&root, &version(INSTRUCTIONS)).is_empty(), "não muda a versão das instruções");
        assert!(plan(&root, INSTRUCTIONS, true).unwrap().is_empty());
        // Quem tem a extensão desligada não tira o bloco de quem usa.
        assert!(plan(&root, INSTRUCTIONS, false).unwrap().is_empty());
        std::fs::write(root.join("AGENTS.md"), text.replace("idetea db query", "velho") + "\n## Meu\n").unwrap();
        apply(&plan(&root, INSTRUCTIONS, true).unwrap()).unwrap();
        let again = std::fs::read_to_string(root.join("AGENTS.md")).unwrap();
        assert_eq!(again, text + "\n## Meu\n");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn knows_its_versions() {
        let all: Vec<&str> = known_versions().collect();
        assert_eq!(
            all.last().copied(),
            Some(version(INSTRUCTIONS).as_str()),
            "instructions.md mudou: acrescente {} no fim de agents/versions.txt",
            version(INSTRUCTIONS)
        );
        let mut unique = all.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), all.len(), "versões repetidas");
    }

    #[test]
    fn warns_before_going_back() {
        let root = tmp_root("volta");
        let block = |v: &str| format!("# P\n\n{BEGIN}\ntexto\n\nInstructions version: `{v}`\n{END}\n");
        assert_eq!(block_version(&block("abcd1234")), Some("abcd1234"));
        assert_eq!(block_version(&format!("{BEGIN}\nsem versão\n{END}")), None);
        assert_eq!(block_version("# nada"), None);

        // Uma versão velha que esta IDE conhece: troca sem aviso.
        std::fs::write(root.join("AGENTS.md"), block("60bfcf4d")).unwrap();
        assert_eq!(plan(&root, INSTRUCTIONS, false).unwrap()[0].newer, None);
        // Sem a linha de versão (bloco antigo): também.
        std::fs::write(root.join("AGENTS.md"), format!("{BEGIN}\nvelho\n{END}\n")).unwrap();
        assert_eq!(plan(&root, INSTRUCTIONS, false).unwrap()[0].newer, None);
        // Uma versão que ela não conhece: de uma IDE mais nova.
        std::fs::write(root.join("AGENTS.md"), block("ffff0000")).unwrap();
        assert_eq!(plan(&root, INSTRUCTIONS, false).unwrap()[0].newer.as_deref(), Some("ffff0000"));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// O texto é o mesmo que a documentação mostra.
    #[test]
    fn docs_show_the_same_text() {
        let docs = include_str!("../../../../docs/interfaces/agentes.md").replace("\r\n", "\n");
        let instructions = INSTRUCTIONS.replace("\r\n", "\n");
        assert!(docs.contains(&instructions), "atualize docs/interfaces/agentes.md junto com agents/instructions.md");
        assert!(docs.contains(&DATABASE.replace("\r\n", "\n")), "atualize docs/interfaces/agentes.md junto com agents/database.md");
    }
}
