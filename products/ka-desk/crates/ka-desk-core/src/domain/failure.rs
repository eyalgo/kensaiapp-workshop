//! Each failure the core logs, one variant per CP-39 failure.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::domain::{LossCause, Reading, UnusableKind};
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
    JourneyServerDidNotStart {
        core: PathBuf,
        cause: LossCause,
    },
    JourneyServerLost {
        core: PathBuf,
        instance: Option<PathBuf>,
        project: Option<String>,
        reading: Option<Reading>,
        cause: LossCause,
    },
    AnswerUnusable {
        instance: PathBuf,
        project: String,
        reading: Reading,
        kind: UnusableKind,
    },
    /// The server refused a named project. The refusal's words are never held here (CP-93).
    ProjectRefused {
        instance: PathBuf,
        project: String,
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
            Self::JourneyServerDidNotStart { .. } => "journey_server_did_not_start",
            Self::JourneyServerLost { .. } => "journey_server_lost",
            Self::AnswerUnusable { .. } => "answer_unusable",
            Self::ProjectRefused { .. } => "project_refused",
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
            Self::JourneyServerDidNotStart { core, cause } => vec![
                ("folder", shown(core)),
                ("category", loss_category(*cause).into()),
            ],
            Self::JourneyServerLost {
                core,
                instance,
                project,
                reading,
                cause,
            } => lost_fields(core, instance, project, reading, *cause),
            Self::AnswerUnusable {
                instance,
                project,
                reading,
                kind,
            } => vec![
                ("instance", shown(instance)),
                ("project", project.clone()),
                ("reading", reading.name().into()),
                ("category", unusable_category(*kind).into()),
            ],
            Self::ProjectRefused { instance, project } => {
                vec![("instance", shown(instance)), ("project", project.clone())]
            }
        }
    }
}

fn lost_fields(
    core: &Path,
    instance: &Option<PathBuf>,
    project: &Option<String>,
    reading: &Option<Reading>,
    cause: LossCause,
) -> Vec<(&'static str, String)> {
    let mut fields = vec![("folder", shown(core))];
    if let Some(instance) = instance {
        fields.push(("instance", shown(instance)));
    }
    if let Some(project) = project {
        fields.push(("project", project.clone()));
    }
    if let Some(reading) = reading {
        fields.push(("reading", reading.name().into()));
    }
    fields.push(("category", loss_category(cause).into()));
    fields
}

fn loss_category(cause: LossCause) -> &'static str {
    match cause {
        LossCause::DidNotStart => "did_not_start",
        LossCause::Exited => "exited",
        LossCause::NoAnswer => "no_answer",
        LossCause::Unrecoverable => "unrecoverable",
    }
}

fn unusable_category(kind: UnusableKind) -> &'static str {
    match kind {
        UnusableKind::NotJson => "not_json",
        UnusableKind::MissingField => "missing_field",
        UnusableKind::WrongType => "wrong_type",
        UnusableKind::ProtocolError => "protocol_error",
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
