//! The words beside a part saying the journey reading stopped being offered, or came back, and
//! how long ago (CP-439).

use std::time::Duration;

use super::{OpenProject, plain};
use crate::domain::project::JourneyChange;
use crate::domain::view::{Line, PartKey};
use crate::domain::words;

const WITHDRAWN_KEY: &str = "changed-withdrawn";
const BACK_KEY: &str = "changed-back";

const SECONDS_PER_MINUTE: u64 = 60;
const SECONDS_PER_HOUR: u64 = 60 * SECONDS_PER_MINUTE;
const SECONDS_PER_DAY: u64 = 24 * SECONDS_PER_HOUR;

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
    let age = age_words(elapsed_since(project, change));
    Some(Line {
        marks_change: true,
        ..plain(key, &words::fill(template, &[(words::AGE, &age)]))
    })
}

/// Time from the change to the latest moment the project was given, never below zero. With
/// nothing seen after the change it is zero.
fn elapsed_since(project: &OpenProject, change: &JourneyChange) -> Duration {
    let (JourneyChange::Withdrawn(moment) | JourneyChange::Back(moment)) = change;
    project.seen_at.as_ref().map_or(Duration::ZERO, |seen| {
        seen.since_start.saturating_sub(moment.since_start)
    })
}

/// The age in whole units, each by the first threshold the time is below. Never rounded up.
fn age_words(elapsed: Duration) -> String {
    let seconds = elapsed.as_secs();
    let counted = |template: &str, unit: u64| {
        words::fill(
            template,
            &[(words::AGE_COUNT, &(seconds / unit).to_string())],
        )
    };
    if seconds < SECONDS_PER_MINUTE {
        words::AGE_JUST_NOW.to_string()
    } else if seconds < SECONDS_PER_HOUR {
        counted(words::AGE_MINUTES, SECONDS_PER_MINUTE)
    } else if seconds < SECONDS_PER_DAY {
        counted(words::AGE_HOURS, SECONDS_PER_HOUR)
    } else if seconds < 2 * SECONDS_PER_DAY {
        words::AGE_ONE_DAY.to_string()
    } else {
        counted(words::AGE_DAYS, SECONDS_PER_DAY)
    }
}
