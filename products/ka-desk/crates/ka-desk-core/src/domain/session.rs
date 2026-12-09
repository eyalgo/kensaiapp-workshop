//! The listed instances with the transient state a session holds about them (CP-28, CP-34).

use std::path::{Path, PathBuf};

use super::connections::Connections;
use super::project::OpenProject;
use super::setting::{InstanceEntry, LastOpen, Setting};
use super::tools::Tool;

/// Whether an instance's folder was there when ka-desk looked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Presence {
    /// The first look has not reached this instance yet.
    Unknown,
    Present,
    Missing,
}

/// Whether the session writes the setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveMode {
    Normal,
    /// The unreadable file could not be set aside, so nothing is saved this session (CP-33).
    Refusing,
}

/// Which form of the unreadable-setting notice shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeKind {
    SetAside,
    NotSetAside,
}

/// The notice and the path that follows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionNotice {
    pub kind: NoticeKind,
    pub path: PathBuf,
}

/// One listed instance. Only `entry` is ever kept; the rest is this session's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listed {
    pub entry: InstanceEntry,
    pub presence: Presence,
    /// The core the order found; never kept (CP-17).
    pub found_core: Option<PathBuf>,
    /// A kept core folder existed and could not be used (CP-20).
    pub kept_unusable: bool,
    /// The folder the owner just chose was refused (CP-21).
    pub refused_choice: bool,
}

impl Listed {
    fn new(entry: InstanceEntry) -> Self {
        Self {
            entry,
            presence: Presence::Unknown,
            found_core: None,
            kept_unusable: false,
            refused_choice: false,
        }
    }
}

/// Everything the session knows; `screen` draws the view from it.
#[derive(Debug, Clone)]
pub struct Session {
    instances: Vec<Listed>,
    last_open: Option<LastOpen>,
    save_mode: SaveMode,
    pub first_look_ended: bool,
    pub notice: Option<SessionNotice>,
    pub save_failed: bool,
    pub missing_tools: Vec<Tool>,
    /// The tools are being looked for again (the checking line shows).
    pub looking_again: bool,
    /// An instance just added, whose core is being looked for (CP-18).
    pub looking_for: Option<PathBuf>,
    /// A folder the owner chose as an instance's core, being checked (CP-56).
    pub checking_core: Option<PathBuf>,
    /// A folder chooser is open, so a second request is busy.
    pub chooser_open: bool,
    /// The project that is open, with what its readings last gave (CP-59).
    pub project: Option<OpenProject>,
    /// Each core's journey server, as the last tick found it (CP-63, CP-73).
    pub connections: Connections,
}

impl Session {
    /// A session over what was read: the entries and the last-open selection exactly as read.
    pub fn new(setting: Setting, save_mode: SaveMode, notice: Option<SessionNotice>) -> Self {
        Self {
            instances: setting.instances.into_iter().map(Listed::new).collect(),
            last_open: setting.last_open,
            save_mode,
            first_look_ended: false,
            notice,
            save_failed: false,
            missing_tools: Vec::new(),
            looking_again: false,
            looking_for: None,
            checking_core: None,
            chooser_open: false,
            project: None,
            connections: Connections::default(),
        }
    }

    pub fn save_mode(&self) -> SaveMode {
        self.save_mode
    }

    pub fn instances(&self) -> &[Listed] {
        &self.instances
    }

    pub fn instances_mut(&mut self) -> &mut [Listed] {
        &mut self.instances
    }

    /// The listed instance with this folder, if any.
    pub fn find_mut(&mut self, folder: &Path) -> Option<&mut Listed> {
        self.instances
            .iter_mut()
            .find(|listed| listed.entry.folder == folder)
    }

    /// Whether this folder is a listed instance.
    ///
    /// ```
    /// use std::path::{Path, PathBuf};
    /// use ka_desk_core::{SaveMode, Session, Setting};
    /// let mut session = Session::new(Setting::default(), SaveMode::Normal, None);
    /// session.add_instance(PathBuf::from("/work/alpha"));
    /// assert!(session.is_listed(Path::new("/work/alpha")));
    /// assert!(!session.is_listed(Path::new("/work/beta")));
    /// ```
    pub fn is_listed(&self, folder: &Path) -> bool {
        self.instances
            .iter()
            .any(|listed| listed.entry.folder == folder)
    }

    /// Appends an instance with no kept core. A folder already listed is left as it was.
    ///
    /// ```
    /// use std::path::PathBuf;
    /// use ka_desk_core::{SaveMode, Session, Setting};
    /// let mut session = Session::new(Setting::default(), SaveMode::Normal, None);
    /// assert!(session.add_instance(PathBuf::from("/work/alpha")));
    /// assert!(!session.add_instance(PathBuf::from("/work/alpha")));
    /// assert_eq!(session.instances().len(), 1);
    /// ```
    pub fn add_instance(&mut self, folder: PathBuf) -> bool {
        if self
            .instances
            .iter()
            .any(|listed| listed.entry.folder == folder)
        {
            return false;
        }
        self.instances.push(Listed::new(InstanceEntry {
            folder,
            chosen_core: None,
        }));
        true
    }

    /// Drops an instance with its kept core. False when it was not listed.
    ///
    /// ```
    /// use std::path::{Path, PathBuf};
    /// use ka_desk_core::{SaveMode, Session, Setting};
    /// let mut session = Session::new(Setting::default(), SaveMode::Normal, None);
    /// session.add_instance(PathBuf::from("/work/alpha"));
    /// assert!(session.remove_instance(Path::new("/work/alpha")));
    /// assert!(!session.remove_instance(Path::new("/work/alpha")));
    /// ```
    pub fn remove_instance(&mut self, folder: &Path) -> bool {
        let before = self.instances.len();
        self.instances
            .retain(|listed| listed.entry.folder != folder);
        self.instances.len() != before
    }

    /// The setting to save: folders, kept cores and the last-open selection as read, and nothing
    /// transient.
    pub fn setting(&self) -> Setting {
        Setting {
            instances: self
                .instances
                .iter()
                .map(|listed| listed.entry.clone())
                .collect(),
            last_open: self.last_open.clone(),
        }
    }
}

#[cfg(test)]
mod tests;
