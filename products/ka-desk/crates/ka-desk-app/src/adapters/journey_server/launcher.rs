//! The seam the adapter starts a server through, so no test starts the real core's server
//! (NFDR § 9). `start_line` is the one place the adapter names the start contract (QC-21, QC-42).

use std::ffi::OsString;
use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use nix::sys::signal::{Signal, killpg};
use nix::unistd::Pid;

/// The program a core starts its server with, below the core's folder.
const LOCKED_PYTHON: &str = "tools/locked_python.sh";
/// The server's file, below the core's folder: the program's one argument.
const SERVER: &str = "mcp/kensaiapp_server.py";

/// What a server is started with. The environment is the caller's own, with `path` as its `PATH`
/// and nothing else set or removed (CP-72).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartSpec {
    pub program: PathBuf,
    pub args: Vec<OsString>,
    pub path: OsString,
}

impl StartSpec {
    /// The start of the core's own server, with the `PATH` the caller gives.
    pub fn for_core(core: &Path, path: OsString) -> Self {
        let (program, args) = start_line(core);
        Self {
            program,
            args,
            path,
        }
    }
}

/// The program and the one argument that start a core's server: the locked Python of its
/// `tools/`, running the server of its `mcp/`. No role is passed.
pub fn start_line(core: &Path) -> (PathBuf, Vec<OsString>) {
    (
        core.join(LOCKED_PYTHON),
        vec![core.join(SERVER).into_os_string()],
    )
}

/// How a started process is ended: killed, then reaped. An error is the kill or the reap that
/// failed; the caller writes the `warn` line (CP-94).
pub type End = Box<dyn FnOnce() -> io::Result<()> + Send>;

/// A started server: the line writer to its standard input, the line reader of its standard
/// output, and the handle that ends it.
pub struct ServerProcess {
    pub writer: Box<dyn Write + Send>,
    pub reader: Box<dyn BufRead + Send>,
    pub end: End,
}

/// Starts a server process.
pub trait ProcessLauncher: Send + Sync {
    fn start(&self, spec: &StartSpec) -> io::Result<ServerProcess>;
}

/// The real launcher: one child process in a process group of its own, with standard error
/// dropped.
#[derive(Debug, Clone, Copy, Default)]
pub struct ChildLauncher;

impl ProcessLauncher for ChildLauncher {
    fn start(&self, spec: &StartSpec) -> io::Result<ServerProcess> {
        let mut child = Command::new(&spec.program)
            .args(&spec.args)
            .env("PATH", &spec.path)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .process_group(0)
            .spawn()?;
        let group = i32::try_from(child.id())
            .map(Pid::from_raw)
            .map_err(io::Error::other)?;
        let writer = child.stdin.take().expect("the input was piped");
        let reader = child.stdout.take().expect("the output was piped");
        Ok(ServerProcess {
            writer: Box::new(writer),
            reader: Box::new(BufReader::new(reader)),
            end: Box::new(move || {
                // A group that already ended is the ordinary case, not a failure.
                match killpg(group, Signal::SIGKILL) {
                    Ok(()) | Err(nix::errno::Errno::ESRCH) => {}
                    Err(errno) => {
                        child.wait()?;
                        return Err(io::Error::from(errno));
                    }
                }
                child.wait().map(|_| ())
            }),
        })
    }
}
