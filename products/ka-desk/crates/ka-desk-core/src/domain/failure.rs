//! Each failure the core logs, one variant per CP-39 failure.

use std::io::ErrorKind;
use std::path::PathBuf;

use crate::ports::{CoreCheck, LoginFailure, NativeFailure, Unreadable};

/// A failure worth one log line, carrying only safe identifying context.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failure {
    LoginShellFailed(LoginFailure),
    ToolMissing { tool: String },
    CoreNotFound { instance: PathBuf },
    ChosenCoreRefused { instance: PathBuf, check: CoreCheck },
    SettingUnreadable { set_aside_to: PathBuf, why: Unreadable },
    SetAsideFailed { path: PathBuf, why: Unreadable, failure: ErrorKind },
    SaveFailed { path: PathBuf, failure: ErrorKind },
    CopyFailed { failure: NativeFailure },
    HelpHandoffFailed { failure: NativeFailure },
}

#[cfg(test)]
mod tests;
