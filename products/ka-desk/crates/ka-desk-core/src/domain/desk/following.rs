//! The follow tick and the reopening of the last project (CP-71, CP-73, CP-74, CP-79, CP-91,
//! CP-92).
//!
//! One tick asks each core what it offers, reads the open project, ends a "Reading again" that
//! has run its time, and publishes only when the view changed. Every port call is made with the
//! session lock released; what the tick needs is copied out first and applied after.

use std::path::{Path, PathBuf};
use std::time::Duration;

use super::Desk;
use crate::domain::project::{Arrival, OpenProject};
use crate::domain::session::{Presence, Session};
use crate::ports::{
    Answer, ChangeStep, Failure, Generation, Journey, Moment, Offered, Offers, Reading, ReadingAt,
    WalkStates,
};

/// How long the tick waits before the next one.
pub const FOLLOW_INTERVAL: Duration = Duration::from_millis(500);

/// What a tick reads of the open project: where, and which readings its core offers.
struct Plan {
    at: ReadingAt,
    serial: u64,
    offers: Offers,
}

/// What one reading answered, whichever of the three it was.
enum Fresh {
    Journey(Answer<Journey>),
    ChangeStep(Answer<ChangeStep>),
    WalkStates(Answer<WalkStates>),
}

impl Fresh {
    fn is_lost(&self) -> bool {
        matches!(
            self,
            Self::Journey(Answer::Lost { .. })
                | Self::ChangeStep(Answer::Lost { .. })
                | Self::WalkStates(Answer::Lost { .. })
        )
    }
}

impl Desk {
    /// Ticks forever: one tick, then a pause of `FOLLOW_INTERVAL`.
    pub fn follow(&self) -> ! {
        loop {
            self.follow_once();
            self.ports.clock.pause(FOLLOW_INTERVAL);
        }
    }

    /// One tick. It follows the reduced-motion setting on every screen, and does nothing else
    /// until the first look has ended.
    pub fn follow_once(&self) {
        self.follow_reduced_motion();
        if !self.lock().session.first_look_ended {
            return;
        }
        self.decide_reopening();
        self.ask_offers();
        if !self.reopen_pending() {
            self.read_open_project();
        }
        self.end_reading_again();
        self.publish_if_changed();
    }

    /// Once, when the body would first be the project list after the first look (CP-59): the
    /// last project is reopened when its instance is listed, present and has a core (CP-71).
    /// While a tool is missing, or a core is being looked for, an earlier screen is the body and
    /// nothing is decided yet.
    fn decide_reopening(&self) {
        self.adjust(|session| {
            if session.reopening_decided
                || !session.missing_tools.is_empty()
                || session.looking_for.is_some()
            {
                return;
            }
            session.reopening_decided = true;
            let Some(last) = session.last_open().cloned() else {
                return;
            };
            let can_read = session.instances().iter().any(|listed| {
                listed.entry.folder == last.instance
                    && listed.presence == Presence::Present
                    && listed.found_core.is_some()
            });
            if can_read {
                session.start_reopening(last.instance);
            }
        });
    }

    /// Asks each distinct core once what it offers and records the outcome. A core that cannot
    /// be asked marks the open project on it lost; one that answers hands the open project on it
    /// whether `read_journey` is listed (CP-110, CP-112). Both happen in the hold that records the
    /// connection, so no publish sees one without the other.
    fn ask_offers(&self) {
        let path = self.path_in_use();
        let project_open = self.adjust(|session| session.project.is_some());
        for core in self.adjust(distinct_cores) {
            let offered = self.ports.journey.offers(&core, &path);
            let unreachable = matches!(offered, Offered::Unreachable { .. });
            let now = (unreachable || project_open).then(|| self.ports.clock.now());
            let failure = self.adjust(|session| {
                let failure = session.connections.record(&core, &offered);
                if let (Some(now), Some(project)) = (&now, project_on(session, &core)) {
                    match &offered {
                        Offered::Unreachable { .. } => project.lose(now),
                        Offered::Connected { offers, .. } => {
                            project.see_offers(offers.journey, now);
                            project.reading_changes.take(*offers);
                        }
                    }
                }
                failure
            });
            if let Some(failure) = failure {
                self.ports.log.failure(&failure);
            }
        }
    }

    /// Reads the open project's offered readings in the order journey, change step, walk states.
    /// A reading still in flight is skipped, and a loss ends the tick's reading.
    fn read_open_project(&self) {
        let Some(plan) = self.adjust(plan_reads) else {
            return;
        };
        let wanted = [
            (Reading::Journey, plan.offers.journey),
            (Reading::ChangeStep, plan.offers.change_step),
            (Reading::WalkStates, plan.offers.walk_states),
        ];
        for (reading, offered) in wanted {
            if !offered || !self.begin_reading(&plan, reading) {
                continue;
            }
            let fresh = self.ask(reading, &plan.at);
            let now = self.ports.clock.now();
            let lost = fresh.is_lost();
            let failure = self.adjust(|session| {
                session.finish_reading(&plan.at.instance, &plan.at.project, reading);
                settle(session, &plan, reading, fresh, &now)
            });
            if let Some(failure) = failure {
                self.ports.log.failure(&failure);
            }
            if lost {
                break;
            }
        }
    }

