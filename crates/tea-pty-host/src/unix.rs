//! O host e o cliente no Linux e no macOS.

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::io::{BufRead, BufReader, Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

use alacritty_terminal::event::{OnResize, WindowSize};
use alacritty_terminal::tty::{self, ChildEvent, EventedPty, Pty};
use serde_json::{Value, json};

use crate::{BUFFER, VERSION};

/// Quanto o host espera um cliente lento antes de desligá-lo (o terminal não para por causa dele).
const WRITE_TIMEOUT: Duration = Duration::from_secs(2);

/// De quanto em quanto tempo ver quem passou do `expire`.
const SWEEP: Duration = Duration::from_secs(1);

/// Um host deste usuário, visto de fora: o que o `hello` dele diz e os terminais de um projeto.
#[derive(Debug, Clone)]
pub struct HostView {
    pub path: PathBuf,
    /// A versão do protocolo que ele fala (`None`: não respondeu ao `hello`).
    pub protocol: Option<u64>,
    pub pid: Option<u64>,
    /// A versão da IDE de que ele veio.
    pub ide: String,
    /// Os terminais do projeto, como o `list` os descreve (vazio se ele não entendeu o pedido).
    pub terminals: Vec<Value>,
}

/// Olha o host em `path` sem subir um: `None` se ninguém atende.
fn view(path: &Path, project: &Path) -> Option<HostView> {
    let mut client = Client::connect(path).ok()?;
    let hello = client.request(&json!({"op": "hello"})).unwrap_or_default();
    let list = client.request(&json!({"op": "list", "project": project})).unwrap_or_default();
    Some(HostView {
        path: path.to_path_buf(),
        protocol: hello["version"].as_u64(),
        pid: hello["pid"].as_u64(),
        ide: hello["ide"].as_str().unwrap_or_default().to_string(),
        terminals: list["terminals"].as_array().cloned().unwrap_or_default(),
    })
}

/// O host desta versão do protocolo, com os terminais de `project`, sem subir um para olhar. `None`: nenhum rodando.
pub fn current(project: &Path) -> Option<HostView> {
    view(&socket_path().ok()?, project)
}

/// Os terminais de `project` no host desta versão (como o `list` os descreve). `None`: nenhum host rodando.
pub fn terminals(project: &Path) -> Option<Vec<Value>> {
    current(project).map(|h| h.terminals)
}

/// Os hosts de outras versões do protocolo que ainda rodam (uma IDE atualizada com terminais vivos no host de antes),
/// com os terminais de `project`. Esta IDE não os religa; eles terminam sozinhos.
pub fn other_hosts(project: &Path) -> Vec<HostView> {
    match socket_dir() {
        Ok(dir) => others_in(&dir, &socket_name(VERSION), project),
        Err(_) => Vec::new(),
    }
}

fn others_in(dir: &Path, ours: &str, project: &Path) -> Vec<HostView> {
    let Ok(entries) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut names: Vec<String> = entries
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| n.starts_with("pty-host") && n.ends_with(".sock") && n != ours)
        .collect();
    names.sort();
    names.iter().filter_map(|n| view(&dir.join(n), project)).collect()
}

/// O nome do socket do host que fala a versão `version` do protocolo. A 1 fica em `pty-host.sock` (o nome de
/// antes de haver outra); as seguintes, em `pty-host-v<N>.sock`, ao lado: um host novo não briga com o antigo.
pub fn socket_name(version: u64) -> String {
    if version <= 1 { "pty-host.sock".to_string() } else { format!("pty-host-v{version}.sock") }
}

/// O socket do host: `$XDG_RUNTIME_DIR/idetea/pty-host.sock`, senão `/tmp/idetea-<uid>/pty-host.sock` (com outra
/// versão do protocolo, outro nome: [`socket_name`]). A pasta é criada com 0700; uma que já existe precisa ser do
/// usuário e não aberta para mais ninguém.
pub fn socket_path() -> Result<PathBuf, String> {
    Ok(socket_dir()?.join(socket_name(VERSION)))
}

fn socket_dir() -> Result<PathBuf, String> {
    let uid = unsafe { libc::getuid() };
    let dir = match std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).filter(|p| p.is_absolute()) {
        Some(run) => run.join("idetea"),
        None => std::env::temp_dir().join(format!("idetea-{uid}")),
    };
    private_dir(&dir)?;
    Ok(dir)
}

