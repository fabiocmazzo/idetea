//! Os erros do próprio host. O texto que a pessoa lê é da IDE.

pub const CANCELLED: &str = "cancelled";
/// O resultado fechou: pela IDE, por outro pedido ou por ficar parado.
pub const CLOSED: &str = "closed";
pub const NO_CONNECTION: &str = "no_connection";
pub const BAD_REQUEST: &str = "bad_request";
pub const UNKNOWN_KIND: &str = "unknown_kind";
pub const NO_PATH: &str = "no_path";
pub const NO_USER: &str = "no_user";
/// O servidor não respondeu a tempo.
pub const TIMEOUT: &str = "timeout";
/// A consulta tem parâmetros (`$1`, `?`).
pub const PARAMS: &str = "params";
/// O arquivo de certificados não pôde ser lido ou não tem nenhum.
pub const BAD_CA: &str = "bad_ca";
/// O certificado do servidor não foi aceito.
pub const CERTIFICATE: &str = "certificate";
/// O servidor não oferece TLS.
pub const NO_TLS: &str = "no_tls";
/// A conexão com o servidor caiu: só conectando de novo.
pub const LOST: &str = "lost";
