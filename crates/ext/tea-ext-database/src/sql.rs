//! O pouco que a IDE precisa entender de SQL: onde cada instrução começa e termina, e quais merecem uma pergunta
//! antes de rodar. Quem entende SQL de verdade é o banco.

use std::ops::Range;

use crate::connection::Kind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Token<'a> {
    Word(&'a str),
    /// Texto entre aspas ou nome entre aspas: conta como conteúdo, nunca como palavra-chave.
    Quoted,
    Open,
    Close,
    End,
    Other,
}

/// Os tokens e onde estão, sem espaços nem comentários.
fn tokens(sql: &str, kind: Kind) -> Vec<(Token<'_>, Range<usize>)> {
    let b = sql.as_bytes();
    let mysql = kind == Kind::Mysql;
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let start = i;
        let rest = &sql[i..];
        let token = match b[i] {
            c if c.is_ascii_whitespace() => {
                i += 1;
                continue;
            }
            // No MySQL, `--` só é comentário com um espaço depois: `1--1` é uma conta.
            b'-' if rest.starts_with("--") && (!mysql || b.get(i + 2).is_none_or(u8::is_ascii_whitespace)) => {
                i += rest.find('\n').unwrap_or(rest.len());
                continue;
            }
            b'#' if mysql => {
                i += rest.find('\n').unwrap_or(rest.len());
                continue;
            }
            // `/*! … */` no MySQL é código, não comentário: fica como conteúdo, sem esconder o que tem dentro.
            b'/' if rest.starts_with("/*") && !(mysql && (rest.starts_with("/*!") || rest.starts_with("/*M!"))) => {
                i = comment_end(b, i, kind == Kind::Postgres);
                continue;
            }
            b'\'' | b'"' | b'`' => {
                // `E'…'` no PostgreSQL aceita `\'`, como todo texto no MySQL.
                let escape = b[i] != b'`' && (mysql || (kind == Kind::Postgres && b[i] == b'\'' && after_e(sql, i)));
                i = quoted_end(b, i, escape);
                Token::Quoted
            }
            b'[' if kind == Kind::Sqlite => {
                i += rest.find(']').map_or(rest.len(), |n| n + 1);
                Token::Quoted
            }
            b'$' if kind == Kind::Postgres && dollar_tag(rest).is_some() => {
                let tag = dollar_tag(rest).unwrap_or_default();
                i += rest[tag.len()..].find(tag).map_or(rest.len(), |n| n + 2 * tag.len());
                Token::Quoted
            }
            b'(' => {
                i += 1;
                Token::Open
            }
            b')' => {
                i += 1;
                Token::Close
            }
            b';' => {
                i += 1;
                Token::End
            }
            c if c.is_ascii_alphanumeric() || c == b'_' || c >= 0x80 => {
                while i < b.len() && (b[i].is_ascii_alphanumeric() || matches!(b[i], b'_' | b'$') || b[i] >= 0x80) {
                    i += 1;
                }
                Token::Word(&sql[start..i])
            }
            _ => {
                i += 1;
                Token::Other
            }
        };
        out.push((token, start..i));
    }
    out
}

/// A aspa em `i` vem logo depois de um `E` sozinho.
fn after_e(sql: &str, i: usize) -> bool {
    let before = &sql.as_bytes()[..i];
    let word = before.iter().rev().take_while(|c| c.is_ascii_alphanumeric() || **c == b'_' || **c >= 0x80).count();
    word == 1 && before[i - 1].eq_ignore_ascii_case(&b'e')
}

fn quoted_end(b: &[u8], start: usize, escape: bool) -> usize {
    let quote = b[start];
    let mut i = start + 1;
    while i < b.len() {
        if escape && b[i] == b'\\' {
            i += 2;
        } else if b[i] == quote {
            if b.get(i + 1) != Some(&quote) {
                return i + 1;
            }
            i += 2;
        } else {
            i += 1;
        }
    }
    b.len()
}

/// No PostgreSQL, um comentário dentro do outro conta.
fn comment_end(b: &[u8], start: usize, nested: bool) -> usize {
    let mut depth = 1;
    let mut i = start + 2;
    while i < b.len() {
        if b[i..].starts_with(b"*/") {
            depth -= 1;
            i += 2;
            if depth == 0 {
                return i;
            }
        } else if nested && b[i..].starts_with(b"/*") {
            depth += 1;
            i += 2;
        } else {
            i += 1;
        }
    }
    b.len()
}

/// `$$` ou `$nome$` no começo do texto.
fn dollar_tag(s: &str) -> Option<&str> {
    let end = s[1..].find('$')? + 2;
    let name = &s[1..end - 1];
    let ok = name.chars().all(|c| c.is_alphanumeric() || c == '_') && !name.starts_with(|c: char| c.is_ascii_digit());
    ok.then(|| &s[..end])
}

