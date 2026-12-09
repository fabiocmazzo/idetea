//! `idetea pty-host` (RFC 0024, M3): um processo à parte que segura os terminais, para que eles continuem
//! rodando quando a IDE fecha, trava ou é reinstalada.
//!
//! - Abre os PTYs com o mesmo `alacritty_terminal::tty::new` que o terminal da IDE usa (mesmo shell e ambiente).
//! - Guarda, de cada terminal, as últimas saídas cruas ([`BUFFER`]), só em memória.
//! - Escuta num socket Unix numa pasta 0700 ([`socket_path`]) e só aceita conexões do mesmo usuário.
//! - Sai sozinho quando não sobra terminal rodando nem conexão aberta ([`IDLE`]).
//! - Encerra um terminal que ficou sem conexão ligada por mais que o `expire_secs` dele (`[terminal] persist_days`).
//!
//! O protocolo é uma linha JSON por pedido e por resposta (`{"op": "spawn", …}` → `{"ok": true, …}`):
//!
//! | `op` | campos | resposta |
//! | --- | --- | --- |
//! | `hello` | | `version`, `pid`, `ide` |
//! | `spawn` | `program`, `args`, `cwd`, `env`, `cols`, `rows`, `project`, `title`, `expire_secs` | `id`, `pid` |
//! | `list` | `project` (opcional) | `terminals`: `id`, `project`, `title`, `hook` (o `IDETEA_TERMINAL` do `env`), `program`, `args`, `pid`, `running`, `code`, `attached`, `cols`, `rows` |
//! | `resize` | `id`, `cols`, `rows` | |
//! | `kill` | `id` | encerra (SIGHUP) e esquece o terminal |
//! | `attach` | `id`, `steal` | `buffered`, `cols`, `rows` (o tamanho em que o guardado foi desenhado) |
//!
//! Depois do `attach` respondido, a mesma conexão vira a do terminal: chegam os `buffered` bytes guardados e depois a
//! saída ao vivo; o que se escreve nela vai para o terminal. Ela fecha quando o programa termina. Um terminal tem uma
//! conexão ligada por vez: outro `attach` é recusado, a não ser com `steal: true`, que desliga a anterior.
//!
//! No Windows ainda não existe (ConPTY e named pipes ficam para depois).

/// Versão do protocolo. Uma IDE fala com um host da mesma versão, no socket com o nome dela ([`socket_name`]); um
/// host de outra versão continua no socket dele até seus terminais acabarem. Suba esta versão quando um pedido ou uma
/// resposta mudar de um jeito que o outro lado não entenda; um campo novo e opcional não precisa (o `expire_secs`
/// chegou assim: um host de antes o ignora, e os terminais dele não expiram).
pub const VERSION: u64 = 1;

/// Bytes guardados de cada terminal, para mostrar ao religar.
pub const BUFFER: usize = 2 * 1024 * 1024;

/// O host sai depois deste tempo sem terminal rodando e sem conexão.
pub const IDLE: std::time::Duration = std::time::Duration::from_secs(10);

#[cfg(unix)]
mod unix;

#[cfg(unix)]
pub use unix::{Attached, Client, HostView, current, ensure, other_hosts, serve, socket_name, socket_path, terminals};

/// Sem host no Windows: nenhum terminal.
#[cfg(not(unix))]
pub fn terminals(_project: &std::path::Path) -> Option<Vec<serde_json::Value>> {
    None
}

/// `idetea pty-host [--socket <caminho>]`: roda o host neste processo até não sobrar nada.
pub fn run(args: &[String]) -> i32 {
    #[cfg(unix)]
    {
        let mut socket = None;
        let mut it = args.iter();
        while let Some(a) = it.next() {
            match a.as_str() {
                "--socket" => socket = it.next().map(std::path::PathBuf::from),
                other => {
                    eprintln!("idetea pty-host: argumento desconhecido \"{other}\"");
                    eprintln!("uso: idetea pty-host [--socket <caminho>]");
                    return 2;
                }
            }
        }
        let path = match socket.map_or_else(socket_path, Ok) {
            Ok(p) => p,
            Err(e) => {
                eprintln!("idetea pty-host: {e}");
                return 1;
            }
        };
        match serve(&path, IDLE) {
            Ok(()) => 0,
            Err(e) => {
                eprintln!("idetea pty-host: {e}");
                1
            }
        }
    }
    #[cfg(not(unix))]
    {
        let _ = args;
        eprintln!("idetea pty-host: ainda não existe no Windows");
        2
    }
}
