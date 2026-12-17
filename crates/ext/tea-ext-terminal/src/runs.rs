//! O painel de execuções (RFC 0031): o que cada terminal está rodando.
//!
//! A base é a árvore de processos: tudo o que um terminal dispara é descendente do programa dele. Quem se desgruda
//! da árvore (`nohup … &`, `setsid`, um daemon) ainda leva no ambiente o `IDETEA_TERMINAL` da aba, e é achado por
//! ele ("fora da árvore"). Um processo com o valor de uma aba desta IDE que já fechou vai para "de terminais
//! fechados".
//!
//! [`build`] monta o retrato a partir de uma lista de processos (puro, testável); [`Sampler`] lê o sistema e guarda
//! o que precisa entre uma leitura e outra (a CPU anterior, o ambiente de cada processo, lido uma vez).

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime};

use tea_core::procs::{self, Proc};

use crate::tab_commands::{self, Note};

/// Um terminal da IDE, como o painel o vê.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Root {
    /// O id do terminal na extensão.
    pub term: u64,
    /// O processo do terminal (o shell, ou o script da tarefa/agente).
    pub pid: u32,
    /// O `IDETEA_TERMINAL` que ele recebeu.
    pub hook: String,
    /// Tarefa ou agente: o processo é o script da IDE, e o que interessa é o comando dentro dele.
    pub wrapped: bool,
}

/// Uma linha do painel: um processo.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub pid: u32,
    /// Junto com o pid, diz que é o mesmo processo (um pid pode ser reaproveitado).
    pub started: SystemTime,
    /// Recuo na árvore (0: filho direto do programa do terminal).
    pub depth: usize,
    pub cmd: String,
    pub age: Duration,
    /// Porcentagem de um núcleo desde a leitura anterior (`None` na primeira).
    pub cpu: Option<f32>,
    pub rss: u64,
    pub ports: Vec<u16>,
    /// O que o agente disse ao pedir este comando (hook `PreToolUse`, ver [`crate::tab_commands`]); com ela, `cmd`
    /// é o comando do agente, não a linha do shell que o embrulha.
    pub about: Option<String>,
}

impl Row {
    pub fn key(&self) -> (u32, SystemTime) {
        (self.pid, self.started)
    }
}

/// O que um terminal está rodando.
#[derive(Debug, Clone, PartialEq)]
pub struct Group {
    /// `None`: processos de terminais desta IDE que já fecharam.
    pub term: Option<u64>,
    /// O programa principal (o comando de uma tarefa ou agente); `None` num shell ou num script que já terminou o
    /// comando.
    pub head: Option<Row>,
    pub rows: Vec<Row>,
    /// Os que saíram da árvore e ainda levam o `IDETEA_TERMINAL` deste terminal.
    pub outside: Vec<Row>,
    /// Memória do grupo todo (programa principal, linhas e fora da árvore).
    pub rss: u64,
}

