//! Looking for the tools and for each instance's core, with the session lock released while a
//! port runs.

use std::path::PathBuf;
use std::sync::PoisonError;

use super::Desk;
use crate::domain::core_order::decide_core;
use crate::domain::failure::Failure;
use crate::domain::session::{Presence, Session};
use crate::domain::tools::{Tool, missing_tools};
use crate::ports::{LoginPath, SearchPath};

/// What a look found about one listed instance.
pub(super) struct Looked {
    folder: PathBuf,
    presence: Presence,
    found_core: Option<PathBuf>,
    kept_unusable: bool,
}

impl Looked {
    /// Records what was found on the instance, when it is still listed.
    pub(super) fn apply(self, session: &mut Session) {
        if let Some(listed) = session.find_mut(&self.folder) {
            listed.presence = self.presence;
            listed.found_core = self.found_core;
            listed.kept_unusable = self.kept_unusable;
        }
    }
}

impl Desk {
    /// Marks each listed instance present or "Missing", finds the core of each present one, takes
    /// the login `PATH` (the start path when the shell fails), looks for the tools, ends the
    /// first look and publishes. It blocks as long as the login shell runs.
    pub fn first_look(&self) {
        let looked = self.look_at_instances();
        let path = self.take_login_path();
        let missing = self.look_for_tools(&path);
        *self
            .looked_on
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = path;
        self.update(|session| {
            for found in looked {
                found.apply(session);
            }
            session.missing_tools = missing;
            session.first_look_ended = true;
        });
    }

    /// Looks for the tools again, but only while one is missing, and only once the first look has
    /// ended: the first look is already running before that. The checking line shows while it
    /// looks (CP-11).
    pub fn window_came_to_front(&self) {
        if !self.tools_are_owed() {
            return;
        }
        self.look_again();
    }

    /// Looks again on the same `PATH`, showing the checking line while it looks. The login shell
    /// never runs again.
    pub fn check_tools_again(&self) {
        if !self.lock().session.first_look_ended {
            return;
        }
        self.look_again();
    }

    /// The second look both triggers share: the checking line, the look, then its result.
    fn look_again(&self) {
        self.update(|session| session.looking_again = true);
        let missing = self.look_for_tools(&self.path_in_use());
        self.update(|session| {
            session.looking_again = false;
            session.missing_tools = missing;
        });
    }

    fn tools_are_owed(&self) -> bool {
        let state = self.lock();
        state.session.first_look_ended && !state.session.missing_tools.is_empty()
    }

    pub(super) fn path_in_use(&self) -> SearchPath {
        self.looked_on
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// The needed tools the path lacks, each logged once.
    fn look_for_tools(&self, path: &SearchPath) -> Vec<Tool> {
        let missing = missing_tools(&*self.ports.finder, &*self.ports.login, path);
        for tool in &missing {
            self.ports.log.failure(&Failure::ToolMissing {
                tool: tool.program().into(),
            });
        }
        missing
    }

    /// The login shell's `PATH`, or the start path with one failure logged.
    fn take_login_path(&self) -> SearchPath {
        match self.ports.login.login_path() {
            LoginPath::Taken(path) => path,
            LoginPath::Failed(failure) => {
                self.ports.log.failure(&Failure::LoginShellFailed(failure));
                self.path_in_use()
            }
        }
    }

    /// Whether each listed instance is there, and the core of each one that is. A "Missing"
    /// instance gets no core lookup (CP-26).
    fn look_at_instances(&self) -> Vec<Looked> {
        let listed: Vec<_> = self
            .lock()
            .session
            .instances()
            .iter()
            .map(|listed| listed.entry.clone())
            .collect();
        listed
            .into_iter()
            .map(|entry| self.look_at(entry.folder, entry.chosen_core))
            .collect()
    }

    pub(super) fn look_at(&self, folder: PathBuf, kept: Option<PathBuf>) -> Looked {
        if !self.ports.cores.instance_present(&folder) {
            return Looked {
                folder,
                presence: Presence::Missing,
                found_core: None,
                kept_unusable: false,
            };
        }
        let decision = decide_core(&*self.ports.cores, &folder, kept.as_deref());
        if decision.found.is_none() {
            self.ports.log.failure(&Failure::CoreNotFound {
                instance: folder.clone(),
            });
        }
        Looked {
            folder,
            presence: Presence::Present,
            found_core: decision
                .found
                .map(|(core, _)| self.ports.cores.canonical_folder(&core)),
            kept_unusable: decision.kept_unusable,
        }
    }
}
