//! The project view's header, title, lost line and five parts, built from the open project's
//! held readings (CP-80 to CP-92). Only what the readings give is drawn, and a part the readings
//! cannot fill says so in words and never shows as empty.

mod changed;
mod running;
mod stands;

use self::changed::changed_line;
use self::running::running_part;
use self::stands::stands_part;
use super::change_marks::{Answered, Source};
use super::project::{Held, OpenProject};
use super::readings::{ChangeStep, Journey, Offers, OpenStation, SeedStation, WalkCase};
use super::setting::instance_name;
use super::view::{Line, Part, PartKey};
use super::words;
use crate::ports::Moment;

/// What the project view draws, apart from its instance and the project list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectScreen {
    pub title: String,
    pub state: String,
    pub old: Option<String>,
    pub lost: Option<String>,
    pub reading_again: Option<String>,
    pub parts: Vec<Part>,
    /// The lines each reading's answer drew, part by part, for the change marks.
    pub answered: Vec<Answered>,
    /// Whether the state words come from a walk-states answer.
    pub state_from_answer: bool,
}

/// The project view's contents. `offers` is what the project's core lists now. While the server
/// is lost every held reading stays, marked old (CP-91). While it is connected, a reading it no
/// longer offers shows nothing it held (CP-73).
pub fn project_screen(project: &OpenProject, offers: Offers) -> ProjectScreen {
    let walks_shown = offers.walk_states || project.lost_since.is_some();
    let running = walks_shown && walk_is_running(project);
    let old = walks_shown && project.walk_states.old;
    let walks = status(
        &project.walk_states,
        offers.walk_states,
        project.lost_since.is_some(),
    );
    let (running_now, mut answered) = running_part(project, offers);
    let (stands, stands_answered) = stands_part(project, offers);
    let (walked, walked_answered) = walked_part(project, offers);
    answered.extend(stands_answered);
    answered.extend(walked_answered);
    ProjectScreen {
        title: title_of(&project.name, running, old),
        state: state_words(running).to_string(),
        old: old.then(|| words::OLD.to_string()),
        lost: lost_line(project),
        reading_again: project
            .is_reading_again()
            .then(|| words::with_instance(words::READING_AGAIN, &instance_name(&project.instance))),
        parts: vec![waits_part(), running_now, stands, next_part(), walked],
        answered,
        state_from_answer: matches!(walks, Status::Value(_)),
    }
}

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

/// Where the change-step reading stands, for *Running now* and the scene alike.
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
        lines: Vec::new(),
        marks_change: false,
        mark: None,
    }
}

/// The group of the lines one source's answer drew in one part, in drawn order.
pub(super) fn answered_group(part: PartKey, source: Source, lines: &[Line]) -> Answered {
    Answered {
        part,
        source,
        keys: lines.iter().map(|line| line.key.clone()).collect(),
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

fn walk_is_running(project: &OpenProject) -> bool {
    project.walk_states.value.as_ref().is_some_and(|states| {
        states
            .walks
            .iter()
            .any(|walk| walk.case == WalkCase::Running)
    })
}

fn state_words(running: bool) -> &'static str {
    if running {
        words::STATE_WALK_RUNNING
    } else {
        words::STATE_CANNOT_BE_SHOWN
    }
}

fn title_of(project: &str, running: bool, old: bool) -> String {
    let template = match (running, old) {
        (true, false) => words::TITLE_PROJECT_WALK_RUNNING,
        (false, false) => words::TITLE_PROJECT_CANNOT_BE_SHOWN,
        (true, true) => words::TITLE_PROJECT_WALK_RUNNING_OLD,
        (false, true) => words::TITLE_PROJECT_CANNOT_BE_SHOWN_OLD,
    };
    words::fill(template, &[(words::PROJECT_NAME, project)])
}

/// The line under the header while the server is lost, with when the screen was last read.
fn lost_line(project: &OpenProject) -> Option<String> {
    let lost_at = project.lost_since.as_ref()?;
    let latest = latest_read(project).unwrap_or(lost_at);
    Some(words::fill(
        words::LOST_LINE,
        &[
            (words::INSTANCE_NAME, &instance_name(&project.instance)),
            (words::TIME_READ, &latest.clock_time),
        ],
    ))
}

/// The latest time any of the three readings was made.
fn latest_read(project: &OpenProject) -> Option<&Moment> {
    [
        project.journey.read_at.as_ref(),
        project.change_step.read_at.as_ref(),
        project.walk_states.read_at.as_ref(),
    ]
    .into_iter()
    .flatten()
    .max_by_key(|moment| moment.since_start)
}

fn waits_part() -> Part {
    Part {
        key: PartKey::Waits,
        heading: words::HEADING_WAITS.into(),
        lines: vec![
            plain("lead", words::WAITS_LEAD),
            plain("stopped", words::WAITS_STOPPED),
            plain("gone", words::WAITS_GONE),
            plain("choices", words::WAITS_CHOICES),
            plain("documents", words::WAITS_DOCUMENTS),
        ],
    }
}

fn next_part() -> Part {
    Part {
        key: PartKey::Next,
        heading: words::HEADING_NEXT.into(),
        lines: vec![plain("unpicked", words::NEXT_CANNOT_BE_SHOWN)],
    }
}

/// *Walked so far*: the station count through the journey reading's status, then the two lines
/// on seeds and changes (CP-111). With it, the lines the journey's answer drew.
fn walked_part(project: &OpenProject, offers: Offers) -> (Part, Option<Answered>) {
    let mut lines = Vec::new();
    let mut answered = None;
    match journey_status(project, offers) {
        Status::Value(journey) => {
            let count = match journey.trail_entries {
                1 => words::WALKED_ONE_STATION.to_string(),
                many => words::fill(
                    words::WALKED_STATIONS,
                    &[(words::TRAIL_COUNT, &many.to_string())],
                ),
            };
            let mut line = plain("count", &count);
            line.old = old_mark(&project.journey);
            lines.push(line);
            answered = Some(answered_group(PartKey::Walked, Source::Journey, &lines));
        }
        Status::CannotBeShown => {
            lines.push(plain(
                "count-unavailable",
                words::WALKED_COUNT_CANNOT_BE_SHOWN,
            ));
        }
        Status::Unread | Status::Unreachable => {}
    }
    lines.extend(changed_line(project, PartKey::Walked));
    lines.push(plain("seeds", words::WALKED_SEEDS_CANNOT_BE_SHOWN));
    lines.push(plain("changes", words::WALKED_CHANGES_CANNOT_BE_SHOWN));
    let part = Part {
        key: PartKey::Walked,
        heading: words::HEADING_WALKED.into(),
        lines,
    };
    (part, answered)
}

#[cfg(test)]
mod tests;
