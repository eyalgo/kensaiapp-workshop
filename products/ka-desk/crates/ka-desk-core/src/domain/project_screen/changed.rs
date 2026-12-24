//! The words beside a part saying the journey reading stopped being offered, or came back, and
//! how long ago (CP-439).

use std::time::Duration;

use crate::domain::age::age_words;
use crate::domain::project::{JourneyChange, OpenProject, ReadingChange};
use crate::domain::reading_view::plain;
use crate::domain::view::{Line, PartKey};
use crate::domain::words;
use crate::ports::{Moment, Reading};

const WITHDRAWN_KEY: &str = "changed-withdrawn";
const BACK_KEY: &str = "changed-back";

/// The change line for `part`: the last withdrawal or return of the journey reading with its age.
/// Nothing while the server is lost, when nothing changed, or for a part the change does not
/// reach.
pub(super) fn changed_line(project: &OpenProject, part: PartKey) -> Option<Line> {
    if project.lost_since.is_some() {
        return None;
    }
    let change = project.journey_change.as_ref()?;
    // Keyed by its kind, so the page draws a return as a new line and an older age as the same one.
    let (key, template) = match (part, change) {
        (PartKey::Stands, JourneyChange::Withdrawn(_)) => (WITHDRAWN_KEY, words::STANDS_WITHDRAWN),
        (PartKey::Stands, JourneyChange::Back(_)) => (BACK_KEY, words::STANDS_BACK),
        (PartKey::Walked, JourneyChange::Withdrawn(_)) => (WITHDRAWN_KEY, words::WALKED_WITHDRAWN),
        (PartKey::Walked, JourneyChange::Back(_)) => (BACK_KEY, words::WALKED_BACK),
        _ => return None,
    };
    let (JourneyChange::Withdrawn(moment) | JourneyChange::Back(moment)) = change;
    let age = age_words(elapsed_since(project, moment));
    Some(Line {
        marks_change: true,
        ..plain(key, &words::fill(template, &[(words::AGE, &age)]))
    })
}

/// The line for one of the two newer readings: its latest withdrawal or return with its age. It
/// is drawn while the server is lost, its age moving on, because it is not the journey reading's
/// own line (CP-577). Nothing when the reading never changed.
pub(super) fn reading_change_line(project: &OpenProject, reading: Reading) -> Option<Line> {
    let (change, shown) = project.reading_changes.line(reading)?;
    let (key, template) = match (reading, change) {
        (Reading::ChangeStep, ReadingChange::Withdrawn) => (
            "changed-change-step-withdrawn",
            words::CHANGE_STEP_WITHDRAWN,
        ),
        (Reading::ChangeStep, ReadingChange::Back) => {
            ("changed-change-step-back", words::CHANGE_STEP_BACK)
        }
        (Reading::WalkStates, ReadingChange::Withdrawn) => (
            "changed-walk-states-withdrawn",
            words::WALK_STATES_WITHDRAWN,
        ),
        (Reading::WalkStates, ReadingChange::Back) => {
            ("changed-walk-states-back", words::WALK_STATES_BACK)
        }
        (Reading::Journey, _) => return None,
    };
    let age = age_words(shown.map_or(Duration::ZERO, |moment| elapsed_since(project, moment)));
    Some(Line {
        marks_change: true,
        ..plain(key, &words::fill(template, &[(words::AGE, &age)]))
    })
}

/// Time from `moment` to the latest moment the project was given, never below zero. With nothing
/// seen after it is zero.
fn elapsed_since(project: &OpenProject, moment: &Moment) -> Duration {
    project.seen_at.as_ref().map_or(Duration::ZERO, |seen| {
        seen.since_start.saturating_sub(moment.since_start)
    })
}
