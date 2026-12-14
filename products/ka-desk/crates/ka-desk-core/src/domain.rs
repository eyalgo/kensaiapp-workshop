//! The core's domain: values and, as later modules land, the rules over them.

mod age;
mod change_marks;
mod command;
mod connections;
mod core_order;
mod desk;
mod failure;
mod project;
mod project_screen;
mod reading_view;
mod readings;
mod scene;
mod screen;
mod session;
mod setting;
mod tools;
mod view;
mod warning;
pub mod words;

pub use change_marks::{Answered, ChangeMarks, Drawing, Marked, Source};
pub use command::{Command, CopyTarget, Outcome, Reply, Revision, ViewAsk};
pub use connections::{Connection, Connections};
pub use core_order::{CoreDecision, FoundBy, decide_core};
pub use desk::{Desk, DeskPorts};
pub use failure::Failure;
pub use project::{Arrival, Held, JourneyChange, OpenProject, READING_AGAIN_FOR};
pub use project_screen::{ProjectScreen, project_screen};
pub use readings::{
    Answer, ChangeStatus, ChangeStep, Generation, Journey, LossCause, Offered, Offers, OpenStation,
    Reading, ReadingAt, SeedState, SeedStation, StepRun, UnusableKind, Walk, WalkCase, WalkKind,
    WalkStates, WalkStep,
};
pub use screen::screen;
pub use session::{Listed, NoticeKind, Presence, SaveMode, Session, SessionNotice};
pub use setting::{InstanceEntry, LastOpen, Setting};
pub use tools::{Tool, missing_tools};
pub use view::{
    Body, Controls, InstanceRef, Line, Mark, Notice, OpenNow, Part, PartKey, ProjectField, Removal,
    Row, Scene, SceneKind, SceneObject, ToolEntry, View,
};
pub use warning::Warning;
