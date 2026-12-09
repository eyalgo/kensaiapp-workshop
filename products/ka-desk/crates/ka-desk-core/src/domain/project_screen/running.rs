//! *Running now*, from the change-step and walk-states readings (CP-82). Each reading draws its own
//! lines, and neither waits for the other. A reading that cannot fill its lines says why, and
//! "Nothing is running" shows only when both readings answered and nothing else applies.

use super::{old_mark, old_since, plain, read_at_mark};
use crate::domain::project::{Held, OpenProject};
use crate::domain::readings::{
    ChangeStatus, ChangeStep, Offers, Walk, WalkCase, WalkKind, WalkStates, WalkStep,
};
use crate::domain::view::{Line, Part, PartKey};
use crate::domain::words;

/// Where one reading stands.
enum Status<'a, T> {
    Value(&'a T),
    /// Offered, and no answer yet.
    Unread,
    /// Not offered, or its answer could not be used and nothing was held before it.
    CannotBeShown,
    Unreachable,
}

/// While the server is lost a held value stays (CP-91). While it is connected, a reading it does
/// not offer shows nothing it held (CP-73).
fn status<T>(held: &Held<T>, offered: bool, lost: bool) -> Status<'_, T> {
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

pub(super) fn running_part(project: &OpenProject, offers: Offers) -> Part {
    let lost = project.lost_since.is_some();
    let change = status(&project.change_step, offers.change_step, lost);
    let walks = status(&project.walk_states, offers.walk_states, lost);
    let unread = matches!(change, Status::Unread) || matches!(walks, Status::Unread);
    let both_read = matches!((&change, &walks), (Status::Value(_), Status::Value(_)));

    let mut lines = Vec::new();
    if unread {
        lines.push(plain("reading", words::READING_JOURNEY));
    }
    lines.extend(change_lines(change, &project.change_step));
    lines.extend(walk_lines(walks, &project.walk_states));
    if both_read && lines.is_empty() {
        lines.push(nothing_line(project));
    }
    Part {
        key: PartKey::Running,
        heading: words::HEADING_RUNNING.into(),
        lines,
    }
}

/// "Nothing is running", marked old with the older read time while either reading it draws on is
/// old (CP-91).
fn nothing_line(project: &OpenProject) -> Line {
    let mut line = plain("nothing", words::NOTHING_RUNNING);
    line.old = [
        old_since(&project.change_step),
        old_since(&project.walk_states),
    ]
    .into_iter()
    .flatten()
    .min_by_key(|read_at| read_at.since_start)
    .map(read_at_mark);
    line
}

fn change_lines(status: Status<'_, ChangeStep>, held: &Held<ChangeStep>) -> Vec<Line> {
    match status {
        Status::Value(change) => from_change(change, held),
        Status::CannotBeShown => vec![plain("change", words::CHANGE_CANNOT_BE_SHOWN)],
        Status::Unreachable => vec![plain("change", words::CHANGE_UNREACHABLE)],
        Status::Unread => Vec::new(),
    }
}

fn from_change(change: &ChangeStep, held: &Held<ChangeStep>) -> Vec<Line> {
    match change.status {
        ChangeStatus::Running => {
            let mut line = match &change.change {
                Some(key) => plain(
                    "change",
                    &words::fill(words::CHANGE_IN_FLIGHT, &[(words::CHANGE_KEY, key)]),
                ),
                None => plain("change", words::CHANGE_IN_FLIGHT_NO_KEY),
            };
            line.old = old_mark(held);
            line.lines = step_lines(change);
            vec![line]
        }
        ChangeStatus::Unreadable | ChangeStatus::NotAChangeWalk => vec![state_file_line(
            "change-state",
            words::CHANGE_STATE_FILE,
            &change.state_file,
            old_mark(held),
        )],
        ChangeStatus::NoStateFile | ChangeStatus::Ended | ChangeStatus::NothingPending => {
            Vec::new()
        }
    }
}

