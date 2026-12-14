//! The kept setting's value types. An instance's identity is its folder path.

use std::path::{Path, PathBuf};

/// An instance's display name is the last component of its folder path.
pub(super) fn instance_name(folder: &Path) -> String {
    folder
        .file_name()
        .unwrap_or(folder.as_os_str())
        .to_string_lossy()
        .into_owned()
}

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
