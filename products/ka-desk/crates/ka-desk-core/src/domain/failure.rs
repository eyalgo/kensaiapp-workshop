//! Each failure the core logs, one variant per CP-39 failure.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::ports::{CoreCheck, LoginFailure, NativeFailure, Unreadable};

/// A failure worth one log line, carrying only safe identifying context.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failure {
    LoginShellFailed(LoginFailure),
    ToolMissing {
        tool: String,
    },
    CoreNotFound {
        instance: PathBuf,
    },
    ChosenCoreRefused {
        instance: PathBuf,
        check: CoreCheck,
    },
    SettingUnreadable {
        set_aside_to: PathBuf,
        why: Unreadable,
    },
    SetAsideFailed {
        path: PathBuf,
        why: Unreadable,
        failure: ErrorKind,
    },
    SaveFailed {
        path: PathBuf,
        failure: ErrorKind,
    },
    CopyFailed {
        failure: NativeFailure,
    },
    HelpHandoffFailed {
        failure: NativeFailure,
    },
}

impl Failure {
    /// The failure's stable name, the first word of its log line.
    pub fn what(&self) -> &'static str {
        match self {
            Self::LoginShellFailed(_) => "login_shell_failed",
            Self::ToolMissing { .. } => "tool_missing",
            Self::CoreNotFound { .. } => "core_not_found",
            Self::ChosenCoreRefused { .. } => "chosen_core_refused",
            Self::SettingUnreadable { .. } => "setting_unreadable",
            Self::SetAsideFailed { .. } => "set_aside_failed",
            Self::SaveFailed { .. } => "save_failed",
            Self::CopyFailed { .. } => "copy_failed",
            Self::HelpHandoffFailed { .. } => "help_handoff_failed",
        }
    }

    /// The safe identifying context, in a stable order: a folder, a tool, a path, a set-aside
    /// path, an error category. Never a `.env` value other than the `CORE=` folder, never shell
    /// output.
    pub fn fields(&self) -> Vec<(&'static str, String)> {
        match self {
            Self::LoginShellFailed(login) => vec![("category", login_category(login).into())],
            Self::ToolMissing { tool } => vec![("tool", tool.clone())],
            Self::CoreNotFound { instance } => vec![("folder", shown(instance))],
            Self::ChosenCoreRefused { instance, check } => vec![
                ("folder", shown(instance)),
                ("category", check_category(check).into()),
            ],
            Self::SettingUnreadable { set_aside_to, why } => vec![
                ("set_aside_to", shown(set_aside_to)),
                ("category", unreadable_category(why).into()),
            ],
            Self::SetAsideFailed { path, failure, .. } | Self::SaveFailed { path, failure } => {
                vec![("path", shown(path)), ("category", failure.to_string())]
            }
            Self::CopyFailed { failure } | Self::HelpHandoffFailed { failure } => {
                vec![("category", native_category(failure).into())]
            }
        }
    }
}

fn shown(path: &Path) -> String {
    path.display().to_string()
}

fn login_category(login: &LoginFailure) -> &'static str {
    match login {
        LoginFailure::CouldNotStart(_) => "could_not_start",
        LoginFailure::Exited(_) => "exited",
        LoginFailure::PrintedNoPath => "printed_no_path",
        LoginFailure::TimedOut => "timed_out",
    }
}

fn check_category(check: &CoreCheck) -> &'static str {
    match check {
        CoreCheck::Usable => "usable",
        CoreCheck::Gone => "gone",
        CoreCheck::NotAFolder => "not_a_folder",
        CoreCheck::LacksEntries => "lacks_entries",
        CoreCheck::Relative => "relative",
    }
}

fn unreadable_category(why: &Unreadable) -> &'static str {
    match why {
        Unreadable::NotReadable => "not_readable",
        Unreadable::NotParseable => "not_parseable",
        Unreadable::UnknownKey => "unknown_key",
        Unreadable::MissingValue => "missing_value",
        Unreadable::WrongKind => "wrong_kind",
    }
}

fn native_category(failure: &NativeFailure) -> &'static str {
    match failure {
        NativeFailure::Unavailable => "unavailable",
        NativeFailure::Refused => "refused",
    }
}

#[cfg(test)]
mod tests;
