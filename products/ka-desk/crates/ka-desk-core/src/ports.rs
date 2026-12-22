//! The core's ports: the traits its adapters implement.

mod environment;
mod journey;
mod native;
mod settings;

pub use environment::{
    CoreCheck, CoreLine, DeveloperTools, InstanceCores, LoginEnvironment, LoginFailure, LoginPath,
    SearchPath, ToolFinder,
};
#[cfg(any(test, feature = "testing"))]
pub use environment::{MockInstanceCores, MockLoginEnvironment, MockToolFinder};
pub use journey::JourneyServer;
#[cfg(any(test, feature = "testing"))]
pub use journey::MockJourneyServer;
pub use native::{
    Clipboard, Clock, FolderChooser, KENSAIAPP_ADDRESS, KensaiAppHelp, Log, Moment, MotionSetting,
    NativeFailure, WindowTitle,
};
#[cfg(any(test, feature = "testing"))]
pub use native::{
    MockClipboard, MockClock, MockFolderChooser, MockKensaiAppHelp, MockLog, MockMotionSetting,
    MockWindowTitle,
};
#[cfg(any(test, feature = "testing"))]
pub use settings::MockSettingsStore;
pub use settings::{SaveFailure, SettingRead, SettingsStore, Unreadable};
