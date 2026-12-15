//! Os processos do usuário (RFC 0031, o painel de execuções): quem é filho de quem, o comando, há quanto tempo
//! roda, CPU, memória, as portas em escuta e uma variável do ambiente inicial.
//!
//! Linux lê o `/proc`; macOS usa a libproc e o `sysctl(KERN_PROCARGS2)`. Nos outros sistemas, nada (lista vazia).
//! Só os processos do próprio usuário: os dos outros não são lidos (nem dariam para ler o ambiente).

use std::collections::HashMap;
use std::time::{Duration, SystemTime};

/// Um processo, como estava na hora da leitura.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proc {
    pub pid: u32,
    pub ppid: u32,
    /// O grupo de processos (para saber quem está em primeiro plano num terminal).
    pub pgid: u32,
    /// O nome curto do executável (`comm` no Linux).
    pub name: String,
    /// A linha de comando, com os argumentos separados por espaço; vazia num processo sem argumentos legíveis
    /// (um zumbi, por exemplo).
    pub cmd: String,
    pub started: SystemTime,
    /// CPU usada desde o início (usuário + sistema). A porcentagem sai da diferença entre duas leituras.
    pub cpu: Duration,
    /// Memória residente, em bytes.
    pub rss: u64,
}

impl Proc {
    /// O comando para mostrar: a linha de comando ou, sem ela, o nome entre colchetes (como o `ps`).
    pub fn label(&self) -> String {
        if self.cmd.is_empty() { format!("[{}]", self.name) } else { self.cmd.clone() }
    }
}

/// Os processos do usuário atual.
pub fn list() -> Vec<Proc> {
    imp::list()
}

/// O valor de `name` no ambiente com que `pid` começou: `Some(None)` quando ele não tem a variável, `None` quando
/// não deu para ler (sumiu, não é nosso, ou acabou de nascer e o ambiente ainda está vazio: vale tentar de novo).
/// É o ambiente inicial: uma variável mudada depois pelo próprio processo não aparece.
pub fn env_var(pid: u32, name: &str) -> Option<Option<String>> {
    let env = imp::environ(pid).filter(|e| !e.is_empty())?;
    Some(find_var(&env, name))
}

/// As portas TCP em escuta de cada um destes processos (os sem porta não aparecem). Só no Linux por enquanto.
pub fn listening_ports(pids: &[u32]) -> HashMap<u32, Vec<u16>> {
    imp::listening_ports(pids)
}

/// Manda SIGTERM (ou SIGKILL, com `force`) para `pid`. `false`: não existia, ou não é nosso.
pub fn signal(pid: u32, force: bool) -> bool {
    #[cfg(unix)]
    {
        let Ok(pid) = libc::pid_t::try_from(pid) else { return false };
        if pid <= 0 {
            return false;
        }
        let sig = if force { libc::SIGKILL } else { libc::SIGTERM };
        // SAFETY: `kill` só recebe números; um pid inválido devolve erro.
        unsafe { libc::kill(pid, sig) == 0 }
    }
    #[cfg(not(unix))]
    {
        let _ = (pid, force);
        false
    }
}

/// `NOME=valor` separados por `\0`.
fn find_var(env: &[u8], name: &str) -> Option<String> {
    let prefix = format!("{name}=");
    env.split(|b| *b == 0)
        .find_map(|entry| entry.strip_prefix(prefix.as_bytes()))
        .map(|v| String::from_utf8_lossy(v).into_owned())
}

