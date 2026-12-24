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

impl Track {
    /// Takes whether a listing named the reading. A change replaces the latest one and leaves it
    /// unshown; a listing that repeats the last one changes nothing.
    fn take(&mut self, named: bool) {
        let change = match (self.listed_before, named) {
            (true, false) => Some(ReadingChange::Withdrawn),
            (false, true) if self.is(ReadingChange::Withdrawn) => Some(ReadingChange::Back),
            _ => None,
        };
        if let Some(change) = change {
            self.latest = Some(Latest {
                change,
                first_shown: None,
            });
        }
        self.listed_before = named;
    }

    fn is(&self, change: ReadingChange) -> bool {
        self.latest
            .as_ref()
            .is_some_and(|latest| latest.change == change)
    }

    fn stamp(&mut self, now: &Moment) {
        if let Some(latest) = self.latest.as_mut() {
            latest.first_shown.get_or_insert_with(|| now.clone());
        }
    }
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
    /// The value for a project just opened: the offers in force count as the listing before, and
    /// the lines of `kept`, the same project's value from before, stand with their first-shown
    /// moments.
    pub(crate) fn baseline(offers: Offers, kept: Option<&Self>) -> Self {
        let mut changes = kept.cloned().unwrap_or_default();
        changes.change_step.listed_before = offers.change_step;
        changes.walk_states.listed_before = offers.walk_states;
        changes
    }

    /// Takes one listing's offers. The journey's own listing is `OpenProject::see_offers`'s.
    pub(crate) fn take(&mut self, offers: Offers) {
        self.change_step.take(offers.change_step);
        self.walk_states.take(offers.walk_states);
    }

    /// Sets the moment a publish first showed each line that has none yet.
    pub(crate) fn stamp(&mut self, now: &Moment) {
        self.change_step.stamp(now);
        self.walk_states.stamp(now);
    }

    /// One reading's line: its kind, and the moment a publish first showed it once one has. The
    /// journey reading has none here.
    pub(crate) fn line(&self, reading: Reading) -> Option<(ReadingChange, Option<&Moment>)> {
        let track = match reading {
            Reading::ChangeStep => &self.change_step,
            Reading::WalkStates => &self.walk_states,
            Reading::Journey => return None,
        };
        let latest = track.latest.as_ref()?;
        Some((latest.change, latest.first_shown.as_ref()))
    }
}

#[cfg(test)]
mod tests;