/// As instruções do texto, sem o `;`.
fn statements(sql: &str, kind: Kind) -> Vec<Range<usize>> {
    let mut out = Vec::new();
    let mut current: Option<Range<usize>> = None;
    // O corpo de um gatilho do SQLite (`create trigger … begin …; …; end`) tem `;` dentro.
    let mut words: Vec<String> = Vec::new();
    let mut body = 0_usize;
    for (token, at) in tokens(sql, kind) {
        if token == Token::End && body == 0 {
            out.extend(current.take());
            words.clear();
            continue;
        }
        if let Token::Word(w) = token {
            let w = w.to_lowercase();
            let trigger = kind == Kind::Sqlite && words.first().is_some_and(|f| f == "create") && words.iter().any(|w| w == "trigger");
            match w.as_str() {
                "begin" | "case" if trigger => body += 1,
                "end" if trigger => body = body.saturating_sub(1),
                _ => {}
            }
            if words.len() < 4 {
                words.push(w);
            }
        }
        current = Some(current.map_or(at.start, |c| c.start)..at.end);
    }
    out.extend(current);
    out
}

/// A instrução em que está o cursor (`line` e `column` começam em 1, a coluna em caracteres). Logo depois do `;`, na
/// mesma linha, ainda é a que acabou. Numa linha em branco entre duas, nenhuma: rodar a errada pode custar caro.
pub fn at_cursor(sql: &str, kind: Kind, line: usize, column: usize) -> Option<&str> {
    let start = sql.split_inclusive('\n').take(line.saturating_sub(1)).map(str::len).sum::<usize>().min(sql.len());
    let text = sql[start..].split('\n').next().unwrap_or_default();
    let cursor = start + text.char_indices().nth(column.saturating_sub(1)).map_or(text.len(), |(i, _)| i);
    let end = start + text.len();
    let all = statements(sql, kind);
    let inside = all.iter().find(|r| r.start <= cursor && cursor <= r.end);
    // O recuo antes dela, ou o `;` e os espaços depois.
    let same_line = || all.iter().rfind(|r| r.end < cursor && r.end >= start).or_else(|| all.iter().find(|r| r.start > cursor && r.start < end));
    inside.or_else(same_line).map(|r| &sql[r.clone()])
}