fn private_dir(dir: &Path) -> Result<(), String> {
    if !dir.exists() {
        std::fs::DirBuilder::new().recursive(true).mode(0o700).create(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let meta = std::fs::symlink_metadata(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let uid = unsafe { libc::getuid() };
    if !meta.is_dir() || meta.uid() != uid {
        return Err(format!("{}: não é uma pasta deste usuário", dir.display()));
    }
    if meta.permissions().mode() & 0o077 != 0 {
        std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700)).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    Ok(())
}

/// O uid de quem está do outro lado do socket.
fn peer_uid(stream: &UnixStream) -> Option<u32> {
    let fd = stream.as_raw_fd();
    #[cfg(any(target_os = "linux", target_os = "android"))]
    unsafe {
        let mut cred: libc::ucred = std::mem::zeroed();
        let mut len = std::mem::size_of::<libc::ucred>() as libc::socklen_t;
        let r = libc::getsockopt(fd, libc::SOL_SOCKET, libc::SO_PEERCRED, (&raw mut cred).cast(), &mut len);
        (r == 0).then_some(cred.uid)
    }
    #[cfg(not(any(target_os = "linux", target_os = "android")))]
    unsafe {
        let (mut uid, mut gid) = (0, 0);
        (libc::getpeereid(fd, &mut uid, &mut gid) == 0).then_some(uid)
    }
}

/// Um terminal do host.
struct Term {
    project: String,
    /// O nome que a IDE deu (o da aba), para listar sem mostrar o comando cru.
    title: String,
    /// O `IDETEA_TERMINAL` que o programa recebeu: quem religar um órfão sabe com que valor os hooks dele gravam.
    hook: String,
    program: String,
    args: Vec<String>,
    pid: u32,
    /// O tamanho do PTY agora (colunas, linhas): quem religa reproduz o guardado nesse tamanho.
    size: (u16, u16),
    /// `None` rodando; `Some(code)` terminou (`code` pode faltar).
    exited: Option<Option<i32>>,
    buffer: VecDeque<u8>,
    /// A conexão ligada agora, para onde vai a saída ao vivo.
    client: Option<UnixStream>,
    /// Para escrever no terminal e redimensionar. `None` depois do `kill`.
    pty: Option<Pty>,
    /// Encerrar depois deste tempo sem nenhuma conexão ligada (`expire_secs` no `spawn`; `None`: nunca).
    expire: Option<Duration>,
    /// Desde quando está sem conexão ligada (visto pela última varredura, [`sweep`]).
    alone_since: Option<SystemTime>,
}

impl Term {
    fn push(&mut self, bytes: &[u8]) {
        self.buffer.extend(bytes);
        let extra = self.buffer.len().saturating_sub(BUFFER);
        self.buffer.drain(..extra);
        if let Some(c) = &mut self.client
            && c.write_all(bytes).is_err()
        {
            self.client = None;
        }
    }

    fn info(&self, id: u64) -> Value {
        json!({"id": id, "project": self.project, "title": self.title, "hook": self.hook, "program": self.program, "args": self.args, "pid": self.pid,
               "running": self.exited.is_none(), "code": self.exited.flatten(), "attached": self.client.is_some(),
               "cols": self.size.0, "rows": self.size.1})
    }
}

#[derive(Default)]
struct State {
    next: u64,
    terms: BTreeMap<u64, Arc<Mutex<Term>>>,
}

type Shared = Arc<Mutex<State>>;

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Roda o host em `path` até ficar `idle` sem terminal rodando e sem conexão. Recusa se outro host já responde
/// nesse socket; um socket que ninguém atende (de um host que morreu) é trocado.
pub fn serve(path: &Path, idle: Duration) -> Result<(), String> {
    if path.exists() {
        if UnixStream::connect(path).is_ok() {
            return Err(format!("{}: já há um host rodando", path.display()));
        }
        let _ = std::fs::remove_file(path);
    }
    let listener = UnixListener::bind(path).map_err(|e| format!("{}: {e}", path.display()))?;
    // O socket deste host (outro host pode ter trocado o arquivo; aí não é este que apaga).
    let ours = std::fs::metadata(path).map(|m| m.ino()).ok();
    let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
    listener.set_nonblocking(true).map_err(|e| e.to_string())?;
    let state: Shared = Arc::default();
    let conns = Arc::new(AtomicUsize::new(0));
    let mut quiet_since = Instant::now();
    let mut swept = Instant::now();
    loop {
        if swept.elapsed() >= SWEEP {
            swept = Instant::now();
            sweep(&state, SystemTime::now());
        }
        match listener.accept() {
            Ok((stream, _)) => {
                let _ = stream.set_nonblocking(false);
                if peer_uid(&stream) != Some(unsafe { libc::getuid() }) {
                    continue;
                }
                let (state, conns) = (state.clone(), conns.clone());
                conns.fetch_add(1, Ordering::SeqCst);
                std::thread::spawn(move || {
                    connection(stream, &state);
                    conns.fetch_sub(1, Ordering::SeqCst);
                });
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => std::thread::sleep(Duration::from_millis(100)),
            Err(e) => return Err(e.to_string()),
        }
        let running = lock(&state).terms.values().any(|t| lock(t).exited.is_none());
        if running || conns.load(Ordering::SeqCst) > 0 {
            quiet_since = Instant::now();
        } else if quiet_since.elapsed() >= idle {
            break;
        }
        // O socket foi apagado ou trocado por outro host: ninguém novo chega aqui, e este sai quando esvaziar.
        if std::fs::metadata(path).map(|m| m.ino()).ok() != ours && !running && conns.load(Ordering::SeqCst) == 0 {
            break;
        }
    }
    if std::fs::metadata(path).map(|m| m.ino()).ok() == ours {
        let _ = std::fs::remove_file(path);
    }
    Ok(())
}

/// Uma conexão: pedidos em JSON até um `attach`, que a transforma na conexão do terminal.
fn connection(stream: UnixStream, state: &Shared) {
    let Ok(read) = stream.try_clone() else { return };
    let mut reader = BufReader::new(read);
    let mut out = stream;
    let mut line = String::new();
    loop {
        line.clear();
        match reader.read_line(&mut line) {
            Ok(0) | Err(_) => return,
            Ok(_) => {}
        }
        let request: Value = match serde_json::from_str(line.trim()) {
            Ok(v) => v,
            Err(e) => {
                let _ = reply(&mut out, &json!({"ok": false, "error": format!("JSON: {e}")}));
                continue;
            }
        };
        if request["op"] == "attach" {
            attach(&request, reader, out, state);
            return;
        }
        let answer = handle(&request, state);
        if reply(&mut out, &answer).is_err() {
            return;
        }
    }
}

fn reply(out: &mut UnixStream, value: &Value) -> std::io::Result<()> {
    let mut text = value.to_string();
    text.push('\n');
    out.write_all(text.as_bytes())
}

fn fail(error: impl Into<String>) -> Value {
    json!({"ok": false, "error": error.into()})
}

fn handle(request: &Value, state: &Shared) -> Value {
    match request["op"].as_str().unwrap_or_default() {
        "hello" => json!({"ok": true, "version": VERSION, "pid": std::process::id(), "ide": env!("CARGO_PKG_VERSION")}),
        "spawn" => spawn(request, state),
        "list" => {
            let project = request["project"].as_str();
            let terms: Vec<Value> = lock(state)
                .terms
                .iter()
                .map(|(id, t)| (*id, lock(t)))
                .filter(|(_, t)| project.is_none_or(|p| t.project == p))
                .map(|(id, t)| t.info(id))
                .collect();
            json!({"ok": true, "terminals": terms})
        }
        "resize" => {
            let Some(term) = find(request, state) else { return fail("terminal desconhecido") };
            let size = window(request);
            let mut t = lock(&term);
            t.size = (size.num_cols, size.num_lines);
            if let Some(pty) = &mut t.pty {
                pty.on_resize(size);
            }
            json!({"ok": true})
        }
        "kill" => {
            let id = request["id"].as_u64().unwrap_or(u64::MAX);
            if !forget(state, id) {
                return fail("terminal desconhecido");
            }
            json!({"ok": true})
        }
        other => fail(format!("op desconhecida: {other:?}")),
    }
}

/// Encerra (SIGHUP, ao soltar o `Pty`) e esquece o terminal `id`. `false`: não havia.
fn forget(state: &Shared, id: u64) -> bool {
    let Some(term) = lock(state).terms.remove(&id) else { return false };
    let pty = {
        let mut t = lock(&term);
        t.client = None;
        t.pty.take()
    };
    drop(pty);
    true
}

/// Marca desde quando cada terminal está sem conexão e encerra os que passaram do `expire` assim (RFC 0024, M3:
/// `[terminal] persist_days`, um shell esquecido não roda para sempre).
fn sweep(state: &Shared, now: SystemTime) {
    let terms: Vec<(u64, Arc<Mutex<Term>>)> = lock(state).terms.iter().map(|(id, t)| (*id, t.clone())).collect();
    for (id, term) in terms {
        let expired = {
            let mut t = lock(&term);
            if t.client.is_some() {
                t.alone_since = None;
                false
            } else {
                let since = *t.alone_since.get_or_insert(now);
                t.expire.is_some_and(|limit| now.duration_since(since).unwrap_or_default() >= limit)
            }
        };
        if expired {
            forget(state, id);
        }
    }
}

fn find(request: &Value, state: &Shared) -> Option<Arc<Mutex<Term>>> {
    let id = request["id"].as_u64()?;
    lock(state).terms.get(&id).cloned()
}

fn window(request: &Value) -> WindowSize {
    let num = |k: &str, d: u64| u16::try_from(request[k].as_u64().unwrap_or(d)).unwrap_or(u16::MAX).max(1);
    WindowSize { num_cols: num("cols", 80), num_lines: num("rows", 24), cell_width: 1, cell_height: 1 }
}

fn spawn(request: &Value, state: &Shared) -> Value {
    let Some(program) = request["program"].as_str().filter(|p| !p.is_empty()) else { return fail("falta program") };
    let args: Vec<String> = request["args"].as_array().map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect()).unwrap_or_default();
    let env: HashMap<String, String> = request["env"]
        .as_object()
        .map(|m| m.iter().filter_map(|(k, v)| v.as_str().map(|v| (k.clone(), v.to_string()))).collect())
        .unwrap_or_default();
    let options = tty::Options {
        shell: Some(tty::Shell::new(program.to_string(), args.clone())),
        working_directory: request["cwd"].as_str().map(PathBuf::from),
        env,
        ..tty::Options::default()
    };
    let id = {
        let mut s = lock(state);
        s.next += 1;
        s.next
    };
    let pty = match tty::new(&options, window(request), id) {
        Ok(p) => p,
        Err(e) => return fail(format!("{program}: {e}")),
    };
    let pid = pty.child().id();
    // O alacritty deixa o PTY sem bloquear (para o laço dele); aqui uma thread lê bloqueando.
    let file = match pty.file().try_clone() {
        Ok(f) => f,
        Err(e) => return fail(e.to_string()),
    };
    unsafe {
        let fd = file.as_raw_fd();
        let flags = libc::fcntl(fd, libc::F_GETFL);
        libc::fcntl(fd, libc::F_SETFL, flags & !libc::O_NONBLOCK);
    }
    let term = Arc::new(Mutex::new(Term {
        project: request["project"].as_str().unwrap_or_default().to_string(),
        title: request["title"].as_str().unwrap_or_default().to_string(),
        hook: request["env"]["IDETEA_TERMINAL"].as_str().unwrap_or_default().to_string(),
        program: program.to_string(),
        args,
        pid,
        size: { let w = window(request); (w.num_cols, w.num_lines) },
        exited: None,
        buffer: VecDeque::new(),
        client: None,
        pty: Some(pty),
        expire: request["expire_secs"].as_u64().filter(|s| *s > 0).map(Duration::from_secs),
        alone_since: None,
    }));
    lock(state).terms.insert(id, term.clone());
    std::thread::spawn(move || read_loop(file, &term));
    json!({"ok": true, "id": id, "pid": pid})
}

/// Lê o terminal até o programa sair: guarda e manda para quem está ligado. No fim, guarda o código.
fn read_loop(mut file: std::fs::File, term: &Mutex<Term>) {
    let mut buf = [0u8; 16 * 1024];
    loop {
        match file.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => lock(term).push(&buf[..n]),
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => break,
        }
    }
    // O código chega pelo SIGCHLD um instante depois do fim da leitura.
    let deadline = Instant::now() + Duration::from_secs(2);
    let code = loop {
        let mut t = lock(term);
        let Some(pty) = &mut t.pty else { break None };
        match pty.next_child_event() {
            Some(ChildEvent::Exited(code)) => break code,
            None if Instant::now() >= deadline => break None,
            None => {}
        }
        drop(t);
        std::thread::sleep(Duration::from_millis(20));
    };
    let mut t = lock(term);
    t.exited = Some(code);
    // Fecha a conexão ligada: quem lê vê o fim.
    if let Some(c) = t.client.take() {
        let _ = c.shutdown(std::net::Shutdown::Both);
    }
}

/// `attach`: manda o que está guardado e liga a conexão à saída ao vivo, sem buraco nem repetição entre os dois.
fn attach(request: &Value, reader: BufReader<UnixStream>, mut out: UnixStream, state: &Shared) {
    let Some(term) = find(request, state) else {
        let _ = reply(&mut out, &fail("terminal desconhecido"));
        return;
    };
    let Ok(live) = out.try_clone() else { return };
    let _ = live.set_write_timeout(Some(WRITE_TIMEOUT));
    {
        let mut t = lock(&term);
        if t.client.is_some() && request["steal"] != true {
            let _ = reply(&mut out, &fail("ligado em outra janela"));
            return;
        }
        if let Some(old) = t.client.take() {
            let _ = old.shutdown(std::net::Shutdown::Both);
        }
        let buffered: Vec<u8> = t.buffer.iter().copied().collect();
        if reply(&mut out, &json!({"ok": true, "buffered": buffered.len(), "cols": t.size.0, "rows": t.size.1})).is_err() || out.write_all(&buffered).is_err() {
            return;
        }
        if t.exited.is_some() {
            let _ = out.shutdown(std::net::Shutdown::Both);
            return;
        }
        t.client = Some(live);
    }
    // O que chega do cliente vai para o terminal (já houve bytes lidos além da linha do pedido? vão primeiro).
    let pending = reader.buffer().to_vec();
    let mut input = reader.into_inner();
    let write = |bytes: &[u8]| -> bool {
        let mut t = lock(&term);
        match &mut t.pty {
            Some(pty) => pty.file().write_all(bytes).is_ok(),
            None => false,
        }
    };
    if !pending.is_empty() && !write(&pending) {
        return;
    }
    let mut buf = [0u8; 4096];
    loop {
        match input.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                if !write(&buf[..n]) {
                    break;
                }
            }
        }
    }
    // A conexão caiu: desliga, se ainda for a ligada (um `steal` pode já ter trocado).
    let mut t = lock(&term);
    if t.client.as_ref().is_some_and(|c| same_connection(c, &input)) {
        t.client = None;
    }
}

