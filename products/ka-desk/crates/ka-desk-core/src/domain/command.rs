//! The page's commands and what each is answered with (QC-26, CP-38).

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::view::View;

/// A view's revision; each publish gives the next one.
pub type Revision = u64;

/// What a `read_view` asks the core to do before it answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ViewAsk {
    CheckToolsAgain,
    CloseNotice,
    /// The project list closed: every instance's refusal and unusable line goes (CP-68).
    CloseList,
}

/// What `copy_path` copies: the page names a target, never a path or an address of its own.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CopyTarget {
    NoticePath,
    #[serde(rename = "kensaiapp_address")]
    KensaiappAddress,
    InstancePath(PathBuf),
    /// A path the open project's current body shows, and no other (CP-87).
    ShownPath(String),
}

/// What the page can ask for. A field a command does not name is refused at the boundary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case", deny_unknown_fields)]
pub enum Command {
    ReadView {
        after: Option<Revision>,
        ask: Option<ViewAsk>,
    },
    AddInstance {},
    ChooseInstanceCore {
        instance: PathBuf,
    },
    RemoveInstance {
        instance: PathBuf,
    },
    CopyPath {
        target: CopyTarget,
    },
    #[serde(rename = "open_kensaiapp_help")]
    OpenKensaiappHelp {},
    /// Opens the project the owner named, exactly as typed, under a listed instance (CP-65).
    OpenProject {
        instance: PathBuf,
        project: String,
    },
}

/// How a command that gives no view ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Done,
    Cancelled,
    Refused,
    Busy,
}

/// What the core answers a command with: the view, or how the command ended.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reply {
    View(Box<View>),
    Outcome(Outcome),
}

#[cfg(test)]
mod tests;