#[cfg(target_os = "linux")]
mod imp {
    use super::Proc;
    use std::collections::HashMap;
    use std::os::unix::fs::MetadataExt;
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    pub fn list() -> Vec<Proc> {
        // SAFETY: funções sem argumentos que só leem estado do processo/sistema.
        let (uid, ticks, page) = unsafe { (libc::getuid(), libc::sysconf(libc::_SC_CLK_TCK), libc::sysconf(libc::_SC_PAGESIZE)) };
        let ticks = u64::try_from(ticks).ok().filter(|t| *t > 0).unwrap_or(100);
        let page = u64::try_from(page).ok().filter(|p| *p > 0).unwrap_or(4096);
        let boot = boot_time().unwrap_or(UNIX_EPOCH);
        let Ok(dir) = std::fs::read_dir("/proc") else { return Vec::new() };
        let mut out = Vec::new();
        for entry in dir.flatten() {
            let Some(pid) = entry.file_name().to_str().and_then(|s| s.parse::<u32>().ok()) else { continue };
            if entry.metadata().map(|m| m.uid()).ok() != Some(uid) {
                continue;
            }
            if let Some(p) = read(pid, ticks, page, boot) {
                out.push(p);
            }
        }
        out
    }

    fn boot_time() -> Option<SystemTime> {
        let stat = std::fs::read_to_string("/proc/stat").ok()?;
        let secs = stat.lines().find_map(|l| l.strip_prefix("btime "))?.trim().parse::<u64>().ok()?;
        Some(UNIX_EPOCH + Duration::from_secs(secs))
    }

    fn read(pid: u32, ticks: u64, page: u64, boot: SystemTime) -> Option<Proc> {
        let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
        let mut p = parse_stat(&stat, ticks, page, boot)?;
        p.pid = pid;
        if let Ok(raw) = std::fs::read(format!("/proc/{pid}/cmdline")) {
            p.cmd = join_args(&raw);
        }
        Some(p)
    }

    /// `pid (comm) estado ppid pgrp ...`: o `comm` pode ter espaços e parênteses, então o resto começa depois do
    /// último `)`.
    pub(super) fn parse_stat(stat: &str, ticks: u64, page: u64, boot: SystemTime) -> Option<Proc> {
        let open = stat.find('(')?;
        let close = stat.rfind(')')?;
        let name = stat.get(open + 1..close)?.to_string();
        let pid = stat[..open].trim().parse().ok()?;
        // Campos a partir do 3 (estado): índice 0 aqui é o campo 3 do `man proc`.
        let rest: Vec<&str> = stat.get(close + 1..)?.split_whitespace().collect();
        let field = |n: usize| rest.get(n - 3).and_then(|s| s.parse::<u64>().ok());
        let ppid = u32::try_from(field(4)?).ok()?;
        let pgid = u32::try_from(field(5)?).ok()?;
        let cpu_ticks = field(14)? + field(15)?;
        let start = field(22)?;
        let rss = field(24)?.saturating_mul(page);
        Some(Proc {
            pid,
            ppid,
            pgid,
            name,
            cmd: String::new(),
            started: boot + Duration::from_millis(start.saturating_mul(1000) / ticks),
            cpu: Duration::from_millis(cpu_ticks.saturating_mul(1000) / ticks),
            rss,
        })
    }

    pub(super) fn join_args(raw: &[u8]) -> String {
        let args: Vec<String> =
            raw.split(|b| *b == 0).filter(|a| !a.is_empty()).map(|a| String::from_utf8_lossy(a).into_owned()).collect();
        args.join(" ")
    }

    pub fn environ(pid: u32) -> Option<Vec<u8>> {
        std::fs::read(format!("/proc/{pid}/environ")).ok()
    }

    pub fn listening_ports(pids: &[u32]) -> HashMap<u32, Vec<u16>> {
        let mut by_inode: HashMap<u64, u16> = HashMap::new();
        for table in ["/proc/net/tcp", "/proc/net/tcp6"] {
            if let Ok(text) = std::fs::read_to_string(table) {
                by_inode.extend(parse_listening(&text));
            }
        }
        let mut out: HashMap<u32, Vec<u16>> = HashMap::new();
        if by_inode.is_empty() {
            return out;
        }
        for &pid in pids {
            let Ok(fds) = std::fs::read_dir(format!("/proc/{pid}/fd")) else { continue };
            for fd in fds.flatten() {
                let Ok(target) = std::fs::read_link(fd.path()) else { continue };
                let target = target.to_string_lossy();
                let Some(inode) = target.strip_prefix("socket:[").and_then(|s| s.strip_suffix(']')).and_then(|s| s.parse().ok())
                else {
                    continue;
                };
                if let Some(&port) = by_inode.get(&inode) {
                    let ports = out.entry(pid).or_default();
                    if !ports.contains(&port) {
                        ports.push(port);
                    }
                }
            }
            if let Some(ports) = out.get_mut(&pid) {
                ports.sort_unstable();
            }
        }
        out
    }

