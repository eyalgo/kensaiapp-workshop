//! The view the page draws: every word on the screen, carried in the view itself.
//!
//! A field that is unset is absent from the JSON, so the page never has to guess. A list's order
//! is the order to draw.

use serde::{Deserialize, Serialize};

mod project;

pub(crate) use project::{
    CHANGE_LINE_KEY, CHANGE_STEP_CHANGED_KEY_PREFIX, NOT_GIVEN_LINE_KEY_PREFIX,
    STEP_LINE_KEY_PREFIX,
};
pub use project::{
    Line, LineState, LineStateKind, Mark, OpenNow, Part, PartKey, ProjectField, Scene, SceneKind,
    SceneObject, StateKind,
};

/// A view's revision; each publish gives the next one.
pub type Revision = u64;

/// One revision of everything the page shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct View {
    pub revision: Revision,
    pub title: String,
    pub header: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notice: Option<Notice>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub list_status: Option<String>,
    pub body: Body,
    pub controls: Controls,
    pub kensaiapp_address: String,
    /// macOS asks for reduced motion. Always written, so the page never assumes it may move.
    pub reduced_motion: bool,
}

/// The unreadable-setting notice: what happened, and the path that follows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Notice {
    pub message: String,
    pub path: String,
}

/// The words of the controls every screen shares.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Controls {
    pub copy_path: String,
    pub copied: String,
    pub copy_address: String,
    pub close_notice: String,
    pub path_copied: String,
    pub address_copied: String,
    pub pause_motion: String,
    pub motion_paused: String,
    pub motion_reduced: String,
}

/// A needed tool that is missing, with where to start getting it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolEntry {
    pub name: String,
    pub how_to_get: String,
}

/// An instance as a screen names it: its folder path, and the folder's last component.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstanceRef {
    pub id: String,
    pub name: String,
}

/// The removal control and the words of its confirmation. `label_name` is the control's name for a
/// screen reader while several instances are listed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Removal {
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label_name: Option<String>,
    pub confirmation: String,
    pub keep: String,
    pub remove: String,
    pub removed_announcement: String,
}

/// One listed instance. `copy_path_name` is "Copy path"'s name for a screen reader while several
/// instances are listed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Row {
    pub id: String,
    pub name: String,
    pub path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub missing: Option<String>,
    pub projects_line: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub no_core: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copy_path_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field: Option<ProjectField>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub open_now: Option<OpenNow>,
    pub removal: Removal,
}

/// What the window's body shows, tagged by screen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "screen", rename_all = "snake_case")]
pub enum Body {
    CheckingTools {
        message: String,
    },
    MissingTools {
        message: String,
        tools: Vec<ToolEntry>,
        check_again: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        looking: Option<String>,
    },
    FirstUse {
        heading: String,
        explanation: String,
        choose: String,
        no_kensaiapp: String,
    },
    LookingForCore {
        instance_name: String,
        message: String,
    },
    CoreChoosing {
        instance: InstanceRef,
        message: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        kept_unusable: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        refusal: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        checking: Option<String>,
        choose: String,
        removal: Box<Removal>,
    },
    ProjectList {
        instances: Vec<Row>,
    },
    /// An open project, read live. `scene` is drawn behind the parts, and `list` is the project
    /// list the layer shows over them.
    ProjectView {
        /// Identifies this successful opening, including reopening the same project.
        open_serial: u64,
        instance: InstanceRef,
        project: String,
        state: String,
        /// The kind of state the words are, always written.
        state_kind: StateKind,
        /// Present while the state words are marked as changed.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        state_mark: Option<Mark>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        old: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        lost: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reading_again: Option<String>,
        parts: Vec<Part>,
        list: Vec<Row>,
        scene: Scene,
    },
}

impl Body {
    /// Whether this body shows `path` on a line of the project view, and so may be copied.
    pub fn shows_path(&self, path: &str) -> bool {
        let Self::ProjectView { parts, .. } = self else {
            return false;
        };
        parts.iter().any(|part| lines_show(&part.lines, path))
    }
}

fn lines_show(lines: &[Line], path: &str) -> bool {
    lines
        .iter()
        .any(|line| line.path.as_deref() == Some(path) || lines_show(&line.lines, path))
}

#[cfg(test)]
mod tests;
