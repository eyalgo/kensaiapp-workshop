//! The open project's held readings and their freshness (CP-77, CP-78, CP-91, CP-92; QC-33).
//!
//! Each of the three readings is held in one slot: the last value that was usable, when it was
//! read, which server process gave it, and whether it is old. The project also holds what ends the
//! lost state and what times "Reading again". Only what the view draws is held (QC-31).

use std::path::PathBuf;
use std::time::Duration;

use crate::ports::{Answer, ChangeStep, Generation, Journey, Moment, Offers, WalkStates};

mod kept_steps;
pub use kept_steps::KeptSteps;
pub(crate) use kept_steps::ShownStep;
mod reading_changes;
pub use reading_changes::{LatestChange, ReadingChange, ReadingChanges};

/// How long "Reading again" shows after a server answers again.
pub const READING_AGAIN_FOR: Duration = Duration::from_secs(5);

/// One held reading. A part never read has no value, no time and no generation, and it is not
/// old: it stays unavailable and never becomes empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Held<T> {
    pub value: Option<T>,
    pub read_at: Option<Moment>,
    pub old: bool,
    pub generation: Option<Generation>,
    /// The latest answer came and could not be used. A part never answered is not this.
    pub unusable: bool,
}

impl<T> Default for Held<T> {
    fn default() -> Self {
        Self {
            value: None,
            read_at: None,
            old: false,
            generation: None,
            unusable: false,
        }
    }
}

/// What an answer did to its slot, for the project to settle what follows from it.
#[derive(Clone, Copy)]
enum Landed {
    Valid,
    Unusable,
    Lost,
    Nothing,
}

impl<T: Clone> Held<T> {
    fn take(&mut self, answer: &Answer<T>, current: Generation, now: &Moment) -> Landed {
        match answer {
            Answer::Read { generation, value } if *generation >= current => {
                *self = Self {
                    value: Some(value.clone()),
                    read_at: Some(now.clone()),
                    old: false,
                    generation: Some(*generation),
                    unusable: false,
                };
                Landed::Valid
            }
            Answer::Refused { generation, .. } | Answer::Unusable { generation, .. }
                if *generation >= current =>
            {
                self.old = self.value.is_some();
                self.unusable = true;
                Landed::Unusable
            }
            Answer::Lost { .. } => Landed::Lost,
            _ => Landed::Nothing,
        }
    }

    fn mark_old_if_held(&mut self) {
        self.old = self.value.is_some();
    }
}

/// What an answer is checked against when it lands: the opening it was asked for, and the
/// generation the core's server is on now (CP-78).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Arrival {
    pub open_serial: u64,
    pub core_generation: Generation,
}

/// The last time the journey reading stopped being offered, or came back and was shown (CP-439),
/// with the moment it happened.
///
/// ```
/// use ka_desk_core::{JourneyChange, Moment};
/// use std::time::Duration;
/// let moment = Moment { since_start: Duration::from_secs(3), clock_time: "14:05".into() };
/// assert_eq!(JourneyChange::Back(moment.clone()), JourneyChange::Back(moment));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JourneyChange {
    Withdrawn(Moment),
    Back(Moment),
}

/// The project that is open, with what the three readings last gave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenProject {
    pub instance: PathBuf,
    pub name: String,
    pub open_serial: u64,
    pub journey: Held<Journey>,
    pub change_step: Held<ChangeStep>,
    /// The steps of the change in flight that the valid change-step answers gave, and which are
    /// done (CP-672 to CP-676). It is fed only by an answer the project took as valid.
    pub kept_steps: KeptSteps,
    pub walk_states: Held<WalkStates>,
    /// When the server was lost, while it has not answered since.
    pub lost_since: Option<Moment>,
    /// The time since the clock began at which "Reading again" ends.
    pub reading_again_until: Option<Duration>,
    /// Whether the project's server lists `read_journey`, as last asked while connected.
    pub journey_offered: bool,
    /// The reading is offered again and no answer has been taken since.
    pub journey_returning: bool,
    /// The last withdrawal or return the parts showed.
    pub journey_change: Option<JourneyChange>,
    /// The latest moment the project was given, so a change's age can be told.
    pub seen_at: Option<Moment>,
    /// The latest withdrawal or return of the change-step and walk-states readings.
    pub reading_changes: ReadingChanges,
    /// Whether the listing in force named `read_walk_states` when the current loss began. It is
    /// copied once per loss and read only while `lost_since` is `Some` (CP-612, CP-614).
    pub walks_listed_at_loss: bool,
}

impl OpenProject {
    pub fn new(open_serial: u64, instance: PathBuf, name: String) -> Self {
        Self {
            instance,
            name,
            open_serial,
            journey: Held::default(),
            change_step: Held::default(),
            kept_steps: KeptSteps::default(),
            walk_states: Held::default(),
            lost_since: None,
            reading_again_until: None,
            journey_offered: true,
            journey_returning: false,
            journey_change: None,
            seen_at: None,
            reading_changes: ReadingChanges::default(),
            walks_listed_at_loss: false,
        }
    }

    /// The listing in force: the journey flag held here with the two readings' last listing.
    pub(crate) fn listing(&self) -> Offers {
        self.reading_changes.listing(self.journey_offered)
    }

