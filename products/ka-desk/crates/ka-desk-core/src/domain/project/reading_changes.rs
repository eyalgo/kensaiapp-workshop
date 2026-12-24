//! The two newer readings' latest withdrawal or return, from the listings taken while a project is
//! open (CP-574, CP-575, CP-577).
//!
//! `read_change_step` and `read_walk_states` are each told apart from `read_journey`, whose own
//! change is `JourneyChange`. Only what *Running now* draws is held (QC-31).

use crate::ports::{Moment, Offers, Reading};

/// What a listing did to one of the two readings: it stopped naming it, or named it again.
///
/// ```
/// use ka_desk_core::ReadingChange;
/// assert_ne!(ReadingChange::Withdrawn, ReadingChange::Back);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadingChange {
    Withdrawn,
    Back,
}

/// The latest withdrawal or return of one reading, and the moment a publish first showed it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Latest {
    change: ReadingChange,
    first_shown: Option<Moment>,
}

/// One reading: whether the last listing named it, and its latest change.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Track {
    listed_before: bool,
    latest: Option<Latest>,
}

/// For `read_change_step` and `read_walk_states` each, whether the last listing named it and that
/// reading's latest withdrawal or return. A new value names no reading as listed before, so it
/// draws nothing until a project is opened through the desk.
///
/// ```
/// use ka_desk_core::{OpenProject, ReadingChanges};
/// let project = OpenProject::new(1, "/work/inst".into(), "tracker18".into());
/// assert_eq!(project.reading_changes, ReadingChanges::default());
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReadingChanges {
    change_step: Track,
    walk_states: Track,
}

impl ReadingChanges {
    pub(crate) fn baseline(_offers: Offers, _kept: Option<&Self>) -> Self {
        todo!("the baseline at opening")
    }

    pub(crate) fn take(&mut self, _offers: Offers) {
        todo!("taking one listing")
    }

    pub(crate) fn stamp(&mut self, _now: &Moment) {
        todo!("stamping the first-shown moment")
    }

    pub(crate) fn line(&self, _reading: Reading) -> Option<(ReadingChange, Option<&Moment>)> {
        todo!("reading one reading's line")
    }
}

#[cfg(test)]
mod tests;
