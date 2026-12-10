//! The native-service ports: the chooser, the clipboard, the help handoff, the window, the clock,
//! the log, macOS's reduced-motion setting.

use std::path::PathBuf;
use std::time::Duration;

use crate::domain::{Failure, Warning};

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

/// macOS's motion preference, read afresh on each call.
#[cfg_attr(any(test, feature = "testing"), mockall::automock)]
pub trait MotionSetting: Send + Sync {
    /// `true` while macOS asks for reduced motion.
    fn reduced(&self) -> bool;
}

/// A point in time as the core shows it: a monotonic offset and the owner's time of day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Moment {
    /// Time since the clock began, which never decreases.
    pub since_start: Duration,
    /// The local time of day as macOS formats it for the owner, already formatted.
    pub clock_time: String,
}

/// The one owner of the clock; the core reads no other (QC-12).
#[cfg_attr(any(test, feature = "testing"), mockall::automock)]
pub trait Clock: Send + Sync {
    fn now(&self) -> Moment;
    /// Waits at least `length`.
    fn pause(&self, length: Duration);
}

/// Where each failure is written, once, and each failure an adapter continues past.
#[cfg_attr(any(test, feature = "testing"), mockall::automock)]
pub trait Log: Send + Sync {
    fn failure(&self, failure: &Failure);
    /// One `warn` line for a failure an adapter continued past (CP-94).
    fn warning(&self, warning: &Warning);
}