/// Duas pontas da mesma conexão (cópias do mesmo socket têm o mesmo inode).
fn same_connection(a: &UnixStream, b: &UnixStream) -> bool {
    let ino = |s: &UnixStream| {
        let mut st: libc::stat = unsafe { std::mem::zeroed() };
        (unsafe { libc::fstat(s.as_raw_fd(), &mut st) } == 0).then_some(st.st_ino)
    };
    ino(a).is_some() && ino(a) == ino(b)
}

/// Liga ao host em `path`, subindo um (`exe pty-host --socket path`) quando ninguém atende. O host sobe numa sessão
/// própria (`setsid`), sem terminal e na pasta `/`: fechar quem o subiu não o leva junto.
pub fn ensure(path: &Path, exe: &Path) -> Result<Client, String> {
    let hello = |c: &mut Client| -> Result<(), String> {
        let answer = c.request(&json!({"op": "hello"})).map_err(|e| e.to_string())?;
        match answer["version"].as_u64() {
            Some(VERSION) => Ok(()),
            other => Err(format!("o host em {} fala outra versão do protocolo ({other:?})", path.display())),
        }
    };
    if let Ok(mut c) = Client::connect(path) {
        hello(&mut c)?;
        return Ok(c);
    }
    use std::os::unix::process::CommandExt;
    let mut command = std::process::Command::new(exe);
    command
        .arg("pty-host")
        .arg("--socket")
        .arg(path)
        .current_dir("/")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    // SAFETY: só `setsid`, que pode ser chamado entre o fork e o exec.
    unsafe {
        command.pre_exec(|| if libc::setsid() == -1 { Err(std::io::Error::last_os_error()) } else { Ok(()) });
    }
    let mut child = command.spawn().map_err(|e| format!("{}: {e}", exe.display()))?;
    // Quem sobe espera o fim do host (senão ele vira zumbi enquanto esta IDE estiver aberta).
    std::thread::spawn(move || child.wait());
    let end = Instant::now() + Duration::from_secs(5);
    loop {
        match Client::connect(path) {
            Ok(mut c) => {
                hello(&mut c)?;
                return Ok(c);
            }
            Err(_) if Instant::now() < end => std::thread::sleep(Duration::from_millis(25)),
            Err(e) => return Err(format!("{}: o host não respondeu ({e})", path.display())),
        }
    }
}