/// Uma seleção com uma instrução só, sem o `;` do fim. `None`: vazia ou só comentários. Com mais de uma, vai como
/// está, e o banco recusa.
pub fn selected(sql: &str, kind: Kind) -> Option<&str> {
    let all = statements(sql, kind);
    Some(&sql[all.first()?.start..all.last()?.end])
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Danger {
    /// `update` ou `delete` que mexe em todas as linhas.
    NoWhere,
    /// `drop` ou `truncate`.
    Drop,
}

/// O que merece uma pergunta antes. É uma rede para distração, não uma barreira: uma função do banco pode fazer o
/// mesmo sem estas palavras.
pub fn danger(sql: &str, kind: Kind) -> Option<Danger> {
    let tokens = tokens(sql, kind);
    let words: Vec<(String, usize, usize)> = {
        let mut depth = 0_usize;
        let mut out = Vec::new();
        for (i, (token, _)) in tokens.iter().enumerate() {
            match token {
                Token::Open => depth += 1,
                Token::Close => depth = depth.saturating_sub(1),
                Token::Word(w) => out.push((w.to_lowercase(), depth, i)),
                _ => {}
            }
        }
        out
    };
    let first = words.first()?.0.as_str();
    if matches!(first, "drop" | "truncate") || (first == "alter" && words.iter().any(|w| w.0 == "drop")) {
        return Some(Danger::Drop);
    }
    if !matches!(first, "update" | "delete" | "with" | "explain") {
        return None;
    }
    for (n, (word, depth, at)) in words.iter().enumerate() {
        // `for update`, `on update`, `do update`, `key update` não são a instrução.
        let before = n.checked_sub(1).map(|p| words[p].0.as_str());
        let verb = matches!(word.as_str(), "update" | "delete") && !matches!(before, Some("for" | "on" | "do" | "key"));
        if !verb {
            continue;
        }
        // O `where` dela está na mesma altura de parênteses, antes de eles fecharem.
        let mut level = *depth;
        let mut found = false;
        for (token, _) in &tokens[at + 1..] {
            match token {
                Token::Open => level += 1,
                Token::Close if level == *depth => break,
                Token::Close => level -= 1,
                Token::Word(w) if level == *depth && w.eq_ignore_ascii_case("where") => {
                    found = true;
                    break;
                }
                _ => {}
            }
        }
        if !found {
            return Some(Danger::NoWhere);
        }
    }
    None
}

/// Um nome entre as aspas do banco.
pub fn quote(name: &str, kind: Kind) -> String {
    let q = if kind == Kind::Mysql { "`" } else { "\"" };
    format!("{q}{}{q}", name.replace(q, &q.repeat(2)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use Kind::{Mysql, Postgres, Sqlite};

    fn split(sql: &str, kind: Kind) -> Vec<&str> {
        statements(sql, kind).into_iter().map(|r| &sql[r]).collect()
    }

    #[test]
    fn a_semicolon_inside_something_does_not_split() {
        assert_eq!(split("select 1; select ';' ; -- fim; \n select \"a;b\" /* ; */ ;;", Postgres), ["select 1", "select ';'", "select \"a;b\""]);
        assert_eq!(split("do $$ begin x; end $$; select $1$2", Postgres), ["do $$ begin x; end $$", "select $1$2"]);
        assert_eq!(split("select $a$ $$ ; $a$; b", Postgres), ["select $a$ $$ ; $a$", "b"]);
        assert_eq!(split("select /* a /* ; */ ; */ 1; b", Postgres), ["select /* a /* ; */ ; */ 1", "b"]);
        assert_eq!(split("select 'it''s;'; b", Sqlite), ["select 'it''s;'", "b"]);
        assert_eq!(split("select [a;b]; b", Sqlite), ["select [a;b]", "b"]);
        assert_eq!(split("select 'a\\';'; select 1--1; # x;\n b", Mysql), ["select 'a\\';'", "select 1--1", "b"]);
        // No PostgreSQL a barra só escapa com o `E` antes.
        assert_eq!(split(r"select 'a\'; b", Postgres), [r"select 'a\'", "b"]);
        assert_eq!(split(r"select E'a\';'; b", Postgres), [r"select E'a\';'", "b"]);
        assert_eq!(split("select 'sem fim; b", Postgres), ["select 'sem fim; b"]);
        assert_eq!(split("-- só comentário;\n", Postgres), [""; 0]);
    }

    #[test]
    fn a_sqlite_trigger_is_one_statement() {
        let t = "create temp trigger t after insert on a begin update a set x = case when 1 then 2 end; delete from b; end";
        assert_eq!(split(&format!("{t}; select 1"), Sqlite), [t, "select 1"]);
        assert_eq!(split("begin; select 1; end", Sqlite), ["begin", "select 1", "end"]);
    }

    #[test]
    fn the_statement_under_the_cursor() {
        let sql = "select 'ação';  select 2;\n\n  select\n 3;\n\n-- nota\nselect 4";
        let at = |line, column| at_cursor(sql, Postgres, line, column);
        assert_eq!(at(1, 1), Some("select 'ação'"));
        assert_eq!(at(1, 14), Some("select 'ação'"), "entre o texto e o `;`");
        assert_eq!(at(1, 15), Some("select 'ação'"), "logo depois do `;`");
        assert_eq!(at(1, 17), Some("select 2"));
        assert_eq!(at(1, 26), Some("select 2"));
        assert_eq!(at(2, 1), None, "linha em branco");
        assert_eq!(at(3, 1), Some("select\n 3"), "no recuo");
        assert_eq!(at(4, 4), Some("select\n 3"));
        assert_eq!(at(6, 3), None, "num comentário entre duas");
        assert_eq!(at(7, 99), Some("select 4"));
        assert_eq!(at_cursor("", Postgres, 1, 1), None);
    }

    #[test]
    fn a_selection_loses_the_last_semicolon() {
        assert_eq!(selected("  select 1; \n", Postgres), Some("select 1"));
        assert_eq!(selected("select 1; select 2;", Postgres), Some("select 1; select 2"));
        assert_eq!(selected(" -- nada", Postgres), None);
    }

    #[test]
    fn what_asks_before_running() {
        for sql in [
            "delete from a",
            "update a set x = (select 1 from b where c)",
            "with v as (delete from a returning *) select * from v where 1 = 1",
            "explain analyze delete from a",
            "/* where */ delete from a -- where",
            "update a set x = 'where'",
        ] {
            assert_eq!(danger(sql, Postgres), Some(Danger::NoWhere), "{sql}");
        }
        for sql in ["drop table a", "TRUNCATE a", "alter table a drop column b"] {
            assert_eq!(danger(sql, Postgres), Some(Danger::Drop), "{sql}");
        }
        for sql in [
            "select * from a for update",
            "with v as (select 1) select * from v for no key update",
            "delete from a where id = 1",
            "update a set x = 1 where id in (select id from b)",
            "insert into a values (1) on conflict (id) do update set x = 2",
            "with v as (update a set x = 1 where id = 2 returning *) select * from v",
            "select 'drop table a'",
            "create table b (a int references c on delete cascade)",
        ] {
            assert_eq!(danger(sql, Postgres), None, "{sql}");
        }
    }

    #[test]
    fn names_are_quoted() {
        assert_eq!(quote("a\"b", Postgres), "\"a\"\"b\"");
        assert_eq!(quote("a`b", Mysql), "`a``b`");
    }
}
