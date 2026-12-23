//! The core's ports: the traits its adapters implement, and the values those traits carry.

mod environment;
mod failure;
mod journey;
mod log;
mod native;
mod readings;
mod settings;
mod warning;

pub use environment::{
    CoreCheck, CoreLine, DeveloperTools, InstanceCores, LoginEnvironment, LoginFailure, LoginPath,
    SearchPath, ToolFinder,
};
#[cfg(any(test, feature = "testing"))]
pub use environment::{MockInstanceCores, MockLoginEnvironment, MockToolFinder};
pub use failure::Failure;
pub use journey::JourneyServer;
#[cfg(any(test, feature = "testing"))]
pub use journey::MockJourneyServer;
pub use log::Log;
#[cfg(any(test, feature = "testing"))]
pub use log::MockLog;
pub use native::{
    Clipboard, Clock, FolderChooser, KENSAIAPP_ADDRESS, KensaiAppHelp, Moment, MotionSetting,
    NativeFailure, WindowTitle,
};
#[cfg(any(test, feature = "testing"))]
pub use native::{
    MockClipboard, MockClock, MockFolderChooser, MockKensaiAppHelp, MockMotionSetting,
    MockWindowTitle,
};
pub use readings::{
    Answer, ChangeStatus, ChangeStep, Generation, Journey, LossCause, Offered, Offers, OpenStation,
    Reading, ReadingAt, SeedState, SeedStation, StepRun, UnusableKind, Walk, WalkCase, WalkKind,
    WalkStates, WalkStep,
};
#[cfg(any(test, feature = "testing"))]
pub use settings::MockSettingsStore;
pub use settings::{
    InstanceEntry, LastOpen, SaveFailure, Setting, SettingRead, SettingsStore, Unreadable,
};
pub use warning::Warning;
