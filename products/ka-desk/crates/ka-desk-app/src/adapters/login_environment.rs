//! Runs the owner's login shell under a limit and takes only `PATH` from what it prints (CP-9,
//! QC-43). This module and its child are the only ones that start a process (QC-1).

mod developer_tools;
mod process;

use process::{run_limited, warn};
use std::sync::Arc;

use std::path::PathBuf;
use std::time::Duration;

use ka_desk_core::{DeveloperTools, Log, LoginEnvironment, LoginFailure, LoginPath, SearchPath};
use nix::unistd::{Uid, User};

/// The program that says where macOS's developer tools are.
pub const XCODE_SELECT: &str = "/usr/bin/xcode-select";
/// How long the login shell may run before the look gives up on it.
pub const LOGIN_SHELL_LIMIT: Duration = Duration::from_secs(10);
/// The line printed before `PATH`, so the shell's own noise around it is told apart.
pub const PATH_BEGIN: &str = "__KA_DESK_PATH_BEGIN__";
/// The line printed after `PATH`.
pub const PATH_END: &str = "__KA_DESK_PATH_END__";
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

/// The text between the first begin marker and the end marker after it, when it is not empty.
fn path_between_markers(output: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(output);
    let after_begin = &text[text.find(PATH_BEGIN)? + PATH_BEGIN.len()..];
    let value = after_begin[..after_begin.find(PATH_END)?].trim();
    (!value.is_empty()).then(|| value.to_owned())
}