/// Um cliente do host: pedidos em JSON e `attach`.
pub struct Client {
    reader: BufReader<UnixStream>,
    out: UnixStream,
}

impl Client {
    pub fn connect(path: &Path) -> std::io::Result<Self> {
        let out = UnixStream::connect(path)?;
        Ok(Self { reader: BufReader::new(out.try_clone()?), out })
    }

    /// Manda um pedido e lê a resposta.
    pub fn request(&mut self, request: &Value) -> std::io::Result<Value> {
        reply(&mut self.out, request)?;
        let mut line = String::new();
        self.reader.read_line(&mut line)?;
        serde_json::from_str(&line).map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
    }

    /// Liga ao terminal `id`: a conexão (leia a saída, escreva a entrada), o que estava guardado e o tamanho.
    pub fn attach(path: &Path, id: u64, steal: bool) -> std::io::Result<Attached> {
        let mut c = Self::connect(path)?;
        let answer = c.request(&json!({"op": "attach", "id": id, "steal": steal}))?;
        if answer["ok"] != true {
            let error = answer["error"].as_str().unwrap_or("attach").to_string();
            return Err(std::io::Error::other(error));
        }
        let len = answer["buffered"].as_u64().unwrap_or(0) as usize;
        let mut buffered = vec![0u8; len];
        c.reader.read_exact(&mut buffered)?;
        // Saída ao vivo que já veio na mesma leitura: vai junto com a guardada (não dá para devolvê-la ao socket).
        buffered.extend_from_slice(c.reader.buffer());
        let num = |k: &str| answer[k].as_u64().and_then(|n| u16::try_from(n).ok()).unwrap_or(0);
        Ok(Attached { stream: c.out, buffered, cols: num("cols"), rows: num("rows") })
    }
}

