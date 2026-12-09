//! Runs the owner's login shell under a limit and takes only `PATH` from what it prints (CP-9,
//! QC-43). This module and its child are the only ones that start a process (QC-1).

mod developer_tools;

use std::io::{self, Read};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use ka_desk_core::{DeveloperTools, LoginEnvironment, LoginFailure, LoginPath, SearchPath};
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

/// The owner's login shell, started as a login and interactive shell to take its `PATH`.
pub struct LoginShell {
    shell: PathBuf,
    xcode_select: PathBuf,
    limit: Duration,
}

impl LoginShell {
    pub fn new(shell: PathBuf, xcode_select: PathBuf, limit: Duration) -> Self {
        Self {
            shell,
            xcode_select,
            limit,
        }
    }

    /// The shell in the owner's account record, when there is one.
    pub fn account_shell() -> Option<PathBuf> {
        let account = User::from_uid(Uid::current()).ok().flatten()?;
        account.shell.is_absolute().then_some(account.shell)
    }
}

impl LoginEnvironment for LoginShell {
    fn login_path(&self) -> LoginPath {
        let script = format!("printf '%s\\n' '{PATH_BEGIN}' \"$PATH\" '{PATH_END}'");
        let finished = match run_limited(&self.shell, &["-l", "-i", "-c", &script], self.limit) {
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
        developer_tools::check(&self.xcode_select, self.limit)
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
fn run_limited(program: &Path, args: &[&str], limit: Duration) -> Result<Finished, LoginFailure> {
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
        .map_err(|error| LoginFailure::CouldNotStart(error.kind()))?;
    let group = i32::try_from(child.id()).ok().map(Pid::from_raw);
    let stdout = child.stdout.take().expect("the output was piped");
    let (events, arrived) = mpsc::channel::<Event>();
    let worker = thread::spawn(move || {
        let output = read_kept(stdout);
        events.send((output, child.wait())).ok();
    });

    match arrived.recv_timeout(limit) {
        Ok((output, Ok(status))) => {
            worker.join().ok();
            Ok(Finished {
                status,
                stdout: output,
            })
        }
        Ok((_, Err(_))) => {
            worker.join().ok();
            Err(LoginFailure::Exited(None))
        }
        Err(_) => {
            if let Some(group) = group {
                killpg(group, Signal::SIGKILL).ok();
            }
            worker.join().ok();
            Err(LoginFailure::TimedOut)
        }
    }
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
