//! The core's ports: the traits its adapters implement.

mod environment;
mod native;
mod settings;

pub use environment::{
    CoreCheck, CoreLine, DeveloperTools, InstanceCores, LoginEnvironment, LoginFailure, LoginPath,
    SearchPath, ToolFinder,
};
#[cfg(any(test, feature = "testing"))]
pub use environment::{MockInstanceCores, MockLoginEnvironment, MockToolFinder};
pub use native::{
    Clipboard, FolderChooser, KENSAIAPP_ADDRESS, KensaiAppHelp, Log, NativeFailure, WindowTitle,
};
#[cfg(any(test, feature = "testing"))]
pub use native::{MockClipboard, MockFolderChooser, MockKensaiAppHelp, MockLog, MockWindowTitle};
pub use settings::{SaveFailure, SettingRead, SettingsStore, Unreadable};
#[cfg(any(test, feature = "testing"))]
pub use settings::MockSettingsStore;
