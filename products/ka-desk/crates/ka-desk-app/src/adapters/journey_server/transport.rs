//! The MCP exchange over one server process's standard input and output: one request in flight,
//! one answer line for it, a deadline on the wait that reads no clock (QC-17, QC-33).

use std::io::{self, BufRead, Read, Write};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use ka_desk_core::{LossCause, UnusableKind};
use serde_json::{Value, json};

use super::launcher::{End, ServerProcess};

/// The longest line the reader takes; a longer one ends the process (QC-33).
pub(super) const LINE_CAP: usize = 8 * 1024 * 1024;
/// The MCP revision the handshake offers.
const PROTOCOL_VERSION: &str = "2025-06-18";
/// The name the handshake gives this client.
const CLIENT_NAME: &str = "ka-desk";

/// What the reader thread hands over.
enum Incoming {
    Line(String),
    TooLong,
    Closed,
}

/// What one request came to.
pub(super) enum Exchange {
    /// The reply's `result`.
    Result(Value),
    /// A reply the adapter cannot use; the process is still there.
    Unusable(UnusableKind),
    /// The process is gone or cannot be trusted any more.
    Lost(LossCause),
}

/// One started server and the request in flight on it.
pub(super) struct Connection {
    writer: Box<dyn Write + Send>,
    incoming: mpsc::Receiver<Incoming>,
    end: Option<End>,
    next_id: u64,
}

impl Connection {
    /// Takes a started process: a thread reads its output a line at a time.
    pub(super) fn new(process: ServerProcess) -> Self {
        let (lines, incoming) = mpsc::channel();
        let reader = process.reader;
        thread::spawn(move || read_lines(reader, &lines));
        Self {
            writer: process.writer,
            incoming,
            end: Some(process.end),
            next_id: 1,
        }
    }

    /// The `initialize` request and the `initialized` notification.
    pub(super) fn handshake(&mut self, deadline: Duration) -> Result<(), LossCause> {
        let params = json!({
            "protocolVersion": PROTOCOL_VERSION,
            "capabilities": {},
            "clientInfo": {"name": CLIENT_NAME, "version": env!("CARGO_PKG_VERSION")},
        });
        match self.request("initialize", params, deadline) {
            Exchange::Result(_) => {}
            Exchange::Unusable(_) => return Err(LossCause::Unrecoverable),
            Exchange::Lost(cause) => return Err(cause),
        }
        let notice = json!({"jsonrpc": "2.0", "method": "notifications/initialized"});
        self.send(&notice).map_err(|_| LossCause::Exited)
    }

    /// Sends one request and waits for its reply, skipping a line that has no `id`.
    pub(super) fn request(&mut self, method: &str, params: Value, deadline: Duration) -> Exchange {
        let id = self.next_id;
        self.next_id += 1;
        let request = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
        if self.send(&request).is_err() {
            return Exchange::Lost(LossCause::Exited);
        }
        loop {
            match self.incoming.recv_timeout(deadline) {
                Ok(Incoming::Line(line)) => {
                    if let Some(exchange) = reply_in(&line, id) {
                        return exchange;
                    }
                }
                Ok(Incoming::TooLong) => return Exchange::Lost(LossCause::Unrecoverable),
                Ok(Incoming::Closed) | Err(mpsc::RecvTimeoutError::Disconnected) => {
                    return Exchange::Lost(LossCause::Exited);
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    return Exchange::Lost(LossCause::NoAnswer);
                }
            }
        }
    }

    /// Kills the process and reaps it. Called once; a second call does nothing.
    pub(super) fn end(&mut self) -> io::Result<()> {
        self.end.take().map_or(Ok(()), |end| end())
    }

    fn send(&mut self, message: &Value) -> io::Result<()> {
        writeln!(self.writer, "{message}")?;
        self.writer.flush()
    }
}

/// The reply a line is, or `None` for a line to skip: a notification has no `id`, and a reply to
/// an earlier request has another.
fn reply_in(line: &str, id: u64) -> Option<Exchange> {
    let Ok(message) = serde_json::from_str::<Value>(line) else {
        return Some(Exchange::Unusable(UnusableKind::NotJson));
    };
    match message.get("id") {
        None => return None,
        Some(Value::Number(number)) if number.as_u64() != Some(id) => return None,
        Some(_) => {}
    }
    if message.get("error").is_some() {
        return Some(Exchange::Unusable(UnusableKind::ProtocolError));
    }
    Some(match message.get("result") {
        Some(result) => Exchange::Result(result.clone()),
        None => Exchange::Unusable(UnusableKind::MissingField),
    })
}

/// Sends each line of the output, then says it closed, or that a line passed the cap.
fn read_lines(mut reader: Box<dyn BufRead + Send>, lines: &mpsc::Sender<Incoming>) {
    loop {
        let mut bytes = Vec::new();
        let taken = reader
            .by_ref()
            .take(LINE_CAP as u64 + 1)
            .read_until(b'\n', &mut bytes);
        let message = match taken {
            Ok(0) | Err(_) => Incoming::Closed,
            Ok(_) if bytes.len() > LINE_CAP => Incoming::TooLong,
            Ok(_) => Incoming::Line(String::from_utf8_lossy(&bytes).trim_end().to_owned()),
        };
        let last = !matches!(message, Incoming::Line(_));
        if lines.send(message).is_err() || last {
            return;
        }
    }
}
