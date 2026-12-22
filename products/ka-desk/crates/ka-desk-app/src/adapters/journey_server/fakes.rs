//! The test build's launcher: it runs a scripted server in-process over anonymous pipes, using
//! `std` only, and records each start. It is behind the `testing` feature, which no default
//! feature names.

use std::io::{self, BufRead, BufReader, Write};
use std::sync::mpsc;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

use super::launcher::{ProcessLauncher, ServerProcess, StartSpec};

mod mcp;

pub use mcp::{McpHandle, Reply, ScriptedMcp};

/// What a scripted server does after a line it was sent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// Writes this text, then a newline.
    Write(String),
    /// Ends: its output closes, as a server that exited does.
    Exit,
}

/// A scripted server: the actions it takes for each line it is sent, in order. No action is a
/// server that never answers.
pub type Script = Box<dyn FnMut(&str) -> Vec<Action> + Send>;

/// Makes the script of one start from the spec it was started with.
type ScriptFor = dyn Fn(&StartSpec) -> Script + Send + Sync;

/// What the scripted server's one thread is told.
enum Event {
    Line(String),
    /// The caller's end handle ran.
    Stop,
    /// The caller closed the server's input.
    Closed,
}

/// A launcher whose servers are scripts, and which records each start.
pub struct RecordingLauncher {
    script_for: Box<ScriptFor>,
    starts: Mutex<Vec<StartSpec>>,
}

impl RecordingLauncher {
    /// Each start runs the script `script_for` makes from the spec.
    pub fn new(script_for: impl Fn(&StartSpec) -> Script + Send + Sync + 'static) -> Self {
        Self {
            script_for: Box::new(script_for),
            starts: Mutex::new(Vec::new()),
        }
    }

    /// A launcher whose servers answer each line with `echo:` and the line.
    pub fn echoing() -> Self {
        Self::new(|_| Box::new(|line| vec![Action::Write(format!("echo:{line}"))]))
    }

    /// Every spec a server was started with, in order.
    pub fn starts(&self) -> Vec<StartSpec> {
        self.starts
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl ProcessLauncher for Arc<RecordingLauncher> {
    fn start(&self, spec: &StartSpec) -> io::Result<ServerProcess> {
        self.as_ref().start(spec)
    }
}

impl ProcessLauncher for RecordingLauncher {
    fn start(&self, spec: &StartSpec) -> io::Result<ServerProcess> {
        self.starts
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(spec.clone());
        let script = (self.script_for)(spec);
        let (input_reader, input_writer) = io::pipe()?;
        let (output_reader, output_writer) = io::pipe()?;
        let (events, inbox) = mpsc::channel::<Event>();
        pump_lines(BufReader::new(input_reader), events.clone());
        thread::spawn(move || serve(script, output_writer, &inbox));
        Ok(ServerProcess {
            writer: Box::new(input_writer),
            reader: Box::new(BufReader::new(output_reader)),
            end: Box::new(move || {
                // A server that already ended has nothing left to end.
                drop(events.send(Event::Stop));
                Ok(())
            }),
        })
    }
}

/// Carries each line the caller writes to the server's one thread, then says the input closed.
fn pump_lines(input: impl BufRead + Send + 'static, events: mpsc::Sender<Event>) {
    thread::spawn(move || {
        for line in input.lines() {
            let Ok(line) = line else { break };
            if events.send(Event::Line(line)).is_err() {
                return;
            }
        }
        drop(events.send(Event::Closed));
    });
}

/// Runs the script over what arrives until it exits, is stopped or loses its input. The output
/// closes when this returns.
fn serve(mut script: Script, mut output: impl Write, inbox: &mpsc::Receiver<Event>) {
    for event in inbox {
        let Event::Line(line) = event else { return };
        for action in script(&line) {
            match action {
                Action::Write(text) => {
                    if writeln!(output, "{text}").is_err() {
                        return;
                    }
                }
                Action::Exit => return,
            }
        }
    }
}