/// Um terminal ligado por [`Client::attach`].
pub struct Attached {
    pub stream: UnixStream,
    /// A saída guardada, desenhada no tamanho `cols` × `rows` (o do PTY agora).
    pub buffered: Vec<u8>,
    pub cols: u16,
    pub rows: u16,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read_until(stream: &mut UnixStream, needle: &str, got: &mut Vec<u8>) -> bool {
        stream.set_read_timeout(Some(Duration::from_millis(200))).unwrap();
        let end = Instant::now() + Duration::from_secs(10);
        let mut buf = [0u8; 4096];
        while Instant::now() < end {
            if String::from_utf8_lossy(got).contains(needle) {
                return true;
            }
            match stream.read(&mut buf) {
                Ok(0) => return String::from_utf8_lossy(got).contains(needle),
                Ok(n) => got.extend_from_slice(&buf[..n]),
                Err(_) => {}
            }
        }
        String::from_utf8_lossy(got).contains(needle)
    }

    fn start(name: &str) -> (PathBuf, std::thread::JoinHandle<Result<(), String>>) {
        let dir = std::env::temp_dir().join(format!("idetea-pty-host-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        private_dir(&dir).unwrap();
        let path = dir.join("pty-host.sock");
        let p = path.clone();
        let host = std::thread::spawn(move || serve(&p, Duration::from_millis(500)));
        let end = Instant::now() + Duration::from_secs(5);
        while Client::connect(&path).is_err() && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(20));
        }
        (path, host)
    }