    /// Takes the reading in flight, unless the same one of this project already is.
    fn begin_reading(&self, plan: &Plan, reading: Reading) -> bool {
        self.adjust(|session| {
            let busy = session.is_reading_now(&plan.at.instance, &plan.at.project, reading);
            if !busy {
                session.start_reading(&plan.at.instance, &plan.at.project, reading);
            }
            !busy
        })
    }

    fn ask(&self, reading: Reading, at: &ReadingAt) -> Fresh {
        match reading {
            Reading::Journey => Fresh::Journey(self.ports.journey.read_journey(at)),
            Reading::ChangeStep => Fresh::ChangeStep(self.ports.journey.read_change_step(at)),
            Reading::WalkStates => Fresh::WalkStates(self.ports.journey.read_walk_states(at)),
        }
    }

    /// Ends a "Reading again" that has run its time.
    fn end_reading_again(&self) {
        let live = self.adjust(|session| {
            session
                .project
                .as_ref()
                .is_some_and(|p| p.is_reading_again())
        });
        if !live {
            return;
        }
        let now = self.ports.clock.now();
        self.adjust(|session| {
            if let Some(project) = session.project.as_mut() {
                project.end_reading_again(&now);
            }
        });
    }
}

/// The distinct cores of the instances that are present and have one, in the list's order.
fn distinct_cores(session: &mut Session) -> Vec<PathBuf> {
    let mut cores: Vec<PathBuf> = Vec::new();
    for listed in session.instances() {
        if let (Presence::Present, Some(core)) = (listed.presence, &listed.found_core)
            && !cores.contains(core)
        {
            cores.push(core.clone());
        }
    }
    cores
}

/// The open project's reading, when its instance is listed and its core is connected.
fn plan_reads(session: &mut Session) -> Option<Plan> {
    let project = session.project.as_ref()?;
    let core = session
        .instances()
        .iter()
        .find(|listed| listed.entry.folder == project.instance)?
        .found_core
        .clone()?;
    let crate::domain::Connection::Connected { offers, .. } = session.connections.state(&core)
    else {
        return None;
    };
    Some(Plan {
        at: ReadingAt {
            core,
            instance: project.instance.clone(),
            project: project.name.clone(),
        },
        serial: project.open_serial,
        offers,
    })
}

/// The open project, when its instance is listed on `core`.
fn project_on<'a>(session: &'a mut Session, core: &Path) -> Option<&'a mut OpenProject> {
    let on_core = session.project.as_ref().is_some_and(|project| {
        session.instances().iter().any(|listed| {
            listed.entry.folder == project.instance && listed.found_core.as_deref() == Some(core)
        })
    });
    if on_core {
        session.project.as_mut()
    } else {
        None
    }
}

/// Applies one answer to the open project, if it is still the project that was read, and
/// returns the failure the answer earns, if any. A reply from a replaced server process earns
/// none and changes nothing.
fn settle(
    session: &mut Session,
    plan: &Plan,
    reading: Reading,
    fresh: Fresh,
    now: &Moment,
) -> Option<Failure> {
    if session.project.as_ref().map(|project| project.open_serial) != Some(plan.serial) {
        return None;
    }
    let current = session.connections.generation(&plan.at.core);
    match fresh {
        Fresh::Journey(answer) => land(
            session,
            plan,
            reading,
            &answer,
            current,
            |project, arrival| {
                project.apply_journey(&answer, arrival, now);
            },
        ),
        Fresh::ChangeStep(answer) => land(
            session,
            plan,
            reading,
            &answer,
            current,
            |project, arrival| {
                project.apply_change_step(&answer, arrival, now);
            },
        ),
        Fresh::WalkStates(answer) => land(
            session,
            plan,
            reading,
            &answer,
            current,
            |project, arrival| {
                project.apply_walk_states(&answer, arrival, now);
            },
        ),
    }
}

fn land<T>(
    session: &mut Session,
    plan: &Plan,
    reading: Reading,
    answer: &Answer<T>,
    current: Option<Generation>,
    apply: impl FnOnce(&mut OpenProject, Arrival),
) -> Option<Failure> {
    let stale = answer
        .generation()
        .zip(current)
        .is_some_and(|(from, current)| from < current);
    let arrival = Arrival {
        open_serial: plan.serial,
        core_generation: current.or(answer.generation()).unwrap_or(Generation(0)),
    };
    if let Some(project) = session.project.as_mut() {
        apply(project, arrival);
    }
    if stale {
        return None;
    }
    let (instance, project) = (plan.at.instance.clone(), plan.at.project.clone());
    match answer {
        Answer::Refused { .. } => Some(Failure::ProjectRefused { instance, project }),
        Answer::Unusable { kind, .. } => Some(Failure::AnswerUnusable {
            instance,
            project,
            reading,
            kind: *kind,
        }),
        Answer::Lost { cause } => {
            session
                .connections
                .lose(&plan.at.core, &instance, &project, reading, *cause)
        }
        Answer::Read { .. } | Answer::NotOffered => None,
    }
}

#[cfg(test)]
mod tests;
