//! The kept setting's value types. An instance's identity is its folder path.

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