    /// Um shell continua vivo sem ninguém ligado: ao religar, o que saiu enquanto isso está lá, e ele segue
    /// recebendo o que se digita. `resize` chega ao programa; `kill` encerra; sem terminal, o host sai.
    #[test]
    fn a_shell_survives_a_disconnect_and_comes_back_with_its_output() {
        let (path, host) = start("vive");
        let mut c = Client::connect(&path).unwrap();
        let hello = c.request(&json!({"op": "hello"})).unwrap();
        assert_eq!(hello["version"], VERSION);

        let spawned = c
            .request(&json!({"op": "spawn", "program": "/bin/sh", "args": [], "cwd": "/", "env": {"PS1": "$ "},
                             "cols": 100, "rows": 30, "project": "/p"}))
            .unwrap();
        assert_eq!(spawned["ok"], true, "{spawned}");
        let id = spawned["id"].as_u64().unwrap();

        let mut term = Client::attach(&path, id, false).unwrap().stream;
        // Outra janela não rouba sem pedir.
        assert!(Client::attach(&path, id, false).is_err(), "já está ligado");
        term.write_all(b"echo um-$((40+2))\n").unwrap();
        let mut got = Vec::new();
        assert!(read_until(&mut term, "um-42", &mut got), "{}", String::from_utf8_lossy(&got));
        drop(term);

        // Sem ninguém ligado, o shell continua: o comando roda e a saída fica guardada.
        let mut c2 = Client::connect(&path).unwrap();
        let resize = c2.request(&json!({"op": "resize", "id": id, "cols": 123, "rows": 7})).unwrap();
        assert_eq!(resize["ok"], true);
        std::thread::sleep(Duration::from_millis(300));
        let attached = Client::attach(&path, id, false).unwrap();
        assert!(String::from_utf8_lossy(&attached.buffered).contains("um-42"), "o guardado volta ao religar");
        assert_eq!((attached.cols, attached.rows), (123, 7), "com o tamanho em que foi desenhado");
        let mut term = attached.stream;
        term.write_all(b"stty size; echo fim-$((1+1))\n").unwrap();
        let mut got = Vec::new();
        assert!(read_until(&mut term, "fim-2", &mut got), "{}", String::from_utf8_lossy(&got));
        assert!(String::from_utf8_lossy(&got).contains("7 123"), "o resize chegou: {}", String::from_utf8_lossy(&got));

        // `steal` desliga a anterior.
        let mut stolen = Client::attach(&path, id, true).unwrap().stream;
        stolen.write_all(b"echo roubado\n").unwrap();
        let mut got = Vec::new();
        assert!(read_until(&mut stolen, "roubado", &mut got));

        let list = c2.request(&json!({"op": "list", "project": "/p"})).unwrap();
        let t = &list["terminals"][0];
        assert_eq!((t["running"].as_bool(), t["attached"].as_bool()), (Some(true), Some(true)), "{list}");
        assert_eq!(c2.request(&json!({"op": "list", "project": "/outro"})).unwrap()["terminals"], json!([]));

        assert_eq!(c2.request(&json!({"op": "kill", "id": id})).unwrap()["ok"], true);
        assert_eq!(c2.request(&json!({"op": "list"})).unwrap()["terminals"], json!([]));
        drop((c, c2, term, stolen));
        assert_eq!(host.join().unwrap(), Ok(()), "sem terminal e sem conexão, o host sai");
        assert!(!path.exists(), "e apaga o socket");
    }

