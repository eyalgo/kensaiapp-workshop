//! The project view's header, title, lost line and five parts, built from the open project's
//! held readings (CP-80 to CP-92). Only what the readings give is drawn, and a part the readings
//! cannot fill says so in words and never shows as empty.

use super::project::{Held, OpenProject};
use super::readings::{Offers, WalkCase};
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
}

/// The project view's contents. `offers` is what the project's core lists now.
pub fn project_screen(project: &OpenProject, _offers: Offers) -> ProjectScreen {
    let running = walk_is_running(project);
    let old = project.walk_states.old;
    ProjectScreen {
        title: title_of(&project.name, running, old),
        state: state_words(running).to_string(),
        old: old.then(|| words::OLD.to_string()),
        lost: lost_line(project),
        reading_again: project
            .is_reading_again()
            .then(|| words::READING_AGAIN.to_string()),
        parts: vec![
            waits_part(),
            running_part(project),
            stands_part(),
            next_part(),
            walked_part(project),
        ],
    }
}

/// A line that says only its words.
pub(super) fn plain(key: &str, text: &str) -> Line {
    Line {
        key: key.into(),
        text: text.into(),
        path: None,
        old: None,
        lines: Vec::new(),
    }
}

/// The mark a line carries while the reading it draws on is old.
pub(super) fn old_mark<T>(held: &Held<T>) -> Option<String> {
    let read_at = held.read_at.as_ref()?;
    held.old.then(|| {
        words::fill(
            words::OLD_READ_AT,
            &[(words::TIME_READ, &read_at.clock_time)],
        )
    })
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
        &[(words::TIME_READ, &latest.clock_time)],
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

fn running_part(project: &OpenProject) -> Part {
    let mut lines = Vec::new();
    if project.change_step.value.is_none() && project.lost_since.is_some() {
        lines.push(plain("change", words::CHANGE_UNREACHABLE));
    }
    if project.walk_states.value.is_none() && project.lost_since.is_some() {
        lines.push(plain("walks", words::WALKS_UNREACHABLE));
    }
    Part {
        key: PartKey::Running,
        heading: words::HEADING_RUNNING.into(),
        lines,
    }
}

fn stands_part() -> Part {
    Part {
        key: PartKey::Stands,
        heading: words::HEADING_STANDS.into(),
        lines: Vec::new(),
    }
}

fn next_part() -> Part {
    Part {
        key: PartKey::Next,
        heading: words::HEADING_NEXT.into(),
        lines: vec![plain("unpicked", words::NEXT_CANNOT_BE_SHOWN)],
    }
}

fn walked_part(project: &OpenProject) -> Part {
    let mut lines = Vec::new();
    if let Some(journey) = &project.journey.value {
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
    }
    lines.push(plain("seeds", words::WALKED_SEEDS_CANNOT_BE_SHOWN));
    lines.push(plain("changes", words::WALKED_CHANGES_CANNOT_BE_SHOWN));
    Part {
        key: PartKey::Walked,
        heading: words::HEADING_WALKED.into(),
        lines,
    }
}

#[cfg(test)]
mod tests;