impl Group {
    /// As linhas de cima (as que "Parar tudo" para): filhos diretos e os de cima de fora da árvore.
    pub fn tops(&self) -> Vec<(u32, SystemTime)> {
        self.rows.iter().chain(&self.outside).filter(|r| r.depth == 0).map(Row::key).collect()
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Snapshot {
    pub groups: Vec<Group>,
    /// Quantas execuções há (as linhas de cima de todos os grupos), para a barra de status.
    pub count: usize,
    /// Com CPU, portas e o "fora da árvore" lidos (o painel na tela); sem, só a contagem pela árvore.
    pub detail: bool,
    /// As notas dos agentes que casaram com um processo nesta leitura.
    pub notes_used: Vec<PathBuf>,
}

impl Snapshot {
    pub fn find(&self, key: (u32, SystemTime)) -> Option<&Row> {
        self.groups.iter().flat_map(|g| g.head.iter().chain(&g.rows).chain(&g.outside)).find(|r| r.key() == key)
    }

    /// Os descendentes de `key` (linhas logo abaixo dela com recuo maior), ela inclusa.
    pub fn subtree(&self, key: (u32, SystemTime)) -> Vec<(u32, SystemTime)> {
        for g in &self.groups {
            for list in [&g.rows, &g.outside] {
                if let Some(i) = list.iter().position(|r| r.key() == key) {
                    let depth = list[i].depth;
                    let below = list[i + 1..].iter().take_while(|r| r.depth > depth);
                    return std::iter::once(&list[i]).chain(below).map(Row::key).collect();
                }
            }
        }
        vec![key]
    }
}

/// O que [`build`] precisa saber de cada processo além da lista.
pub struct Extra<'a> {
    pub now: SystemTime,
    /// A CPU desde a leitura anterior.
    pub cpu: &'a dyn Fn(&Proc) -> Option<f32>,
    /// O `IDETEA_TERMINAL` do processo (`None` sem ler o ambiente).
    pub hook: &'a mut dyn FnMut(&Proc) -> Option<String>,
    pub ports: &'a HashMap<u32, Vec<u16>>,
    /// As notas dos agentes (o motivo de cada comando), as mais antigas primeiro.
    pub notes: &'a [Note],
}

/// Monta o retrato. `ide` é o pid desta IDE: um valor de `IDETEA_TERMINAL` com ele e sem terminal aberto é de um
/// terminal que fechou.
pub fn build(roots: &[Root], ide: u32, list: &[Proc], extra: Extra) -> Snapshot {
    let mut children: HashMap<u32, Vec<&Proc>> = HashMap::new();
    for p in list {
        if p.pid != p.ppid {
            children.entry(p.ppid).or_default().push(p);
        }
    }
    for kids in children.values_mut() {
        kids.sort_by_key(|p| (p.started, p.pid));
    }
    let by_pid: HashMap<u32, &Proc> = list.iter().map(|p| (p.pid, p)).collect();
    let row = |p: &Proc, depth: usize| Row {
        pid: p.pid,
        started: p.started,
        depth,
        cmd: p.label(),
        age: extra.now.duration_since(p.started).unwrap_or_default(),
        cpu: (extra.cpu)(p),
        rss: p.rss,
        ports: extra.ports.get(&p.pid).cloned().unwrap_or_default(),
        about: None,
    };

    let mut in_tree: HashSet<u32> = HashSet::new();
    let mut groups = Vec::new();
    for root in roots {
        let Some(&top) = by_pid.get(&root.pid) else {
            groups.push(Group { term: Some(root.term), head: None, rows: Vec::new(), outside: Vec::new(), rss: 0 });
            continue;
        };
        mark(top, &children, &mut in_tree);
        let mut head = top;
        if root.wrapped {
            // O script da IDE roda o comando num subshell (`( eval "$1" )`), com a mesma linha de comando.
            while head.cmd == top.cmd {
                match children.get(&head.pid).map(Vec::as_slice) {
                    Some([only]) => head = only,
                    _ => break,
                }
            }
        }
        let mut rows = Vec::new();
        walk(head, 0, &children, &mut |p, d| rows.push(row(p, d)));
        let head = (root.wrapped && head.cmd != top.cmd).then(|| row(head, 0));
        let rss = head.as_ref().map_or(0, |h| h.rss) + rows.iter().map(|r| r.rss).sum::<u64>();
        groups.push(Group { term: Some(root.term), head, rows, outside: Vec::new(), rss });
    }

    // Fora da árvore: pelo ambiente, só dos que não estão em nenhuma.
    let hooks: HashMap<&str, usize> = roots.iter().enumerate().map(|(i, r)| (r.hook.as_str(), i)).collect();
    let mut outside: HashMap<Option<usize>, HashSet<u32>> = HashMap::new();
    for p in list {
        if in_tree.contains(&p.pid) || p.pid == ide {
            continue;
        }
        let Some(value) = (extra.hook)(p) else { continue };
        let slot = match hooks.get(value.as_str()) {
            Some(&i) => Some(i),
            None if crate::tab_hooks::owner_and_id(&value).is_some_and(|(owner, _)| owner == ide) => None,
            None => continue,
        };
        outside.entry(slot).or_default().insert(p.pid);
    }
    let mut closed = None;
    for (slot, pids) in outside {
        let mut rows = Vec::new();
        let mut tops: Vec<&Proc> = pids.iter().filter_map(|pid| by_pid.get(pid).copied()).filter(|p| !pids.contains(&p.ppid)).collect();
        tops.sort_by_key(|p| (p.started, p.pid));
        for top in tops {
            walk_within(top, 0, &children, &pids, &mut |p, d| rows.push(row(p, d)));
        }
        let rss: u64 = rows.iter().map(|r| r.rss).sum();
        match slot {
            Some(i) => {
                groups[i].rss += rss;
                groups[i].outside = rows;
            }
            None => closed = Some(Group { term: None, head: None, rows: Vec::new(), outside: rows, rss }),
        }
    }
    groups.extend(closed);
    let mut notes_used = Vec::new();
    for (root, g) in roots.iter().zip(groups.iter_mut()) {
        for note in extra.notes.iter().filter(|n| n.value == root.hook) {
            if let Some(r) = g.rows.iter_mut().chain(g.outside.iter_mut()).find(|r| r.about.is_none() && note_fits(note, r)) {
                r.cmd = note.command.trim().to_string();
                r.about = Some(note.description.clone().unwrap_or_default());
                notes_used.push(note.path.clone());
            }
        }
    }
    let count = groups.iter().map(|g| g.tops().len()).sum();
    Snapshot { groups, count, detail: false, notes_used }
}

/// O hook roda antes do processo nascer: um processo mais velho que a nota não é dela (a folga cobre relógios com
/// resolução diferente).
const NOTE_SLACK: Duration = Duration::from_secs(2);

fn note_fits(note: &Note, r: &Row) -> bool {
    r.started + NOTE_SLACK >= note.at && tab_commands::in_cmdline(&r.cmd, &note.command)
}

fn mark(p: &Proc, children: &HashMap<u32, Vec<&Proc>>, seen: &mut HashSet<u32>) {
    if !seen.insert(p.pid) {
        return;
    }
    for c in children.get(&p.pid).into_iter().flatten() {
        mark(c, children, seen);
    }
}

/// Os descendentes de `p` (sem ele), em pré-ordem.
fn walk(p: &Proc, depth: usize, children: &HashMap<u32, Vec<&Proc>>, out: &mut dyn FnMut(&Proc, usize)) {
    for c in children.get(&p.pid).into_iter().flatten() {
        out(c, depth);
        walk(c, depth + 1, children, out);
    }
}

/// `p` e os descendentes dele que estão em `within`, em pré-ordem.
fn walk_within(
    p: &Proc,
    depth: usize,
    children: &HashMap<u32, Vec<&Proc>>,
    within: &HashSet<u32>,
    out: &mut dyn FnMut(&Proc, usize),
) {
    out(p, depth);
    for c in children.get(&p.pid).into_iter().flatten().filter(|c| within.contains(&c.pid)) {
        walk_within(c, depth + 1, children, within, out);
    }
}

/// Antes disto de vida, o ambiente lido de um processo não vai para o cache (ver [`Sampler::sample`]).
const ENV_SETTLED: Duration = Duration::from_secs(3);

/// Lê o sistema e guarda o que precisa entre as leituras.
#[derive(Default)]
pub struct Sampler {
    /// CPU acumulada de cada processo na leitura anterior, e quando.
    last: HashMap<(u32, SystemTime), (Duration, Instant)>,
    /// O `IDETEA_TERMINAL` de cada processo (o ambiente inicial não muda: lido uma vez).
    hooks: HashMap<(u32, SystemTime), Option<String>>,
    /// A raiz do projeto, de onde lê as notas dos agentes (`None`: sem notas).
    notes_root: Option<PathBuf>,
    /// As notas que já casaram com um processo: quando ele some, a nota é apagada.
    notes_seen: HashSet<PathBuf>,
}

/// Uma nota que nunca casou é apagada depois disto (o comando pode esperar a sua permissão antes de nascer).
const NOTE_UNUSED: Duration = Duration::from_secs(600);

impl Sampler {
    /// Lê também as notas dos agentes em `root` (ver [`crate::tab_commands`]).
    pub fn with_notes(root: PathBuf) -> Self {
        Self { notes_root: Some(root), ..Self::default() }
    }