    /// Um programa que termina sozinho fica na lista com o código, e religar a ele mostra a saída e fecha.
    #[test]
    fn a_finished_program_keeps_its_code_and_output() {
        let (path, host) = start("fim");
        let mut c = Client::connect(&path).unwrap();
        let spawned = c.request(&json!({"op": "spawn", "program": "/bin/sh", "args": ["-c", "echo tchau; exit 3"]})).unwrap();
        let id = spawned["id"].as_u64().unwrap();
        let end = Instant::now() + Duration::from_secs(10);
        let info = loop {
            let list = c.request(&json!({"op": "list"})).unwrap();
            let t = list["terminals"][0].clone();
            if t["running"] == false || Instant::now() > end {
                break t;
            }
            std::thread::sleep(Duration::from_millis(50));
        };
        assert_eq!((info["running"].as_bool(), info["code"].as_i64()), (Some(false), Some(3)), "{info}");
        let Attached { stream: mut term, buffered, .. } = Client::attach(&path, id, false).unwrap();
        assert!(String::from_utf8_lossy(&buffered).contains("tchau"));
        let mut rest = Vec::new();
        let _ = term.read_to_end(&mut rest);
        assert!(rest.is_empty(), "terminou: a conexão fecha depois do guardado");
        assert_eq!(c.request(&json!({"op": "nada"})).unwrap()["ok"], false);
        assert!(serve(&path, Duration::from_millis(100)).is_err(), "um segundo host recusa");
        c.request(&json!({"op": "kill", "id": id})).unwrap();
        drop(c);
        assert_eq!(host.join().unwrap(), Ok(()));
    }

