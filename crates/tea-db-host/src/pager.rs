//! As páginas de um resultado e o cancelamento, iguais para todos os bancos.

use std::io::Write;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use serde_json::{Value, json};

use crate::{Failure, Op, Request};

/// Uma célula maior que isto vai cortada; `cut` diz qual e o tamanho inteiro.
const CELL: usize = 64 * 1024;
/// A página fecha antes do número de linhas pedido quando passa disto.
const PAGE: usize = 4 * 1024 * 1024;

pub(crate) fn send(id: u64, result: Result<Value, Failure>) {
    let mut v = match result {
        Ok(v) => v,
        Err(e) => json!({ "error": e.message, "code": e.code }),
    };
    v["id"] = id.into();
    v["ok"] = v.get("error").is_none().into();
    // Sem ninguém do outro lado não há o que fazer: o fim do stdin encerra o processo.
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{v}").and_then(|()| out.flush());
}

type Interrupt = Arc<dyn Fn() + Send + Sync>;

#[derive(Default)]
struct State {
    running: Option<u64>,
    /// Pedido de cancelar uma consulta que ainda está na fila.
    cancelled: Option<u64>,
    shutting_down: bool,
    interrupt: Option<Interrupt>,
}

/// Qual consulta roda agora e como interrompê-la de outra thread.
#[derive(Clone, Default)]
pub(crate) struct Control(Arc<Mutex<State>>);

impl Control {
    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub(crate) fn set_interrupt(&self, f: impl Fn() + Send + Sync + 'static) {
        self.state().interrupt = Some(Arc::new(f));
    }

    /// `false`: já foi cancelada.
    pub(crate) fn start(&self, query: u64) -> bool {
        let mut s = self.state();
        if s.shutting_down || s.cancelled == Some(query) {
            return false;
        }
        s.running = Some(query);
        true
    }

    /// Espera um cancelamento em andamento, para ele não acertar a instrução seguinte.
    pub(crate) fn stop(&self) {
        self.state().running = None;
    }

    /// Insiste até a consulta parar: um aviso que chega antes de o banco começar a instrução se perde.
    pub(crate) fn cancel(&self, query: u64) {
        self.state().cancelled = Some(query);
        let control = self.clone();
        std::thread::spawn(move || {
            loop {
                {
                    let s = control.state();
                    if s.running != Some(query) {
                        return;
                    }
                    if let Some(f) = &s.interrupt {
                        f();
                    }
                }
                std::thread::sleep(Duration::from_millis(50));
            }
        });
    }

    pub(crate) fn shut_down(&self) {
        let running = {
            let mut s = self.state();
            s.shutting_down = true;
            s.running
        };
        if let Some(query) = running {
            self.cancel(query);
        }
    }
}

/// Junta as linhas em páginas. Com a página cheia, responde e segura o driver até a IDE pedir mais.
pub(crate) struct Pager<'a> {
    query: u64,
    /// O pedido a responder: a própria consulta ou o último `more`.
    reply: u64,
    limit: usize,
    idle: Duration,
    columns: Option<Value>,
    rows: Vec<Value>,
    cut: Vec<Value>,
    bytes: usize,
    rx: &'a Receiver<Request>,
    control: &'a Control,
    stopped: bool,
    next: Option<Request>,
}

impl<'a> Pager<'a> {
    pub(crate) fn new(query: u64, limit: usize, idle: Duration, rx: &'a Receiver<Request>, control: &'a Control) -> Self {
        Self {
            query,
            reply: query,
            limit: limit.clamp(1, 10_000),
            idle,
            columns: None,
            rows: Vec::new(),
            cut: Vec::new(),
            bytes: 0,
            rx,
            control,
            stopped: false,
            next: None,
        }
    }

    pub(crate) fn columns(&mut self, columns: Vec<Value>) {
        self.columns = Some(columns.into());
    }

    /// `false`: ninguém quer mais linhas; o driver fecha o resultado.
    pub(crate) fn row<'c>(&mut self, cells: impl Iterator<Item = Option<std::borrow::Cow<'c, str>>>) -> bool {
        let mut row = Vec::new();
        for (i, cell) in cells.enumerate() {
            row.push(match cell {
                None => Value::Null,
                Some(text) => {
                    let end = text.floor_char_boundary(CELL);
                    if end < text.len() {
                        self.cut.push(json!([self.rows.len(), i, text.len()]));
                    }
                    self.bytes += end;
                    text[..end].into()
                }
            });
        }
        self.rows.push(row.into());
        if self.rows.len() < self.limit && self.bytes < PAGE {
            return true;
        }
        self.flush(true, None);
        self.wait()
    }

    fn flush(&mut self, more: bool, affected: Option<u64>) {
        let mut v = json!({ "rows": std::mem::take(&mut self.rows), "more": more });
        if let Some(columns) = self.columns.take() {
            v["columns"] = columns;
        }
        if !self.cut.is_empty() {
            v["cut"] = std::mem::take(&mut self.cut).into();
        }
        if let Some(n) = affected {
            v["affected"] = n.into();
        }
        self.bytes = 0;
        send(self.reply, Ok(v));
    }

    fn wait(&mut self) -> bool {
        self.control.stop();
        match self.rx.recv_timeout(self.idle) {
            Ok(Request { id, op: Op::More { query } }) if query == self.query => {
                self.reply = id;
                if self.control.start(query) {
                    return true;
                }
                // Cancelada com a página parada: o `more` é quem recebe a resposta.
                send(id, Err(Failure::cancelled()));
            }
            Ok(Request { id, op: Op::Close { query } }) if query == self.query => send(id, Ok(json!({}))),
            Ok(other) => self.next = Some(other),
            Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => {}
        }
        self.stopped = true;
        false
    }

    /// Responde a última página (ou o erro) e devolve o pedido que interrompeu o resultado, se houve um.
    pub(crate) fn finish(mut self, result: Result<Option<u64>, Failure>) -> Option<Request> {
        if !self.stopped {
            match result {
                Ok(affected) => self.flush(false, affected),
                Err(e) => send(self.reply, Err(e)),
            }
        }
        self.next
    }
}
