//! The open project's held readings and their freshness (CP-77, CP-78, CP-91, CP-92; QC-33).
//!
//! Each of the three readings is held in one slot: the last value that was usable, when it was
//! read, which server process gave it, and whether it is old. The project also holds what ends the
//! lost state and what times "Reading again". Only what the view draws is held (QC-31).

use std::path::PathBuf;
use std::time::Duration;

use super::readings::{Answer, ChangeStep, Generation, Journey, WalkStates};
use crate::ports::Moment;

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
}

impl OpenProject {
    pub fn new(open_serial: u64, instance: PathBuf, name: String) -> Self {
        Self {
            instance,
            name,
            open_serial,
            journey: Held::default(),
            change_step: Held::default(),
            walk_states: Held::default(),
            lost_since: None,
            reading_again_until: None,
            journey_offered: true,
            journey_returning: false,
            journey_change: None,
            seen_at: None,
        }
    }

    /// Takes whether the project's server lists `read_journey`.
    pub fn see_offers(&mut self, journey: bool, now: &Moment) {
        let _ = (journey, now);
    }

    pub fn apply_journey(&mut self, answer: &Answer<Journey>, arrival: Arrival, now: &Moment) {
        self.apply(|project| &mut project.journey, answer, arrival, now);
    }

    pub fn apply_change_step(
        &mut self,
        answer: &Answer<ChangeStep>,
        arrival: Arrival,
        now: &Moment,
    ) {
        self.apply(|project| &mut project.change_step, answer, arrival, now);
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
    ) {
        if arrival.open_serial != self.open_serial {
            return;
        }
        match slot(self).take(answer, arrival.core_generation, now) {
            Landed::Valid => self.recover(now),
            Landed::Lost => self.lose(now),
            Landed::Unusable | Landed::Nothing => {}
        }
    }

    /// The first valid answer after a loss ends the lost state and starts "Reading again".
    fn recover(&mut self, now: &Moment) {
        if self.lost_since.take().is_some() {
            self.reading_again_until = Some(now.since_start + READING_AGAIN_FOR);
        }
    }

    /// A loss marks every held part old, and records when it began.
    pub fn lose(&mut self, now: &Moment) {
        self.journey.mark_old_if_held();
        self.change_step.mark_old_if_held();
        self.walk_states.mark_old_if_held();
        self.reading_again_until = None;
        self.lost_since.get_or_insert_with(|| now.clone());
    }
}

#[cfg(test)]
mod tests;
