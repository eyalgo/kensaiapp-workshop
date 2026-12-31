//! The project view's records, and the two a project-name row carries.
//!
//! An unset field is absent from the JSON, as in every other record of the view.

use serde::{Deserialize, Serialize};

/// The key of the line that names the change in flight, which the change's step lines stand under.
pub(crate) const CHANGE_LINE_KEY: &str = "change";

/// What every step line's key begins with, before the suffix that ties it to its stone.
pub(crate) const STEP_LINE_KEY_PREFIX: &str = "step-";

/// What the keys of the lines under the change that say what no reading gives yet begin with. Such
/// a line is no news: it carries no mark, and nothing is said when it goes.
pub(crate) const NOT_GIVEN_LINE_KEY_PREFIX: &str = "not-given-";

/// What the keys of the change-step reading's own withdrawal and return lines begin with.
pub(crate) const CHANGE_STEP_CHANGED_KEY_PREFIX: &str = "changed-change-step-";

/// The four parts of a project view, in the order the page draws them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PartKey {
    Waits,
    Stands,
    Next,
    Walked,
}

/// What kind of state the header's state words are, so the page can draw each kind its own way
/// without reading the words. The core picks it from the same fact that picks the words.
///
/// ```
/// use ka_desk_core::StateKind;
/// assert_eq!(serde_json::to_value(StateKind::WalkRunning).unwrap(), "walk_running");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StateKind {
    /// A count of what waits on the owner. The core gives no count state yet, so nothing
    /// produces it today.
    WaitingCount,
    /// A walk is running.
    WalkRunning,
    /// Every other state.
    Other,
}

/// The words that say a line, or the header's state, is new or changed. `key` changes when the
/// mark is replaced, not when only its age moves on, and `text` is the whole mark.
///
/// ```
/// use ka_desk_core::Mark;
/// let mark = Mark { key: "mark-1".into(), text: "New · just now".into() };
/// assert_eq!(serde_json::to_value(&mark).unwrap()["key"], "mark-1");
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mark {
    pub key: String,
    pub text: String,
}

/// What kind of state a line's state word is, so the page can draw each kind its own way without
/// reading the word. The core picks it from the same fact that picks the word.
///
/// ```
/// use ka_desk_core::LineStateKind;
/// assert_eq!(serde_json::to_value(LineStateKind::Done).unwrap(), "done");
/// assert_eq!(serde_json::to_value(LineStateKind::Running).unwrap(), "running");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LineStateKind {
    /// The step the line is about has been run past.
    Done,
    /// The step the line is about is under way.
    Running,
}

/// The state word of a line with its kind, chosen together by the core.
///
/// ```
/// use ka_desk_core::{LineState, LineStateKind};
/// let state = LineState { kind: LineStateKind::Done, text: "done".into() };
/// assert_eq!(serde_json::to_value(&state).unwrap()["kind"], "done");
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LineState {
    pub kind: LineStateKind,
    pub text: String,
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
    /// The state word the line carries beside its own words, when it has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<LineState>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lines: Vec<Line>,
    /// The line says that a part's state changed, so the page may mark its arrival.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub marks_change: bool,
    /// The line, and the lines under it, are given to a screen reader and take no space on screen.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub unseen: bool,
    /// Present while the line is marked as new or changed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mark: Option<Mark>,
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

/// What an object of the scene stands for: a step of the change in flight, an open station, or a
/// station still ahead on the picked seed.
///
/// ```
/// use ka_desk_core::SceneKind;
/// assert_eq!(serde_json::to_value(SceneKind::Gate).unwrap(), "gate");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SceneKind {
    Stone,
    Gate,
    Post,
}

/// One object of the scene. `key` is unique within its scene, and `name` is the server's name of
/// the step or station, as given. A stone's `words` are its step's plain words (CP-700 to CP-702),
/// given beside the name and never in its place.
///
/// ```
/// use ka_desk_core::{SceneKind, SceneObject};
/// let object = SceneObject {
///     key: "stone-0".into(),
///     kind: SceneKind::Stone,
///     name: "plan".into(),
///     running: true,
///     done: false,
///     moves: None,
///     words: Some("Plan".into()),
/// };
/// assert_eq!(serde_json::to_value(&object).unwrap()["kind"], "stone");
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SceneObject {
    pub key: String,
    pub kind: SceneKind,
    pub name: String,
    /// A step the running change waits on is shown as running on this object.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub running: bool,
    /// A step the running change went past is shown as done on this object. A done stone is not
    /// running, and a gate or a post is never done.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub done: bool,
    /// The key (`mark-{n}`) of the mark whose change moves this stone. It holds no word.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moves: Option<String>,
    /// A stone's plain words: its step's name read as words, or the audit's run read as the audit
    /// it names. A gate and a post carry none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub words: Option<String>,
}

/// The scene behind the project view: its objects from near to far, and whether a path runs
/// through them.
///
/// ```
/// use ka_desk_core::Scene;
/// let bare = Scene { path: false, objects: Vec::new() };
/// assert_eq!(serde_json::to_string(&bare).unwrap(), r#"{"path":false,"objects":[]}"#);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Scene {
    pub path: bool,
    pub objects: Vec<SceneObject>,
}