    /// Takes whether the project's server lists `read_journey`, asked while it is connected.
    /// A listing that drops the reading marks the withdrawal. One that brings it back waits for
    /// the first answer before the reading shows, so a value held from before is never drawn as
    /// current (CP-110, CP-112, CP-439).
    ///
    /// ```
    /// use ka_desk_core::{JourneyChange, Moment, OpenProject};
    /// use std::time::Duration;
    /// let at = |seconds| Moment { since_start: Duration::from_secs(seconds), clock_time: "14:05".into() };
    /// let mut project = OpenProject::new(1, "/work/inst".into(), "tracker18".into());
    /// project.see_offers(false, &at(10));
    /// assert!(!project.journey_offered);
    /// assert_eq!(project.journey_change, Some(JourneyChange::Withdrawn(at(10))));
    /// project.see_offers(true, &at(20));
    /// assert!(project.journey_offered && project.journey_returning);
    /// ```
    pub fn see_offers(&mut self, journey: bool, now: &Moment) {
        self.see(now);
        match (self.journey_offered, journey) {
            (true, false) => {
                if !self.journey_returning {
                    self.journey_change = Some(JourneyChange::Withdrawn(now.clone()));
                }
                self.journey_offered = false;
                self.journey_returning = false;
            }
            (false, true) => {
                self.journey_offered = true;
                self.journey_returning = true;
            }
            _ => {}
        }
    }

    /// Takes the journey reading's change kept from the same project opened before this one, on a
    /// project just made and before its first answer. A kept return stands with its moment. A kept
    /// withdrawal stands too and is marked returning, so the first usable answer turns it into the
    /// return by the rule `apply_journey` already holds (CP-596, CP-597).
    pub(crate) fn keep_journey_change(&mut self, kept: Option<&JourneyChange>) {
        self.journey_returning = matches!(kept, Some(JourneyChange::Withdrawn(_)));
        self.journey_change = kept.cloned();
    }

    /// Takes the steps kept from the same project opened before this one, on a project just made
    /// and before its first answer. `None` leaves the record empty (CP-676).
    pub(crate) fn keep_steps(&mut self, kept: Option<&KeptSteps>) {
        self.kept_steps = kept.cloned().unwrap_or_default();
    }

    pub fn apply_journey(&mut self, answer: &Answer<Journey>, arrival: Arrival, now: &Moment) {
        let landed = self.apply(|project| &mut project.journey, answer, arrival, now);
        if self.journey_returning && matches!(landed, Landed::Valid | Landed::Unusable) {
            self.journey_returning = false;
            self.journey_change = Some(JourneyChange::Back(now.clone()));
        }
    }

    pub fn apply_change_step(
        &mut self,
        answer: &Answer<ChangeStep>,
        arrival: Arrival,
        now: &Moment,
    ) {
        let landed = self.apply(|project| &mut project.change_step, answer, arrival, now);
        if let (Landed::Valid, Some(value)) = (landed, &self.change_step.value) {
            self.kept_steps.take(value);
        }
    }

    pub fn apply_walk_states(
        &mut self,
        answer: &Answer<WalkStates>,
        arrival: Arrival,
        now: &Moment,
    ) {
        self.apply(|project| &mut project.walk_states, answer, arrival, now);
    }

    /// Whether "Reading again" is showing.
    pub fn is_reading_again(&self) -> bool {
        self.reading_again_until.is_some()
    }

    /// Ends "Reading again" once `now` reaches its time. True when it ended.
    pub fn end_reading_again(&mut self, now: &Moment) -> bool {
        self.see(now);
        match self.reading_again_until {
            Some(until) if now.since_start >= until => {
                self.reading_again_until = None;
                true
            }
            _ => false,
        }
    }

    fn apply<T: Clone>(
        &mut self,
        slot: fn(&mut Self) -> &mut Held<T>,
        answer: &Answer<T>,
        arrival: Arrival,
        now: &Moment,
    ) -> Landed {
        if arrival.open_serial != self.open_serial {
            return Landed::Nothing;
        }
        let landed = slot(self).take(answer, arrival.core_generation, now);
        match landed {
            Landed::Valid => {
                self.see(now);
                self.recover(now);
            }
            Landed::Unusable => self.see(now),
            Landed::Lost => self.lose(now),
            Landed::Nothing => {}
        }
        landed
    }

    /// Keeps the latest moment the project was given.
    fn see(&mut self, now: &Moment) {
        if self
            .seen_at
            .as_ref()
            .is_none_or(|seen| now.since_start > seen.since_start)
        {
            self.seen_at = Some(now.clone());
        }
    }

    /// The first valid answer after a loss ends the lost state and starts "Reading again".
    fn recover(&mut self, now: &Moment) {
        if self.lost_since.take().is_some() {
            self.reading_again_until = Some(now.since_start + READING_AGAIN_FOR);
        }
    }

    /// A loss marks every held part old, and records when it began. When it begins, it also copies
    /// whether the listing in force named `read_walk_states`, which a later listing does not move.
    pub fn lose(&mut self, now: &Moment) {
        self.see(now);
        if self.lost_since.is_none() {
            self.walks_listed_at_loss = self.listing().walk_states;
        }
        self.journey.mark_old_if_held();
        self.change_step.mark_old_if_held();
        self.walk_states.mark_old_if_held();
        self.reading_again_until = None;
        self.lost_since.get_or_insert_with(|| now.clone());
    }
}

#[cfg(test)]
mod tests;