/// Each step the change waits on, with its run where another step has the same name.
fn step_lines(change: &ChangeStep) -> Vec<Line> {
    change
        .steps
        .iter()
        .enumerate()
        .map(|(index, run)| {
            let shared = change.steps.iter().filter(|s| s.step == run.step).count() > 1;
            let mut line = plain(
                &format!("step-{index}"),
                &words::fill(words::STEP, &[(words::STEP_NAME, &run.step)]),
            );
            if shared {
                let text = words::fill(words::STEP_RUN, &[(words::RUN_NAME, &run.run)]);
                line.lines.push(plain("run", &text));
            }
            line.lines.push(plain("place", words::STEP_PLACE));
            line
        })
        .collect()
}

fn walk_lines(status: Status<'_, WalkStates>, held: &Held<WalkStates>) -> Vec<Line> {
    match status {
        Status::Value(states) => states
            .walks
            .iter()
            .enumerate()
            .flat_map(|(index, walk)| from_walk(index, walk, held))
            .collect(),
        Status::CannotBeShown => vec![plain("walks", words::WALKS_CANNOT_BE_SHOWN)],
        Status::Unreachable => vec![plain("walks", words::WALKS_UNREACHABLE)],
        Status::Unread => Vec::new(),
    }
}

fn from_walk(index: usize, walk: &Walk, held: &Held<WalkStates>) -> Option<Line> {
    let key = format!("walk-{index}");
    match walk.case {
        WalkCase::Running => {
            let mut line = plain(&key, running_words(walk.kind));
            line.old = old_mark(held);
            line.lines = walk_step_lines(walk.kind, &walk.steps);
            Some(line)
        }
        WalkCase::Unreadable | WalkCase::NotAWalkOfItsKind => Some(state_file_line(
            &key,
            state_file_words(walk.kind),
            &walk.state_file,
            old_mark(held),
        )),
        WalkCase::NoStateFile | WalkCase::Ended => None,
    }
}

fn running_words(kind: WalkKind) -> &'static str {
    match kind {
        WalkKind::Walk => words::WALK_RUNNING,
        WalkKind::Change => words::CHANGE_WALK_RUNNING,
        WalkKind::BuildIdea => words::OWED_RUNNING,
        WalkKind::ProductDocs => words::DOCUMENTS_RUNNING,
    }
}

fn state_file_words(kind: WalkKind) -> &'static str {
    match kind {
        WalkKind::Walk => words::WALK_STATE_FILE,
        WalkKind::Change => words::CHANGE_STATE_FILE,
        WalkKind::BuildIdea => words::OWED_STATE_FILE,
        WalkKind::ProductDocs => words::DOCUMENTS_STATE_FILE,
    }
}

/// A line that says a state can't be shown, with the state file's path to copy.
fn state_file_line(key: &str, text: &str, path: &str, old: Option<String>) -> Line {
    let mut line = plain(key, text);
    line.path = Some(path.into());
    line.old = old;
    line
}

fn walk_step_lines(kind: WalkKind, steps: &[WalkStep]) -> Vec<Line> {
    if steps.is_empty() {
        return vec![plain("none", words::NO_STEP)];
    }
    steps
        .iter()
        .enumerate()
        .filter_map(|(index, step)| {
            let text = step_words(kind, step)?;
            Some(plain(&format!("step-{index}"), &text))
        })
        .collect()
}

/// What a walk's step says: an owed move's row and move, a document, or a step's name.
fn step_words(kind: WalkKind, step: &WalkStep) -> Option<String> {
    match kind {
        WalkKind::BuildIdea => {
            let row = step.row.as_deref()?;
            Some(match step.move_name.as_deref() {
                Some(name) => words::fill(
                    words::OWED_MOVE,
                    &[(words::ROW_NUMBER, row), (words::MOVE, name)],
                ),
                None => words::fill(words::OWED_MOVE_NO_MOVE, &[(words::ROW_NUMBER, row)]),
            })
        }
        WalkKind::ProductDocs => {
            let document = step.document.as_deref()?;
            Some(words::fill(
                words::DOCUMENT_LINE,
                &[(words::DOCUMENT, document)],
            ))
        }
        WalkKind::Walk | WalkKind::Change => {
            let name = step.step.as_deref()?;
            Some(words::fill(words::STEP, &[(words::STEP_NAME, name)]))
        }
    }
}