    /// As linhas em escuta (`st` = `0A`) de `/proc/net/tcp*`: inode → porta.
    pub(super) fn parse_listening(text: &str) -> Vec<(u64, u16)> {
        text.lines()
            .skip(1)
            .filter_map(|line| {
                let cols: Vec<&str> = line.split_whitespace().collect();
                if cols.get(3) != Some(&"0A") {
                    return None;
                }
                let port = u16::from_str_radix(cols.get(1)?.rsplit_once(':')?.1, 16).ok()?;
                let inode = cols.get(9)?.parse::<u64>().ok().filter(|i| *i != 0)?;
                Some((inode, port))
            })
            .collect()
    }
}

#[cfg(target_os = "macos")]
mod imp {
    use super::Proc;
    use std::collections::HashMap;
    use std::time::{Duration, UNIX_EPOCH};

    pub fn list() -> Vec<Proc> {
        // SAFETY: com buffer nulo, `proc_listallpids` só devolve quantos pids existem.
        let count = unsafe { libc::proc_listallpids(std::ptr::null_mut(), 0) };
        let Ok(count) = usize::try_from(count) else { return Vec::new() };
        // Folga para os que nascerem entre as duas chamadas.
        let mut pids = vec![0 as libc::pid_t; count + 64];
        let bytes = libc::c_int::try_from(pids.len() * std::mem::size_of::<libc::pid_t>()).unwrap_or(libc::c_int::MAX);
        // SAFETY: o buffer tem `bytes` bytes.
        let got = unsafe { libc::proc_listallpids(pids.as_mut_ptr().cast(), bytes) };
        let Ok(got) = usize::try_from(got) else { return Vec::new() };
        pids.truncate(got.min(pids.len()));
        // SAFETY: sem argumentos.
        let uid = unsafe { libc::getuid() };
        let (numer, denom) = timebase();
        pids.into_iter().filter(|p| *p > 0).filter_map(|p| read(p, uid, numer, denom)).collect()
    }

    /// `mach_timebase_info` declarado aqui: o do `libc` está marcado como obsoleto (manda usar o `mach2`).
    #[repr(C)]
    struct Timebase {
        numer: u32,
        denom: u32,
    }

    unsafe extern "C" {
        fn mach_timebase_info(info: *mut Timebase) -> libc::c_int;
    }

    /// Converte as unidades de `pti_total_user` (tempo absoluto do mach) em nanossegundos.
    fn timebase() -> (u64, u64) {
        let mut info = Timebase { numer: 0, denom: 0 };
        // SAFETY: preenche a estrutura passada.
        let ok = unsafe { mach_timebase_info(&mut info) } == 0;
        if ok && info.denom != 0 { (u64::from(info.numer), u64::from(info.denom)) } else { (1, 1) }
    }

    fn pidinfo<T>(pid: libc::pid_t, flavor: libc::c_int) -> Option<T> {
        let mut info: T = unsafe { std::mem::zeroed() };
        let size = libc::c_int::try_from(std::mem::size_of::<T>()).ok()?;
        // SAFETY: o buffer é um `T` de `size` bytes, o tipo que `flavor` pede.
        let got = unsafe { libc::proc_pidinfo(pid, flavor, 0, (&mut info as *mut T).cast(), size) };
        (got == size).then_some(info)
    }

