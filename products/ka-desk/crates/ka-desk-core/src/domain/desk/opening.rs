//! Opening a named project (CP-62 to CP-69, CP-77, CP-78, CP-93).
//!
//! The reading runs with the session lock released. When it returns, one check under the lock
//! drops an answer whose opening was replaced or whose instance was removed, before anything of
//! it is applied.

use std::path::{Path, PathBuf};

use super::{Desk, project_on};
use crate::domain::command::Outcome;
use crate::domain::connections::Connection;
use crate::domain::project::{Arrival, OpenProject, ReadingChanges};
use crate::domain::session::{Presence, Session};
use crate::ports::{
    Answer, Failure, Generation, Journey, LossCause, Moment, Offers, Reading, ReadingAt,
};

/// What an answer to an opening did to the session.
enum Landed {
    /// The opening was replaced or its instance removed: nothing was applied.
    Dropped,
    /// A project opened, and the last-open selection is set.
    Opened,
    /// No project opened. The failure, if the answer earns one, is still to be logged.
    Ended(Option<Failure>),
    /// No project opened because the server was lost or did not offer the reading. A reopening
    /// stays pending and asks again on the next tick.
    Retry(Option<Failure>),
}

/// The opening an answer is for: its token, and the generation of the core's connection when
/// it asked. An answer that lands once the core stands at a newer one is late (CP-629).
#[derive(Clone, Copy)]
struct Asked {
    token: u64,
    generation: Option<Generation>,
}

/// Where a pending reopening stands.
enum Reopening {
    /// Its instance is no longer listed, present or with a core, so it is dropped.
    Gone,
    /// Its server cannot read a project yet; the next tick asks again.
    Waiting,
    Ready {
        name: String,
        core: PathBuf,
    },
}

impl Desk {
    /// Reads the journey of the project the owner named, as typed, and opens it when the server
    /// answers with it. A name that is only spaces, and an instance that cannot read a project
    /// now, are refused with no reading. Returns `Done` once the answer is applied or dropped.
    pub fn open_project(&self, instance: &Path, name: &str) -> Outcome {
        if name.chars().all(|character| character == ' ') {
            return Outcome::Refused;
        }
        let Some(core) = self.adjust(|session| core_that_can_read(session, instance)) else {
            return Outcome::Refused;
        };
        let token = self.update(|session| {
            session.end_reopening();
            session.begin_opening(instance.to_path_buf(), name.to_string())
        });
        let at = ReadingAt {
            core,
            instance: instance.to_path_buf(),
            project: name.to_string(),
        };
        self.ask_and_apply(token, &at, true);
        Outcome::Done
    }

    /// Reopens the last project when a reopening is pending (CP-71) and the instance's server can
    /// read it now. True while a reopening is pending, so the tick reads nothing else for it.
    pub(super) fn reopen_pending(&self) -> bool {
        let Some(instance) =
            self.adjust(|session| session.pending_reopening().map(Path::to_path_buf))
        else {
            return false;
        };
        match self.adjust(|session| reopening_of(session, &instance)) {
            Reopening::Gone => self.adjust(Session::end_reopening),
            Reopening::Waiting => {}
            Reopening::Ready { name, core } => {
                let token =
                    self.update(|session| session.begin_opening(instance.clone(), name.clone()));
                let at = ReadingAt {
                    core,
                    instance,
                    project: name,
                };
                if !matches!(self.ask_and_apply(token, &at, false), Landed::Retry(_)) {
                    self.adjust(Session::end_reopening);
                }
            }
        }
        true
    }

    /// Asks `read_journey` with the lock released, then applies the answer under the token and
    /// does what it calls for: save and publish a project that opened, or log and publish an
    /// opening that ended. A reopening saves nothing, since the selection is already kept.
    fn ask_and_apply(&self, token: u64, at: &ReadingAt, save: bool) -> Landed {
        let asked = self.adjust(|session| {
            session.start_reading(&at.instance, &at.project, Reading::Journey);
            Asked {
                token,
                generation: session.connections.generation(&at.core),
            }
        });
        let answer = self.ports.journey.read_journey(at);
        let now = self.ports.clock.now();
        let landed = self.adjust(|session| {
            session.finish_reading(&at.instance, &at.project, Reading::Journey);
            land(session, asked, at, answer, &now)
        });
        match &landed {
            Landed::Dropped => {}
            Landed::Opened => {
                if save {
                    self.save();
                }
                self.publish();
            }
            Landed::Ended(failure) | Landed::Retry(failure) => {
                if let Some(failure) = failure {
                    self.ports.log.failure(failure);
                }
                self.publish();
            }
        }
        landed
    }
}

fn reopening_of(session: &Session, instance: &Path) -> Reopening {
    let kept = session.last_open().filter(|last| last.instance == instance);
    let core = session
        .instances()
        .iter()
        .find(|listed| listed.entry.folder == instance && listed.presence == Presence::Present)
        .and_then(|listed| listed.found_core.clone());
    let (Some(kept), Some(core)) = (kept, core) else {
        return Reopening::Gone;
    };
    if session.connections.offers_read_journey(&core) {
        Reopening::Ready {
            name: kept.project.clone(),
            core,
        }
    } else {
        Reopening::Waiting
    }
}

