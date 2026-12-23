//! The settings store port: the one file ka-desk keeps.

use std::io::ErrorKind;
use std::path::PathBuf;

/// What ka-desk keeps between runs.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Setting {
    pub instances: Vec<InstanceEntry>,
    pub last_open: Option<LastOpen>,
}

/// One listed instance, with the core folder the owner chose for it, when one was.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstanceEntry {
    pub folder: PathBuf,
    pub chosen_core: Option<PathBuf>,
}

/// The project last open, kept exactly as read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LastOpen {
    pub instance: PathBuf,
    pub project: String,
}

/// Why a settings file could not be read as a whole.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unreadable {
    NotReadable,
    NotParseable,
    UnknownKey,
    MissingValue,
    WrongKind,
}

/// What reading the settings file found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingRead {
    Absent,
    Loaded(Setting),
    /// The file was unreadable and was moved, unchanged, to `set_aside_to`.
    SetAside {
        set_aside_to: PathBuf,
        why: Unreadable,
    },
    /// The file was unreadable and could not be moved; it stays where it was.
    NotSetAside {
        path: PathBuf,
        why: Unreadable,
        failure: ErrorKind,
    },
}

/// A save that did not land; the file is as it was.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveFailure {
    pub path: PathBuf,
    pub failure: ErrorKind,
}

/// Reads and replaces ka-desk's one setting.
#[cfg_attr(any(test, feature = "testing"), mockall::automock)]
pub trait SettingsStore: Send + Sync {
    fn read(&self) -> SettingRead;
    fn save(&self, setting: &Setting) -> Result<(), SaveFailure>;
}
