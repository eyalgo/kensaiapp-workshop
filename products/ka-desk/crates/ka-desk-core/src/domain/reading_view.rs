//! Shared held-reading presentation primitives.

use super::change_marks::{Answered, Source};
use super::project::{Held, OpenProject};
use super::view::{Line, PartKey};
use super::words;
use crate::ports::{ChangeStep, Journey, Moment, Offers, OpenStation, SeedStation};

/// Where one reading stands.
pub(super) enum Status<'a, T> {
    Value(&'a T),
    /// Offered, and no answer yet.
    Unread,
    /// Not offered, or its answer could not be used and nothing was held before it.
    CannotBeShown,
    Unreachable,
}

/// While the server is lost a held value stays (CP-91). While it is connected, a reading it does
/// not offer shows nothing it held (CP-73).
pub(super) fn status<T>(held: &Held<T>, offered: bool, lost: bool) -> Status<'_, T> {
    if lost {
        return held
            .value
            .as_ref()
            .map_or(Status::Unreachable, Status::Value);
    }
    if !offered {
        return Status::CannotBeShown;
    }
    match &held.value {
        Some(value) => Status::Value(value),
        None if held.unusable => Status::CannotBeShown,
        None => Status::Unread,
    }
}

/// Where the journey reading stands, for every part and the scene alike. A reading that came
/// back and has no answer yet counts as not offered, so what was held before it is not drawn.
pub(super) fn journey_status(project: &OpenProject, offers: Offers) -> Status<'_, Journey> {
    let offered = offers.journey && !project.journey_returning;
    status(&project.journey, offered, project.lost_since.is_some())
}

/// Where the change-step reading stands, for the change in flight and the scene alike.
pub(super) fn change_status(project: &OpenProject, offers: Offers) -> Status<'_, ChangeStep> {
    status(
        &project.change_step,
        offers.change_step,
        project.lost_since.is_some(),
    )
}

/// Whether a station of the seed is one the project has open: they share a path.
pub(super) fn is_open(station: &SeedStation, open_stations: &[OpenStation]) -> bool {
    open_stations.iter().any(|open| open.path == station.path)
}

/// A line that says only its words.
pub(super) fn plain(key: &str, text: &str) -> Line {
    Line {
        key: key.into(),
        text: text.into(),
        path: None,
        old: None,
        state: None,
        lines: Vec::new(),
        marks_change: false,
        unseen: false,
        mark: None,
    }
}

/// A line that says a state can't be shown, with the state file's path to copy.
pub(super) fn state_file_line(key: &str, text: &str, path: &str, old: Option<String>) -> Line {
    let mut line = plain(key, text);
    line.path = Some(path.into());
    line.old = old;
    line
}

/// The group of the lines one source's answer drew in one part, in drawn order.
pub(super) fn answered_group(part: PartKey, source: Source, lines: &[Line]) -> Answered {
    Answered {
        part,
        source,
        keys: lines.iter().map(|line| line.key.clone()).collect(),
        held_back: Vec::new(),
    }
}

/// The mark a line carries while the reading it draws on is old.
pub(super) fn old_mark<T>(held: &Held<T>) -> Option<String> {
    old_since(held).map(read_at_mark)
}

/// When an old reading was read; nothing while the reading is not old.
pub(super) fn old_since<T>(held: &Held<T>) -> Option<&Moment> {
    held.read_at.as_ref().filter(|_| held.old)
}

/// The old mark, with the time the reading was read.
pub(super) fn read_at_mark(read_at: &Moment) -> String {
    words::fill(
        words::OLD_READ_AT,
        &[(words::TIME_READ, &read_at.clock_time)],
    )
}

#[cfg(test)]
pub(super) mod tests;
