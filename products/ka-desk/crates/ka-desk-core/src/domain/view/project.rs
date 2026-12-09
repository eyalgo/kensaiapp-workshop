//! The project view's records, and the two a project-name row carries.
//!
//! An unset field is absent from the JSON, as in every other record of the view.

use serde::{Deserialize, Serialize};

/// The five parts of a project view, in the order the page draws them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PartKey {
    Waits,
    Running,
    Stands,
    Next,
    Walked,
}

/// One line of a part, with the lines nested under it. `old` is the line's own "old" words, and
/// `path` the path the line names, when it names one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Line {
    pub key: String,
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub old: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lines: Vec<Line>,
}

/// One part of a project view: its heading and its lines.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Part {
    pub key: PartKey,
    pub heading: String,
    pub lines: Vec<Line>,
}

/// The "Project name" field of an instance's row and the words its states show. `offered` says
/// whether the control is there to use; `withdrawn` is the line shown when it is not.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectField {
    pub label: String,
    /// The field's name for a screen reader while several instances are listed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label_name: Option<String>,
    pub open: String,
    /// The control's name for a screen reader while several instances are listed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub open_name: Option<String>,
    pub offered: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub withdrawn: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reading: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refusal: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unusable: Option<String>,
}

/// The line that says which project is open now, on the instance it was opened under.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpenNow {
    pub project: String,
    pub text: String,
}
