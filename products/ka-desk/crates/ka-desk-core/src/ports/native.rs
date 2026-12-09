//! The native-service ports: the chooser, the clipboard, the help handoff, the window, the log.

use std::path::PathBuf;

use crate::domain::Failure;

/// The one address ka-desk shows for KensaiApp and hands to the browser.
pub const KENSAIAPP_ADDRESS: &str = "https://github.com/eyalgo/kensaiapp";

/// Why a native service did not do what was asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NativeFailure {
    Unavailable,
    Refused,
}

/// macOS's folder chooser; `None` is a cancel.
#[cfg_attr(any(test, feature = "testing"), mockall::automock)]
pub trait FolderChooser: Send + Sync {
    fn choose_folder(&self, title: &str) -> Option<PathBuf>;
}

/// The system clipboard.
#[cfg_attr(any(test, feature = "testing"), mockall::automock)]
pub trait Clipboard: Send + Sync {
    fn copy_text(&self, text: &str) -> Result<(), NativeFailure>;
}

/// Hands KensaiApp's fixed address to the owner's browser; it takes no destination.
#[cfg_attr(any(test, feature = "testing"), mockall::automock)]
pub trait KensaiAppHelp: Send + Sync {
    fn hand_address_to_browser(&self) -> Result<(), NativeFailure>;
}

/// The window's title.
#[cfg_attr(any(test, feature = "testing"), mockall::automock)]
pub trait WindowTitle: Send + Sync {
    fn set_title(&self, title: &str);
}

/// Where each failure is written, once.
#[cfg_attr(any(test, feature = "testing"), mockall::automock)]
pub trait Log: Send + Sync {
    fn failure(&self, failure: &Failure);
}
