//! The local-environment ports: an instance's core, the login shell's `PATH`, the tool look.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// The `CORE=` line of an instance's `.env`, already resolved from the instance's folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoreLine {
    Absent,
    Names(PathBuf),
}

/// Whether a candidate core folder can serve.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoreCheck {
    Usable,
    Gone,
    NotAFolder,
    LacksEntries,
    Relative,
}

/// Where an instance's KensaiApp core is and whether it serves.
#[cfg_attr(any(test, feature = "testing"), mockall::automock)]
pub trait InstanceCores: Send + Sync {
    fn instance_present(&self, folder: &Path) -> bool;
    fn core_line(&self, instance: &Path) -> CoreLine;
    fn own_core_folder(&self, instance: &Path) -> Option<PathBuf>;
    fn check_core(&self, folder: &Path) -> CoreCheck;
    /// The folder with its links resolved, or as given when it cannot be resolved (CP-72).
    fn canonical_folder(&self, folder: &Path) -> PathBuf;
}

/// An ordered list of folders to look for programs in.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SearchPath(Vec<PathBuf>);

impl SearchPath {
    pub fn new(folders: Vec<PathBuf>) -> Self {
        Self(folders)
    }

    /// Splits a colon-separated `PATH` value, keeping the order and dropping empty entries.
    ///
    /// ```
    /// use ka_desk_core::SearchPath;
    /// assert_eq!(SearchPath::from_path_value("a::b:").folders().len(), 2);
    /// ```
    pub fn from_path_value(value: &str) -> Self {
        Self(
            value
                .split(':')
                .filter(|entry| !entry.is_empty())
                .map(PathBuf::from)
                .collect(),
        )
    }

    pub fn folders(&self) -> &[PathBuf] {
        &self.0
    }
}

/// Why the login shell gave no `PATH`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoginFailure {
    CouldNotStart(ErrorKind),
    Exited(Option<i32>),
    PrintedNoPath,
    TimedOut,
}

impl LoginFailure {
    /// The failure's kind as a log line names it, without the exit code or the error's words.
    pub fn category(&self) -> &'static str {
        match self {
            Self::CouldNotStart(_) => "could_not_start",
            Self::Exited(_) => "exited",
            Self::PrintedNoPath => "printed_no_path",
            Self::TimedOut => "timed_out",
        }
    }
}

/// What asking the login shell for `PATH` gave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoginPath {
    Taken(SearchPath),
    Failed(LoginFailure),
}

/// Whether macOS's developer tools are installed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeveloperTools {
    Present,
    Absent,
}

/// The owner's login environment.
#[cfg_attr(any(test, feature = "testing"), mockall::automock)]
pub trait LoginEnvironment: Send + Sync {
    fn login_path(&self) -> LoginPath;
    fn developer_tools(&self) -> DeveloperTools;
}

/// Finds programs on a search path without running them.
#[cfg_attr(any(test, feature = "testing"), mockall::automock)]
pub trait ToolFinder: Send + Sync {
    fn executables_named(&self, path: &SearchPath, program: &str) -> Vec<PathBuf>;
}

#[cfg(test)]
mod tests;
