//! Runs the owner's login shell under a limit and takes only `PATH` from what it prints (CP-9,
//! QC-43). This module and its child are the only ones that start a process (QC-1).

mod developer_tools;

use std::io::{self, Read};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::Duration;

use ka_desk_core::{
    DeveloperTools, Log, LoginEnvironment, LoginFailure, LoginPath, SearchPath, Warning,
};
use nix::sys::signal::{Signal, killpg};
use nix::unistd::{Pid, Uid, User};

/// The program that says where macOS's developer tools are.
pub const XCODE_SELECT: &str = "/usr/bin/xcode-select";
/// How long the login shell may run before the look gives up on it.
pub const LOGIN_SHELL_LIMIT: Duration = Duration::from_secs(10);
/// The line printed before `PATH`, so the shell's own noise around it is told apart.
pub const PATH_BEGIN: &str = "__KA_DESK_PATH_BEGIN__";
/// The line printed after `PATH`.
pub const PATH_END: &str = "__KA_DESK_PATH_END__";
/// How much of the shell's output is kept; the rest is read and dropped.
const OUTPUT_KEPT: usize = 1 << 20;
/// The name this adapter gives its warnings.
const ADAPTER: &str = "login_environment";

/// The owner's login shell, started as a login and interactive shell to take its `PATH`.
pub struct LoginShell {
    shell: PathBuf,
    xcode_select: PathBuf,
    limit: Duration,
    log: Arc<dyn Log>,
}

impl LoginShell {
    pub fn new(shell: PathBuf, xcode_select: PathBuf, limit: Duration, log: Arc<dyn Log>) -> Self {
        Self {
            shell,
            xcode_select,
            limit,
            log,
        }
    }

    /// The shell in the owner's account record, when there is one. A lookup that fails is
    /// logged and answers as no record does: the caller falls back to a shell it names itself.
    pub fn account_shell(log: &dyn Log) -> Option<PathBuf> {
        let account = match User::from_uid(Uid::current()) {
            Ok(account) => account?,
            Err(error) => {
                warn(
                    log,
                    "look_up_account",
                    "the caller falls back to the system's default shell",
                    error.to_string(),
                );
                return None;
            }
        };
        account.shell.is_absolute().then_some(account.shell)
    }
}

impl LoginEnvironment for LoginShell {
    fn login_path(&self) -> LoginPath {
        let script = format!("printf '%s\\n' '{PATH_BEGIN}' \"$PATH\" '{PATH_END}'");
        let finished = match run_limited(
            &self.shell,
            &["-l", "-i", "-c", &script],
            self.limit,
            &self.log,
        ) {
            Ok(finished) => finished,
            Err(failure) => return LoginPath::Failed(failure),
        };
        if !finished.status.success() {
            return LoginPath::Failed(LoginFailure::Exited(finished.status.code()));
        }
        match path_between_markers(&finished.stdout) {
            Some(value) => LoginPath::Taken(SearchPath::from_path_value(&value)),
            None => LoginPath::Failed(LoginFailure::PrintedNoPath),
        }
    }

    fn developer_tools(&self) -> DeveloperTools {
        developer_tools::check(&self.xcode_select, self.limit, &self.log)
    }
}

/// What a program that finished printed and how it ended.
struct Finished {
    status: ExitStatus,
    stdout: Vec<u8>,
}

/// What the one worker thread reports: the output it read, then how the child ended.
type Event = (Vec<u8>, io::Result<ExitStatus>);

/// Runs the program with no input, in a process group of its own, and ends the whole group when
/// it has not finished within `limit`. Its error output is dropped.
///
/// One thread reads the output and then waits on the child, so the caller waits on a single
/// event for the whole limit and reads no clock (QC-12).
fn run_limited(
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
        let output = read_kept(stdout);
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
fn warn(log: &dyn Log, failed: &'static str, continuing_because: &'static str, category: String) {
    log.warning(&Warning {
        adapter: ADAPTER,
        failed,
        continuing_because,
        context: vec![("category", category)],
    });
}

/// Reads the stream to its end, keeping the first [`OUTPUT_KEPT`] bytes.
fn read_kept(mut stream: impl Read) -> Vec<u8> {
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
            Err(_) => return kept,
        }
    }
}

/// The text between the first begin marker and the end marker after it, when it is not empty.
fn path_between_markers(output: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(output);
    let after_begin = &text[text.find(PATH_BEGIN)? + PATH_BEGIN.len()..];
    let value = after_begin[..after_begin.find(PATH_END)?].trim();
    (!value.is_empty()).then(|| value.to_owned())
}
