//! The core's domain: values and, as later modules land, the rules over them.

mod age;
mod change_marks;
mod command;
mod connections;
mod core_order;
mod desk;
mod project;
mod project_screen;
mod reading_view;
mod scene;
mod screen;
mod session;
mod setting;
mod tools;
mod view;
pub mod words;

pub use change_marks::{Answered, ChangeMarks, Drawing, HeaderWords, Marked, Source};
pub use command::{Command, CopyTarget, Outcome, Reply, ViewAsk};
pub use connections::{Connection, Connections};
pub use core_order::{CoreDecision, FoundBy, decide_core};
pub use desk::{Desk, DeskPorts};
pub use project::{
    Arrival, Held, JourneyChange, KeptSteps, LatestChange, OpenProject, READING_AGAIN_FOR,
    ReadingChange, ReadingChanges,
};
pub use project_screen::{ProjectScreen, project_screen};
pub use screen::screen;
pub use session::{Listed, NoticeKind, Presence, SaveMode, Session, SessionNotice};
pub use tools::{Tool, missing_tools};
pub use view::{
    Body, Controls, InstanceRef, Line, LineState, LineStateKind, Mark, Notice, OpenNow, Part,
    PartKey, ProjectField, Removal, Revision, Row, Scene, SceneKind, SceneObject, StateKind,
    ToolEntry, View,
};
