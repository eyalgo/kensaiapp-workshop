//! The three instance intents — add, choose a core, remove — and the save they share.

use std::path::Path;

use super::Desk;
use crate::domain::command::Outcome;
use crate::domain::failure::Failure;
use crate::domain::session::SaveMode;
use crate::domain::setting::instance_name;
use crate::domain::words;
use crate::ports::CoreCheck;

impl Desk {
    /// Opens the folder chooser, lists the folder chosen, saves, then looks for its core. A
    /// cancel saves nothing; a folder already listed is left as it was.
    pub fn add_instance(&self) -> Outcome {
        if !self.begin_choosing() {
            return Outcome::Busy;
        }
        let chosen = self
            .ports
            .chooser
            .choose_folder(words::CHOOSER_INSTANCE_TITLE);
        let Some(folder) = chosen else {
            self.adjust(|session| session.chooser_open = false);
            return Outcome::Cancelled;
        };
        let added = self.adjust(|session| {
            session.chooser_open = false;
            session.notice = None;
            let added = session.add_instance(folder.clone());
            if added {
                session.looking_for = Some(folder.clone());
            }
            added
        });
        if !added {
            self.publish();
            return Outcome::Done;
        }
        self.save();
        self.publish();
        let looked = self.look_at(folder, None);
        self.update(|session| {
            session.looking_for = None;
            looked.apply(session);
        });
        Outcome::Done
    }

    /// Opens the chooser for an instance's core folder, checks the folder chosen, and keeps it
    /// only when it can serve. A refusal changes nothing that is saved; a cancel changes nothing.
    pub fn choose_instance_core(&self, instance: &Path) -> Outcome {
        if !self.lock().session.is_listed(instance) {
            return Outcome::Refused;
        }
        if !self.begin_choosing() {
            return Outcome::Busy;
        }
        let title = words::with_instance(words::CHOOSER_CORE_TITLE, &instance_name(instance));
        let Some(core) = self.ports.chooser.choose_folder(&title) else {
            self.adjust(|session| session.chooser_open = false);
            return Outcome::Cancelled;
        };
        self.update(|session| {
            session.chooser_open = false;
            session.checking_core = Some(core.clone());
            if let Some(listed) = session.find_mut(instance) {
                listed.refused_choice = false;
            }
        });
        match self.ports.cores.check_core(&core) {
            CoreCheck::Usable => {
                let canonical = self.ports.cores.canonical_folder(&core);
                self.adjust(|session| {
                    session.checking_core = None;
                    if let Some(listed) = session.find_mut(instance) {
                        listed.entry.chosen_core = Some(core.clone());
                        listed.found_core = Some(canonical);
                        listed.kept_unusable = false;
                    }
                });
                self.save();
                self.publish();
                Outcome::Done
            }
            check => {
                self.ports.log.failure(&Failure::ChosenCoreRefused {
                    instance: instance.to_path_buf(),
                    check,
                });
                self.update(|session| {
                    session.checking_core = None;
                    if let Some(listed) = session.find_mut(instance) {
                        listed.refused_choice = true;
                    }
                });
                Outcome::Refused
            }
        }
    }

    /// Drops an instance with the core folder kept for it, and saves. An unlisted instance is
    /// refused.
    pub fn remove_instance(&self, instance: &Path) -> Outcome {
        if !self.adjust(|session| session.remove_instance(instance)) {
            return Outcome::Refused;
        }
        self.save();
        self.publish();
        Outcome::Done
    }

    /// Takes the one chooser; false when one is already open.
    fn begin_choosing(&self) -> bool {
        self.adjust(|session| !std::mem::replace(&mut session.chooser_open, true))
    }

    /// Saves the setting the session holds, unless saves are refused for the session. A failed
    /// save is logged once and shown; the change stays for the session (CP-30, CP-33).
    pub(super) fn save(&self) {
        let (mode, setting) = self.adjust(|session| (session.save_mode(), session.setting()));
        if mode == SaveMode::Refusing {
            return;
        }
        let result = self.ports.settings.save(&setting);
        if let Err(failure) = &result {
            self.ports.log.failure(&Failure::SaveFailed {
                path: failure.path.clone(),
                failure: failure.failure,
            });
        }
        self.adjust(|session| session.save_failed = result.is_err());
    }
}