/// The instance's core, when the instance is listed and present and its core is connected and
/// offers `read_journey` (CP-61, CP-63).
fn core_that_can_read(session: &Session, instance: &Path) -> Option<PathBuf> {
    let listed = session
        .instances()
        .iter()
        .find(|listed| listed.entry.folder == instance)?;
    let core = listed.found_core.clone()?;
    (listed.presence == Presence::Present && session.connections.offers_read_journey(&core))
        .then_some(core)
}

/// Applies the answer to the opening `token` asked for, if that opening is still the one in
/// flight (CP-65, CP-78).
fn land(
    session: &mut Session,
    asked: Asked,
    at: &ReadingAt,
    answer: Answer<Journey>,
    now: &Moment,
) -> Landed {
    if !session.opening_is_current(asked.token) || !session.is_listed(&at.instance) {
        return Landed::Dropped;
    }
    let current = session.connections.generation(&at.core);
    if is_from_an_older_process(&answer, current) {
        session.end_opening(asked.token);
        return Landed::Dropped;
    }
    match answer {
        Answer::Read { generation, .. } => {
            let arrival = Arrival {
                open_serial: asked.token,
                core_generation: current.unwrap_or(generation),
            };
            open(session, at, &answer, arrival, now);
            Landed::Opened
        }
        Answer::Refused { text, .. } => {
            session.refuse_opening(asked.token, text);
            Landed::Ended(Some(Failure::ProjectRefused {
                instance: at.instance.clone(),
                project: at.project.clone(),
            }))
        }
        Answer::Unusable { kind, .. } => {
            session.opening_unusable(asked.token);
            Landed::Ended(Some(Failure::AnswerUnusable {
                instance: at.instance.clone(),
                project: at.project.clone(),
                reading: Reading::Journey,
                kind,
            }))
        }
        Answer::Lost { cause } => {
            session.end_opening(asked.token);
            Landed::Retry(lose(session, at, cause, now, asked))
        }
        Answer::NotOffered => {
            session.end_opening(asked.token);
            Landed::Retry(None)
        }
    }
}

/// Whether the answer came from a server process older than the core's current one (CP-78).
fn is_from_an_older_process(answer: &Answer<Journey>, current: Option<Generation>) -> bool {
    matches!((answer.generation(), current), (Some(from), Some(current)) if from < current)
}

/// Opens the project the answer read: the opening ends, the project is held and the last-open
/// selection names it (CP-69). The same project opened again keeps the journey reading's change
/// (CP-596, CP-597) and the steps its change-step answers gave (CP-676). The list closes as it opens (CP-67), so every instance's refusal
/// and unusable line goes with it (CP-68).
fn open(
    session: &mut Session,
    at: &ReadingAt,
    answer: &Answer<Journey>,
    arrival: Arrival,
    now: &Moment,
) {
    let token = arrival.open_serial;
    let mut project = OpenProject::new(token, at.instance.clone(), at.project.clone());
    let outgoing = same_project(session, at);
    project.keep_journey_change(outgoing.and_then(|open| open.journey_change.as_ref()));
    project.keep_steps(outgoing.map(|open| &open.kept_steps));
    project.apply_journey(answer, arrival, now);
    project.reading_changes = reading_changes_at_opening(session, at);
    session.end_opening(token);
    session.clear_project_lines();
    session.project = Some(project);
    session.set_last_open(&at.instance, &at.project);
}

/// The project already open, when it is the one the opening names (same instance, same name).
fn same_project<'a>(session: &'a Session, at: &ReadingAt) -> Option<&'a OpenProject> {
    session
        .project
        .as_ref()
        .filter(|open| open.instance == at.instance && open.name == at.project)
}

/// The two newer readings' changes for the project opening: the listing in force counts as the
/// one before, and the same project's lines are kept through it (CP-574, CP-577). Any other
/// project starts with none, which ends every line.
fn reading_changes_at_opening(session: &Session, at: &ReadingAt) -> ReadingChanges {
    let offers = match session.connections.state(&at.core) {
        Connection::Connected { offers, .. } => offers,
        _ => Offers::default(),
    };
    let kept = same_project(session, at).map(|open| &open.reading_changes);
    ReadingChanges::baseline(offers, kept)
}

/// Notes the loss of the core's server and returns the failure line it earns, when it earns one.
/// In the same hold the project open on that core counts as lost, so no publish sees the
/// connection marked without it (CP-616, CP-617), unless the answer is late: the core listed or
/// answered again since the opening asked, so the loss is not news about the server in force
/// (CP-629).
fn lose(
    session: &mut Session,
    at: &ReadingAt,
    cause: LossCause,
    now: &Moment,
    asked: Asked,
) -> Option<Failure> {
    let late = session.connections.generation(&at.core) > asked.generation;
    let failure =
        session
            .connections
            .lose(&at.core, &at.instance, &at.project, Reading::Journey, cause);
    if let Some(project) = project_on(session, &at.core).filter(|_| !late) {
        project.lose(now);
    }
    failure
}

#[cfg(test)]
mod tests;
