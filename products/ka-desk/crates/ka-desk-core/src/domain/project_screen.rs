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
use super::project::OpenProject;
use super::reading_view::{Status, answered_group, journey_status, old_mark, plain, status};
use super::setting::instance_name;
use super::view::{Part, PartKey, StateKind};
use super::words;
use crate::ports::{Moment, Offers, WalkCase, WalkStates};

/// What the project view draws, apart from its instance and the project list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectScreen {
    pub title: String,
    pub state: String,
    /// The kind of the state words, chosen with them.
    pub state_kind: StateKind,
    pub old: Option<String>,
    pub lost: Option<String>,
    pub reading_again: Option<String>,
    pub parts: Vec<Part>,
    /// The lines each reading's answer drew, part by part, for the change marks.
    pub answered: Vec<Answered>,
    /// Whether the state words come from a walk-states answer.
    pub state_from_answer: bool,
    /// Whether the walk-states reading is offered and has not answered yet.
    pub state_unread: bool,
}

/// The project view's contents. `offers` is what the project's core lists now. While the server
/// is lost every held reading stays, marked old (CP-91), and the header's words and the title are
/// marked old whether or not a walk-states answer is held, because a project opens only on a
/// journey answer and so always has an old reading on screen (FDR R-102; CP-595). While it is
/// connected, a reading it no longer offers shows nothing it held (CP-73).
///
/// The header's words and the title read one walk-states listing, which is not the parts': while
/// lost it is the listing the loss began with, and `offers` is ignored for it, so the words never
/// move during a loss (CP-612, CP-614); while connected it is `offers`. Every part reads `offers`.
pub fn project_screen(project: &OpenProject, offers: Offers) -> ProjectScreen {
    let lost = project.lost_since.is_some();
    let walks = header_walks(project, offers);
    let running = matches!(walks, Status::Value(states) if any_walk_running(states));
    let old = lost || (offers.walk_states && project.walk_states.old);
    let (running_now, mut answered) = running_part(project, offers);
    let (stands, stands_answered) = stands_part(project, offers);
    let (walked, walked_answered) = walked_part(project, offers);
    answered.extend(stands_answered);
    answered.extend(walked_answered);
    ProjectScreen {
        title: title_of(&project.name, running, old),
        state: state_words(running).to_string(),
        state_kind: state_kind(running),
        old: old.then(|| words::OLD.to_string()),
        lost: lost_line(project),
        reading_again: project
            .is_reading_again()
            .then(|| words::with_instance(words::READING_AGAIN, &instance_name(&project.instance))),
        parts: vec![waits_part(), running_now, stands, next_part(), walked],
        answered,
        state_from_answer: matches!(walks, Status::Value(_)),
        state_unread: matches!(walks, Status::Unread),
    }
}

/// Where the walk-states reading stands for the header. A reading not listed, when the loss began
/// or now, says "cannot be shown" and never draws what was held before it was withdrawn.
fn header_walks(project: &OpenProject, offers: Offers) -> Status<'_, WalkStates> {
    let lost = project.lost_since.is_some();
    let listed = if lost {
        project.walks_listed_at_loss
    } else {
        offers.walk_states
    };
    if listed {
        status(&project.walk_states, true, lost)
    } else {
        Status::CannotBeShown
    }
}

fn any_walk_running(states: &WalkStates) -> bool {
    states
        .walks
        .iter()
        .any(|walk| walk.case == WalkCase::Running)
}

fn state_words(running: bool) -> &'static str {
    if running {
        words::STATE_WALK_RUNNING
    } else {
        words::STATE_CANNOT_BE_SHOWN
    }
}

fn state_kind(running: bool) -> StateKind {
    if running {
        StateKind::WalkRunning
    } else {
        StateKind::Other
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