    fn read(pid: libc::pid_t, uid: libc::uid_t, numer: u64, denom: u64) -> Option<Proc> {
        let bsd: libc::proc_bsdinfo = pidinfo(pid, libc::PROC_PIDTBSDINFO)?;
        if bsd.pbi_uid != uid {
            return None;
        }
        let task: Option<libc::proc_taskinfo> = pidinfo(pid, libc::PROC_PIDTASKINFO);
        let name: String = bsd.pbi_name.iter().chain(bsd.pbi_comm.iter()).map(|&c| c as u8).take_while(|&c| c != 0).map(char::from).collect();
        let name = if name.is_empty() {
            bsd.pbi_comm.iter().map(|&c| c as u8).take_while(|&c| c != 0).map(char::from).collect()
        } else {
            name
        };
        let cmd = procargs(pid).map(|(args, _)| args).unwrap_or_default();
        let cpu = task.map_or(0, |t| (t.pti_total_user + t.pti_total_system).saturating_mul(numer) / denom);
        Some(Proc {
            pid: u32::try_from(pid).ok()?,
            ppid: bsd.pbi_ppid,
            pgid: bsd.pbi_pgid,
            name,
            cmd,
            started: UNIX_EPOCH + Duration::from_secs(bsd.pbi_start_tvsec) + Duration::from_micros(bsd.pbi_start_tvusec),
            cpu: Duration::from_nanos(cpu),
            rss: task.map_or(0, |t| t.pti_resident_size),
        })
    }

    /// `KERN_PROCARGS2`: `argc` (int), o caminho do executável, `\0`s, os `argc` argumentos e depois o ambiente.
    fn procargs(pid: libc::pid_t) -> Option<(String, Vec<u8>)> {
        let mut mib = [libc::CTL_KERN, libc::KERN_PROCARGS2, pid];
        let mut size: libc::size_t = 0;
        // SAFETY: com buffer nulo, o `sysctl` só diz o tamanho.
        if unsafe { libc::sysctl(mib.as_mut_ptr(), 3, std::ptr::null_mut(), &mut size, std::ptr::null_mut(), 0) } != 0 {
            return None;
        }
        let mut buf = vec![0u8; size];
        // SAFETY: o buffer tem `size` bytes.
        if unsafe { libc::sysctl(mib.as_mut_ptr(), 3, buf.as_mut_ptr().cast(), &mut size, std::ptr::null_mut(), 0) } != 0 {
            return None;
        }
        buf.truncate(size);
        Some(super::split_procargs(&buf))
    }

    pub fn environ(pid: u32) -> Option<Vec<u8>> {
        procargs(libc::pid_t::try_from(pid).ok()?).map(|(_, env)| env)
    }

