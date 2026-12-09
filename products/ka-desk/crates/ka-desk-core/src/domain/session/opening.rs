//! The opening in flight and each instance's project-name lines (CP-61 to CP-70).
//!
//! One opening is in flight at a time, under any instance. A token counter tells a second
//! opening from the first, so an answer to the first no longer counts (CP-65).

use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// An opening in flight: the instance, the name as typed and its replacement token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Opening {
    pub instance: PathBuf,
    pub name: String,
    pub token: u64,
}

/// What an instance's project-name line shows after an opening ended without a project.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Ended {
    Refused { name: String, text: String },
    Unusable { name: String },
}

/// The opening in flight, the lines each instance shows, and a reopening waiting its turn.
#[derive(Debug, Clone, Default)]
pub struct Openings {
    last_token: u64,
    current: Option<Opening>,
    ended: HashMap<PathBuf, Ended>,
    reopening: Option<PathBuf>,
}

impl Openings {
    /// Starts an opening, replacing any in flight, and clears the instance's earlier lines.
    pub fn begin(&mut self, instance: PathBuf, name: String) -> u64 {
        self.last_token += 1;
        let token = self.last_token;
        self.ended.remove(&instance);
        self.current = Some(Opening {
            instance,
            name,
            token,
        });
        token
    }

    pub fn is_current(&self, token: u64) -> bool {
        self.current
            .as_ref()
            .is_some_and(|open| open.token == token)
    }

    pub fn current(&self) -> Option<&Opening> {
        self.current.as_ref()
    }

    /// Whether the instance's name is being read now.
    pub fn is_reading(&self, instance: &Path) -> bool {
        self.current
            .as_ref()
            .is_some_and(|open| open.instance == instance)
    }

    /// Ends the opening when `token` is the current one. False when it is not.
    pub fn end(&mut self, token: u64) -> bool {
        self.finish(token).is_some()
    }

    /// Ends the opening with the server's refusal, shown under its instance.
    pub fn refuse(&mut self, token: u64, text: String) -> bool {
        self.end_with(token, |name| Ended::Refused { name, text })
    }

    /// Ends the opening with "could not use the answer", shown under its instance.
    pub fn unusable(&mut self, token: u64) -> bool {
        self.end_with(token, |name| Ended::Unusable { name })
    }

    pub fn refusal_of(&self, instance: &Path) -> Option<&str> {
        match self.ended.get(instance) {
            Some(Ended::Refused { text, .. }) => Some(text),
            _ => None,
        }
    }

    /// The name the instance's last ended opening asked for, while its line shows.
    pub fn asked_name_of(&self, instance: &Path) -> Option<&str> {
        match self.ended.get(instance)? {
            Ended::Refused { name, .. } | Ended::Unusable { name } => Some(name),
        }
    }

    pub fn unusable_of(&self, instance: &Path) -> bool {
        matches!(self.ended.get(instance), Some(Ended::Unusable { .. }))
    }

    /// Clears every instance's refusal and unusable line (CP-68).
    pub fn clear_lines(&mut self) {
        self.ended.clear();
    }

    pub fn start_reopening(&mut self, instance: PathBuf) {
        self.reopening = Some(instance);
    }

    pub fn pending_reopening(&self) -> Option<&Path> {
        self.reopening.as_deref()
    }

    pub fn end_reopening(&mut self) {
        self.reopening = None;
    }

    /// Drops an opening and a pending reopening on this instance, and its lines.
    pub fn drop_instance(&mut self, instance: &Path) {
        if self.is_reading(instance) {
            self.current = None;
        }
        if self.reopening.as_deref() == Some(instance) {
            self.reopening = None;
        }
        self.ended.remove(instance);
    }

    fn finish(&mut self, token: u64) -> Option<Opening> {
        if self.is_current(token) {
            self.current.take()
        } else {
            None
        }
    }

    fn end_with(&mut self, token: u64, ended: impl FnOnce(String) -> Ended) -> bool {
        match self.finish(token) {
            Some(open) => {
                self.ended.insert(open.instance, ended(open.name));
                true
            }
            None => false,
        }
    }
}