    /// `expire`: um terminal sem conexão ligada por mais que isso é encerrado e esquecido; um ligado, ou sem prazo,
    /// fica. O tempo conta de quando a varredura o viu sozinho, e religar zera a conta.
    #[test]
    fn a_terminal_left_alone_too_long_is_ended() {
        let hour = Duration::from_secs(3600);
        let state: Shared = Arc::default();
        // Sem PTY: só a conta do tempo importa aqui (o `kill` de verdade está nos outros testes).
        let add = |id: u64, expire: Option<Duration>, linked: bool| {
            let term = Term {
                project: String::new(),
                title: String::new(),
                hook: String::new(),
                program: "/bin/sh".into(),
                args: vec![],
                pid: 0,
                size: (80, 24),
                exited: None,
                buffer: VecDeque::new(),
                client: linked.then(|| UnixStream::pair().unwrap().0),
                pty: None,
                expire,
                alone_since: None,
            };
            lock(&state).terms.insert(id, Arc::new(Mutex::new(term)));
        };
        let (alone, linked, forever, back) = (1, 2, 3, 4);
        add(alone, Some(hour), false);
        add(linked, Some(hour), true);
        add(forever, None, false);
        add(back, Some(hour), false);
        let ids = || lock(&state).terms.keys().copied().collect::<Vec<u64>>();
        let t0 = SystemTime::now();
        sweep(&state, t0);
        // Meia hora depois, o `back` é religado; mais meia hora e desliga de novo.
        lock(&state).terms[&back].lock().unwrap().client = Some(UnixStream::pair().unwrap().0);
        sweep(&state, t0 + hour / 2);
        lock(&state).terms[&back].lock().unwrap().client = None;
        sweep(&state, t0 + hour - Duration::from_secs(1));
        assert_eq!(ids(), vec![alone, linked, forever, back], "ainda não deu o tempo");
        sweep(&state, t0 + hour);
        assert_eq!(ids(), vec![linked, forever, back], "o sozinho saiu; o ligado, o sem prazo e o religado ficam");
        sweep(&state, t0 + hour * 2 - Duration::from_secs(2));
        assert_eq!(ids(), vec![linked, forever, back], "a conta do religado recomeçou quando ele desligou");
        sweep(&state, t0 + hour * 2);
        assert_eq!(ids(), vec![linked, forever]);
        for id in ids() {
            forget(&state, id);
        }
    }

    /// Outra versão do protocolo usa outro socket, ao lado; a IDE acha os hosts dessas outras versões e os terminais
    /// do projeto neles, sem confundi-los com o dela.
    #[test]
    fn hosts_of_other_versions_are_found_beside_ours() {
        assert_eq!((socket_name(1), socket_name(2)), ("pty-host.sock".to_string(), "pty-host-v2.sock".to_string()));
        let (path, host) = start("outros");
        let dir = path.parent().unwrap().to_path_buf();
        let ours = socket_name(VERSION + 1);
        assert_ne!(path.file_name().unwrap().to_str().unwrap(), ours);
        let mut c = Client::connect(&path).unwrap();
        let a = c.request(&json!({"op": "spawn", "program": "/bin/sh", "project": "/p"})).unwrap()["id"].as_u64().unwrap();
        let b = c.request(&json!({"op": "spawn", "program": "/bin/sh", "project": "/q"})).unwrap()["id"].as_u64().unwrap();
        let others = others_in(&dir, &ours, Path::new("/p"));
        assert_eq!(others.len(), 1);
        let other = &others[0];
        assert_eq!((other.protocol, other.pid, other.ide.as_str()), (Some(VERSION), Some(u64::from(std::process::id())), env!("CARGO_PKG_VERSION")));
        let ids: Vec<u64> = other.terminals.iter().filter_map(|t| t["id"].as_u64()).collect();
        assert_eq!(ids, vec![a], "só os do projeto");
        assert!(others_in(&dir, path.file_name().unwrap().to_str().unwrap(), Path::new("/p")).is_empty(), "o nosso não conta");
        for id in [a, b] {
            c.request(&json!({"op": "kill", "id": id})).unwrap();
        }
        drop(c);
        assert_eq!(host.join().unwrap(), Ok(()));
    }

    #[test]
    fn the_socket_folder_is_private() {
        let dir = std::env::temp_dir().join(format!("idetea-pty-host-dir-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).unwrap();
        private_dir(&dir).unwrap();
        assert_eq!(std::fs::metadata(&dir).unwrap().permissions().mode() & 0o777, 0o700, "fecha uma pasta aberta");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
