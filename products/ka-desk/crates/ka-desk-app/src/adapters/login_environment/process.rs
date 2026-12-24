//! Bounded process execution for the login environment adapter.

use ka_desk_core::{Log, LoginFailure, Warning};
use nix::sys::signal::{Signal, killpg};
use nix::unistd::Pid;
use std::io::{self, Read};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::Duration;

/// How much of the shell's output is kept; the rest is read and dropped.
const OUTPUT_KEPT: usize = 1 << 20;
/// The name this adapter gives its warnings.
const ADAPTER: &str = "login_environment";

/// What a program that finished printed and how it ended.
pub(super) struct Finished {
    pub(super) status: ExitStatus,
    pub(super) stdout: Vec<u8>,
}

/// What the one worker thread reports: the output it read, then how the child ended.
type Event = (Vec<u8>, io::Result<ExitStatus>);

/// Runs the program with no input, in a process group of its own, and ends the whole group when
/// it has not finished within `limit`. Its error output is dropped.
///
/// One thread reads the output and then waits on the child, so the caller waits on a single
/// event for the whole limit and reads no clock (QC-12).
pub(super) fn run_limited(
    program: &Path,
    args: &[&str],
    limit: Duration,
    log: &Arc<dyn Log>,
) -> Result<Finished, LoginFailure> {
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
        .map_err(|error| LoginFailure::CouldNotStart(error.kind()))?;
    let group = group_of(&child, log.as_ref());
    let stdout = child.stdout.take().expect("the output was piped");
    let (events, arrived) = mpsc::channel::<Event>();
    let sender_log = Arc::clone(log);
    let worker = thread::spawn(move || {
        let output = read_kept(stdout, sender_log.as_ref());
        if events.send((output, child.wait())).is_err() {
            warn(
                sender_log.as_ref(),
                "send_the_result",
                "the caller has stopped waiting for it",
                "receiver_gone".to_owned(),
            );
        }
    });

    let arrival = arrived.recv_timeout(limit);
    if arrival.is_err() {
        end_group(group, log.as_ref());
    }
    join_worker(worker, log.as_ref());
    match arrival {
        Ok((output, Ok(status))) => Ok(Finished {
            status,
            stdout: output,
        }),
        Ok((_, Err(_))) => Err(LoginFailure::Exited(None)),
        Err(_) => Err(LoginFailure::TimedOut),
    }
}

/// The child's process group, which is its own number; `None` when the number does not fit.
fn group_of(child: &Child, log: &dyn Log) -> Option<Pid> {
    match i32::try_from(child.id()) {
        Ok(number) => Some(Pid::from_raw(number)),
        Err(error) => {
            warn(
                log,
                "take_the_process_group",
                "the limit still ends the wait, but the program's group cannot be ended",
                error.to_string(),
            );
            None
        }
    }
}

/// Ends every process of the group, when there is one to end.
fn end_group(group: Option<Pid>, log: &dyn Log) {
    let Some(group) = group else { return };
    if let Err(error) = killpg(group, Signal::SIGKILL) {
        warn(
            log,
            "end_the_process_group",
            "the wait is over and the run is reported as timed out",
            error.to_string(),
        );
    }
}

/// Waits for the worker thread to end, which it does once the child is gone.
fn join_worker(worker: thread::JoinHandle<()>, log: &dyn Log) {
    if worker.join().is_err() {
        warn(
            log,
            "join_the_worker",
            "the run's result was already taken from the event",
            "panicked".to_owned(),
        );
    }
}

/// Writes one `warn` line for a failure this adapter continues past (CP-94).
pub(super) fn warn(
    log: &dyn Log,
    failed: &'static str,
    continuing_because: &'static str,
    category: String,
) {
    log.warning(&Warning {
        adapter: ADAPTER,
        failed,
        continuing_because,
        context: vec![("category", category)],
    });
}

/// Reads the stream to its end, keeping the first [`OUTPUT_KEPT`] bytes.
///
/// A read that fails keeps what was read before it and warns, because the run's exit decides the
/// result. An interrupted read is retried and warns of nothing.
fn read_kept(mut stream: impl Read, log: &dyn Log) -> Vec<u8> {
    let mut kept = Vec::new();
    let mut chunk = [0u8; 4096];
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => return kept,
            Ok(read) => {
                let room = OUTPUT_KEPT.saturating_sub(kept.len());
                kept.extend_from_slice(&chunk[..read.min(room)]);
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => {
                warn(
                    log,
                    "read_the_output",
                    "the output read before the failure is kept, and the run's exit decides the result",
                    error.kind().to_string(),
                );
                return kept;
            }
        }
    }
}

#[cfg(test)]
mod tests;