    pub fn sample(&mut self, roots: &[Root], ide: u32, detail: bool) -> Snapshot {
        let list = procs::list();
        let at = Instant::now();
        let ports = if detail { procs::listening_ports(&list.iter().map(|p| p.pid).collect::<Vec<_>>()) } else { HashMap::new() };
        let last = &self.last;
        let cpu = |p: &Proc| {
            let (before, when) = last.get(&(p.pid, p.started))?;
            let secs = at.duration_since(*when).as_secs_f32();
            (secs > 0.0).then(|| p.cpu.saturating_sub(*before).as_secs_f32() / secs * 100.0)
        };
        let now = SystemTime::now();
        let hooks = &mut self.hooks;
        let mut hook = |p: &Proc| -> Option<String> {
            if let Some(known) = hooks.get(&(p.pid, p.started)) {
                return known.clone();
            }
            // `None` de `env_var`: ainda não deu para ler; tenta na próxima.
            let read = procs::env_var(p.pid, crate::tab_hooks::ENV)?;
            // Um processo que acabou de nascer pode ainda mostrar o ambiente do pai (antes do `execve` terminar):
            // só guarda depois de uns segundos de vida.
            if now.duration_since(p.started).unwrap_or_default() >= ENV_SETTLED {
                hooks.insert((p.pid, p.started), read.clone());
            }
            read
        };
        let mut no_hook = |_: &Proc| None;
        let hook: &mut dyn FnMut(&Proc) -> Option<String> = if detail { &mut hook } else { &mut no_hook };
        let notes = self.notes_root.as_deref().map(tab_commands::read).unwrap_or_default();
        let mut snap = build(roots, ide, &list, Extra { now, cpu: &cpu, hook, ports: &ports, notes: &notes });
        snap.detail = detail;
        self.tidy_notes(&notes, &snap.notes_used, roots, ide, now);
        let alive: HashSet<(u32, SystemTime)> = list.iter().map(|p| (p.pid, p.started)).collect();
        self.hooks.retain(|k, _| alive.contains(k));
        self.last = list.iter().map(|p| ((p.pid, p.started), (p.cpu, at))).collect();
        snap
    }
}

impl Sampler {
    /// Apaga as notas desta IDE (ou de uma que já fechou) cujo processo terminou, ou que nunca casaram.
    fn tidy_notes(&mut self, notes: &[Note], used: &[PathBuf], roots: &[Root], ide: u32, now: SystemTime) {
        let used: HashSet<&PathBuf> = used.iter().collect();
        let ours = |value: &str| {
            roots.iter().any(|r| r.hook == value)
                || crate::tab_hooks::owner_and_id(value).is_some_and(|(owner, _)| owner == ide || !crate::agents::alive(owner))
        };
        for n in notes {
            if used.contains(&n.path) || !ours(&n.value) {
                continue;
            }
            if self.notes_seen.contains(&n.path) || now.duration_since(n.at).unwrap_or_default() > NOTE_UNUSED {
                let _ = std::fs::remove_file(&n.path);
            }
        }
        self.notes_seen.retain(|p| p.exists());
        self.notes_seen.extend(used.into_iter().cloned());
    }
}

/// Manda o sinal para cada processo da lista que ainda é o mesmo (pid e início). Devolve quantos receberam.
pub fn signal_all(keys: &[(u32, SystemTime)], force: bool) -> usize {
    let alive: HashSet<(u32, SystemTime)> = procs::list().into_iter().map(|p| (p.pid, p.started)).collect();
    keys.iter().filter(|k| alive.contains(k)).filter(|(pid, _)| procs::signal(*pid, force)).count()
}

/// `1,2 GB`, `640 MB`, `22 MB`.
pub fn bytes(n: u64) -> String {
    const MB: f64 = 1024.0 * 1024.0;
    let mb = n as f64 / MB;
    if mb >= 1024.0 { format!("{:.1} GB", mb / 1024.0) } else { format!("{mb:.0} MB") }
}

/// `0:42`, `12:03`, `3:10:05`.
pub fn age(d: Duration) -> String {
    let s = d.as_secs();
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::UNIX_EPOCH;

    fn p(pid: u32, ppid: u32, cmd: &str, rss_mb: u64) -> Proc {
        Proc {
            pid,
            ppid,
            pgid: pid,
            name: cmd.split(' ').next().unwrap_or_default().to_string(),
            cmd: cmd.to_string(),
            started: UNIX_EPOCH + Duration::from_secs(u64::from(pid)),
            cpu: Duration::ZERO,
            rss: rss_mb * 1024 * 1024,
        }
    }

    fn snap(roots: &[Root], list: &[Proc], env: &[(u32, &str)]) -> Snapshot {
        let env: HashMap<u32, String> = env.iter().map(|(p, v)| (*p, v.to_string())).collect();
        let mut hook = |p: &Proc| env.get(&p.pid).cloned();
        let ports = HashMap::from([(30, vec![5173])]);
        build(roots, 1, list, Extra { now: UNIX_EPOCH + Duration::from_secs(100), cpu: &|_| None, hook: &mut hook, ports: &ports, notes: &[] })
    }

    fn root(term: u64, pid: u32, wrapped: bool) -> Root {
        Root { term, pid, hook: format!("1-{term}"), wrapped }
    }

    #[test]
    fn an_agents_note_names_its_shell() {
        let wrapper = "zsh -c source snap.sh && eval 'cargo test -p x' && pwd -P";
        let list = [p(10, 1, "claude", 300), p(20, 10, wrapper, 5), p(21, 20, "cargo test -p x", 100), p(22, 10, "zsh -c eval 'ls'", 1)];
        let note = |name: &str, value: &str, command: &str, about: Option<&str>, at: u64| Note {
            path: PathBuf::from(name),
            value: value.into(),
            command: command.into(),
            description: about.map(str::to_string),
            at: UNIX_EPOCH + Duration::from_secs(at),
        };
        let notes = [
            note("a", "1-7", "cargo test -p x", Some("Run the tests"), 19),
            // Escrita depois de o processo nascer: não é dele.
            note("b", "1-7", "ls", Some("List"), 40),
            // De outra aba.
            note("c", "1-8", "cargo test -p x", Some("Other tab"), 19),
        ];
        let mut hook = |_: &Proc| None;
        let s = build(&[root(7, 10, true)], 1, &list, Extra {
            now: UNIX_EPOCH + Duration::from_secs(100),
            cpu: &|_| None,
            hook: &mut hook,
            ports: &HashMap::new(),
            notes: &notes,
        });
        let rows = &s.groups[0].rows;
        assert_eq!((rows[0].pid, rows[0].cmd.as_str(), rows[0].about.as_deref()), (20, "cargo test -p x", Some("Run the tests")));
        assert_eq!(rows[1].about, None, "a nota casa com um processo só: o de cima");
        assert_eq!(rows[2].about, None);
        assert_eq!(s.notes_used, vec![PathBuf::from("a")]);
    }

    #[test]
    fn a_shell_shows_its_children_as_a_tree() {
        let list = [p(10, 1, "zsh", 5), p(20, 10, "cargo test", 100), p(21, 20, "tea_tests", 200), p(30, 10, "npm run dev", 50)];
        let s = snap(&[root(7, 10, false)], &list, &[]);
        let g = &s.groups[0];
        assert_eq!(g.term, Some(7));
        assert_eq!(g.head, None, "num shell, o shell é o próprio grupo");
        let rows: Vec<(&str, usize)> = g.rows.iter().map(|r| (r.cmd.as_str(), r.depth)).collect();
        assert_eq!(rows, [("cargo test", 0), ("tea_tests", 1), ("npm run dev", 0)]);
        assert_eq!(g.rows[2].ports, [5173]);
        assert_eq!(g.rows[0].age, Duration::from_secs(80));
        assert_eq!(g.rss, 350 * 1024 * 1024, "sem o shell");
        assert_eq!(s.count, 2);
        assert_eq!(g.tops().len(), 2);
    }

    #[test]
    fn an_agent_skips_the_ide_script() {
        let script = "sh -c trap true INT sh claude";
        let list = [p(10, 1, script, 1), p(11, 10, script, 1), p(12, 11, "claude", 300), p(13, 12, "zsh -c cargo build", 2)];
        let s = snap(&[root(3, 10, true)], &list, &[]);
        let g = &s.groups[0];
        assert_eq!(g.head.as_ref().map(|h| h.cmd.as_str()), Some("claude"));
        assert_eq!(g.rows.iter().map(|r| r.cmd.as_str()).collect::<Vec<_>>(), ["zsh -c cargo build"]);
        // O comando acabou e o script espera o Enter: sem cabeça.
        let s = snap(&[root(3, 10, true)], &[p(10, 1, script, 1)], &[]);
        assert_eq!((s.groups[0].head.clone(), s.count), (None, 0));
    }

    #[test]
    fn processes_that_left_the_tree_are_found_by_the_tab_variable() {
        let list = [
            p(10, 1, "zsh", 5),
            p(40, 1, "vite --port 5174", 150),
            p(41, 40, "esbuild", 10),
            // De uma aba desta IDE que já fechou, e de outra IDE: este fica, aquele não.
            p(50, 1, "python -m http.server", 20),
            p(60, 1, "other", 20),
            // Ainda na árvore: o ambiente não conta.
            p(20, 10, "sleep 9", 1),
        ];
        let env = [(40, "1-7"), (41, "1-7"), (50, "1-99"), (60, "2-7"), (20, "1-7")];
        let s = snap(&[root(7, 10, false)], &list, &env);
        let g = &s.groups[0];
        assert_eq!(g.rows.iter().map(|r| r.pid).collect::<Vec<_>>(), [20]);
        assert_eq!(g.outside.iter().map(|r| (r.pid, r.depth)).collect::<Vec<_>>(), [(40, 0), (41, 1)]);
        let closed = &s.groups[1];
        assert_eq!(closed.term, None);
        assert_eq!(closed.outside.iter().map(|r| r.pid).collect::<Vec<_>>(), [50]);
        assert_eq!(s.groups.len(), 2, "o da outra IDE não aparece");
        assert_eq!(s.count, 3);
        assert_eq!(s.subtree((40, list[1].started)), [(40, list[1].started), (41, list[2].started)]);
    }

    #[test]
    fn a_terminal_without_a_process_is_an_empty_group() {
        let s = snap(&[root(7, 99, false)], &[p(10, 1, "zsh", 1)], &[]);
        assert_eq!((s.groups.len(), s.groups[0].rows.len(), s.count), (1, 0, 0));
    }

    #[test]
    fn formats_sizes_and_ages() {
        assert_eq!(bytes(640 * 1024 * 1024), "640 MB");
        assert_eq!(bytes(1229 * 1024 * 1024), "1.2 GB");
        assert_eq!(age(Duration::from_secs(42)), "0:42");
        assert_eq!(age(Duration::from_secs(3 * 3600 + 10 * 60 + 5)), "3:10:05");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn samples_a_real_child_and_stops_it() {
        let mut child = std::process::Command::new("sleep").arg("30").spawn().expect("sleep");
        let me = std::process::id();
        let roots = [Root { term: 1, pid: me, hook: "x".into(), wrapped: false }];
        let mut sampler = Sampler::default();
        let s = sampler.sample(&roots, 0, true);
        let row = s.groups[0].rows.iter().find(|r| r.pid == child.id()).cloned().expect("o filho");
        assert_eq!(row.cmd, "sleep 30");
        assert_eq!(row.cpu, None, "sem leitura anterior");
        let again = sampler.sample(&roots, 0, true);
        assert!(again.find(row.key()).is_some_and(|r| r.cpu.is_some()));
        assert_eq!(signal_all(&[row.key()], false), 1);
        assert!(!child.wait().expect("wait").success());
        assert_eq!(signal_all(&[row.key()], false), 0, "já saiu");
    }
}