    pub fn listening_ports(_pids: &[u32]) -> HashMap<u32, Vec<u16>> {
        HashMap::new()
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
mod imp {
    use super::Proc;
    use std::collections::HashMap;

    pub fn list() -> Vec<Proc> {
        Vec::new()
    }

    pub fn environ(_pid: u32) -> Option<Vec<u8>> {
        None
    }

    pub fn listening_ports(_pids: &[u32]) -> HashMap<u32, Vec<u16>> {
        HashMap::new()
    }
}

/// O buffer do `KERN_PROCARGS2` em (argumentos juntos por espaço, ambiente separado por `\0`).
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn split_procargs(buf: &[u8]) -> (String, Vec<u8>) {
    let Some(argc) = buf.get(..4).map(|b| i32::from_ne_bytes([b[0], b[1], b[2], b[3]])) else {
        return (String::new(), Vec::new());
    };
    let mut rest = &buf[4..];
    // O caminho do executável e os `\0` de alinhamento depois dele.
    let exe_end = rest.iter().position(|b| *b == 0).unwrap_or(rest.len());
    rest = &rest[exe_end..];
    let skip = rest.iter().position(|b| *b != 0).unwrap_or(rest.len());
    rest = &rest[skip..];
    let mut args = Vec::new();
    for _ in 0..argc.max(0) {
        let end = rest.iter().position(|b| *b == 0).unwrap_or(rest.len());
        args.push(String::from_utf8_lossy(&rest[..end]).into_owned());
        rest = rest.get(end + 1..).unwrap_or_default();
    }
    (args.join(" "), rest.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_a_variable_in_an_environment_block() {
        let env = b"A=1\0IDETEA_TERMINAL=42-7\0B=\0";
        assert_eq!(find_var(env, "IDETEA_TERMINAL").as_deref(), Some("42-7"));
        assert_eq!(find_var(env, "B").as_deref(), Some(""));
        assert_eq!(find_var(env, "IDETEA"), None, "o nome inteiro, não um prefixo");
    }

    #[test]
    fn splits_procargs2() {
        let mut buf = 2i32.to_ne_bytes().to_vec();
        buf.extend_from_slice(b"/bin/sleep\0\0\0\0sleep\x0030\0A=1\0B=2\0");
        let (args, env) = split_procargs(&buf);
        assert_eq!(args, "sleep 30");
        assert_eq!(find_var(&env, "B").as_deref(), Some("2"));
        assert_eq!(split_procargs(b"x"), (String::new(), Vec::new()));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn parses_stat_with_spaces_and_parens_in_the_name() {
        let boot = std::time::UNIX_EPOCH + Duration::from_secs(1000);
        let stat = "123 (my (weird) proc) S 45 67 67 0 -1 4194304 1 0 0 0 150 50 0 0 20 0 1 0 500 1000 10 0 0 0";
        let p = imp::parse_stat(stat, 100, 4096, boot).expect("stat");
        assert_eq!((p.pid, p.ppid, p.pgid), (123, 45, 67));
        assert_eq!(p.name, "my (weird) proc");
        assert_eq!(p.cpu, Duration::from_secs(2));
        assert_eq!(p.started, boot + Duration::from_secs(5));
        assert_eq!(p.rss, 10 * 4096);
        assert_eq!(imp::join_args(b"cargo\0test\0-p\0x\0"), "cargo test -p x");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn parses_listening_sockets() {
        let text = "  sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode\n\
           0: 0100007F:1F90 00000000:0000 0A 00000000:00000000 00:00000000 00000000  1000        0 555 1 0\n\
           1: 0100007F:A000 0100007F:1F90 01 00000000:00000000 00:00000000 00000000  1000        0 556 1 0\n";
        assert_eq!(imp::parse_listening(text), vec![(555, 8080)]);
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn sees_a_child_with_its_command_and_environment() {
        let mut child = std::process::Command::new("sleep").arg("30").env("TEA_PROCS_TEST", "sim").spawn().expect("sleep");
        let me = std::process::id();
        let found = list().into_iter().find(|p| p.pid == child.id());
        let _ = child.kill();
        let _ = child.wait();
        let p = found.expect("o filho aparece na lista");
        assert_eq!(p.ppid, me);
        assert_eq!(p.cmd, "sleep 30");
        assert!(p.started <= SystemTime::now());
        assert!(list().iter().any(|p| p.pid == me), "o próprio processo também");
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn reads_the_initial_environment_and_signals() {
        let mut child = std::process::Command::new("sleep").arg("30").env("TEA_PROCS_TEST", "sim").spawn().expect("sleep");
        // Logo depois do spawn o ambiente pode vir vazio (`None`) ou ainda ser o do pai, sem a variável: entre o
        // fork e o fim do `execve` o filho usa a memória do pai. Com a máquina ocupada (todos os testes juntos, o CI
        // em ARM), demora.
        let want = Some(Some("sim".to_string()));
        let mut value = None;
        for _ in 0..500 {
            value = env_var(child.id(), "TEA_PROCS_TEST");
            if value == want {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let other = env_var(child.id(), "TEA_PROCS_NOPE");
        assert!(signal(child.id(), false), "SIGTERM");
        let status = child.wait().expect("wait");
        assert_eq!(value, want);
        assert_eq!(other, Some(None));
        assert!(!status.success());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn finds_our_listening_port() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
        let port = listener.local_addr().expect("addr").port();
        let me = std::process::id();
        let ports = listening_ports(&[me]);
        assert!(ports.get(&me).is_some_and(|p| p.contains(&port)), "{ports:?} sem {port}");
    }
}
