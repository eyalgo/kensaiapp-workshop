//! The listed instances with the transient state a session holds about them (CP-28, CP-34).

use std::path::{Path, PathBuf};

mod opening;

pub use opening::Opening;
use opening::Openings;

use super::change_marks::ChangeMarks;
use super::connections::Connections;
use super::project::OpenProject;
use super::readings::Reading;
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
    openings: Openings,
    /// Readings of a project asked for and not yet answered: instance, name, reading.
    reading_now: Vec<(PathBuf, String, Reading)>,
    /// Whether the last project's reopening has been decided, which happens once.
    pub reopening_decided: bool,
    /// Whether macOS asked for reduced motion when it was last read.
    pub reduced_motion: bool,
    /// What the project view last drew, with the marks standing on it. Never kept (CP-522).
    pub marks: ChangeMarks,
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
            openings: Openings::default(),
            reading_now: Vec::new(),
            reopening_decided: false,
            reduced_motion: false,
            marks: ChangeMarks::default(),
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
        let removed = self.instances.len() != before;
        if removed {
            if self
                .project
                .as_ref()
                .is_some_and(|open| open.instance == folder)
            {
                self.project = None;
            }
            self.openings.drop_instance(folder);
        }
        removed
    }

    /// The project last open, as the setting would keep it.
    pub fn last_open(&self) -> Option<&LastOpen> {
        self.last_open.as_ref()
    }

    /// Sets the last-open selection. Only an opening that found its project does (CP-69).
    pub fn set_last_open(&mut self, instance: &Path, project: &str) {
        self.last_open = Some(LastOpen {
            instance: instance.to_path_buf(),
            project: project.to_string(),
        });
    }

    /// Starts an opening of `name` under `instance`, replacing any in flight (CP-65). The
    /// instance's refusal and unusable lines go. Returns the opening's token.
    pub fn begin_opening(&mut self, instance: PathBuf, name: String) -> u64 {
        self.openings.begin(instance, name)
    }

    pub fn opening(&self) -> Option<&Opening> {
        self.openings.current()
    }

    pub fn opening_is_current(&self, token: u64) -> bool {
        self.openings.is_current(token)
    }

    /// Whether the instance's project name is being read now.
    pub fn is_reading(&self, instance: &Path) -> bool {
        self.openings.is_reading(instance)
    }

    /// Ends the opening when `token` is still current. False when a later opening replaced it.
    pub fn end_opening(&mut self, token: u64) -> bool {
        self.openings.end(token)
    }

    /// Ends the opening with the server's refusal (CP-66). The last-open selection stays.
    pub fn refuse_opening(&mut self, token: u64, text: String) -> bool {
        self.openings.refuse(token, text)
    }

    /// Ends the opening with "could not use the answer" (CP-67).
    pub fn opening_unusable(&mut self, token: u64) -> bool {
        self.openings.unusable(token)
    }

    pub fn refusal_of(&self, instance: &Path) -> Option<&str> {
        self.openings.refusal_of(instance)
    }

    /// The name the instance's refused or unusable opening asked for, while its line shows.
    pub fn asked_name_of(&self, instance: &Path) -> Option<&str> {
        self.openings.asked_name_of(instance)
    }

    pub fn unusable_of(&self, instance: &Path) -> bool {
        self.openings.unusable_of(instance)
    }

    /// Clears every instance's refusal and unusable line, as the list closing does (CP-68).
    pub fn clear_project_lines(&mut self) {
        self.openings.clear_lines();
    }

    /// Notes that a reading of this project has been asked for and not yet answered.
    pub fn start_reading(&mut self, instance: &Path, project: &str, reading: Reading) {
        self.reading_now
            .push((instance.to_path_buf(), project.to_string(), reading));
    }

    /// Notes one asked-for reading of this project as answered.
    pub fn finish_reading(&mut self, instance: &Path, project: &str, reading: Reading) {
        let held = self
            .reading_now
            .iter()
            .position(|(at, name, taken)| at == instance && name == project && *taken == reading);
        if let Some(index) = held {
            self.reading_now.remove(index);
        }
    }

    /// Whether this reading of this project is asked for and not yet answered.
    pub fn is_reading_now(&self, instance: &Path, project: &str, reading: Reading) -> bool {
        self.reading_now
            .iter()
            .any(|(at, name, taken)| at == instance && name == project && *taken == reading)
    }

    /// Marks the last project as waiting to be opened again on this instance (CP-71).
    pub fn start_reopening(&mut self, instance: PathBuf) {
        self.openings.start_reopening(instance);
    }

    pub fn pending_reopening(&self) -> Option<&Path> {
        self.openings.pending_reopening()
    }

    pub fn end_reopening(&mut self) {
        self.openings.end_reopening();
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
