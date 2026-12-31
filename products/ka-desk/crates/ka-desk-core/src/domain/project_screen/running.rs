//! *Running now*, from the change-step and walk-states readings (CP-82). Each reading draws its own
//! lines, and neither waits for the other. A reading that cannot fill its lines says why, and
//! "Nothing is running" shows only when both readings answered and nothing else applies.

use super::changed::reading_change_line;
use crate::domain::change_marks::{Answered, Source};
use crate::domain::project::{Held, KeptSteps, OpenProject, ShownStep};
use crate::domain::reading_view::{
    Status, answered_group, change_status, old_mark, old_since, plain, read_at_mark, status,
};
use crate::domain::scene::AUDIT_STEP;
use crate::domain::view::{Line, LineState, LineStateKind, Part, PartKey};
use crate::domain::words;
use crate::ports::{
    ChangeStatus, ChangeStep, Offers, Reading, Walk, WalkCase, WalkKind, WalkStates, WalkStep,
};

/// The part, with the lines each of its readings' answers drew. A reading that answered has its
/// group even when it drew no line.
pub(super) fn running_part(project: &OpenProject, offers: Offers) -> (Part, Vec<Answered>) {
    let lost = project.lost_since.is_some();
    let change = change_status(project, offers);
    let walks = status(&project.walk_states, offers.walk_states, lost);
    let unread = matches!(change, Status::Unread) || matches!(walks, Status::Unread);
    let change_read = matches!(change, Status::Value(_));
    let walks_read = matches!(walks, Status::Value(_));
    let both_read = change_read && walks_read;

    let mut lines = Vec::new();
    if unread {
        lines.push(plain("reading", words::READING_JOURNEY));
    }
    let held_back = held_back_keys(&change, &project.kept_steps);
    let change_lines = change_lines(change, &project.change_step, &project.kept_steps);
    let walk_lines = walk_lines(walks, &project.walk_states);
    let nothing =
        (both_read && change_lines.is_empty() && walk_lines.is_empty() && lines.is_empty())
            .then(|| nothing_line(project));

    let answered = [
        (change_read, Source::ChangeStep, change_lines.as_slice()),
        (walks_read, Source::WalkStates, walk_lines.as_slice()),
        (both_read, Source::Running, nothing.as_slice()),
    ]
    .into_iter()
    .filter(|(read, ..)| *read)
    .map(|(_, source, drawn)| {
        let mut group = answered_group(PartKey::Running, source, drawn);
        if source == Source::ChangeStep {
            group.held_back.clone_from(&held_back);
        }
        group
    })
    .collect();

    lines.extend(change_lines);
    lines.extend(reading_change_line(project, Reading::ChangeStep));
    lines.extend(walk_lines);
    lines.extend(reading_change_line(project, Reading::WalkStates));
    lines.extend(nothing);
    let part = Part {
        key: PartKey::Running,
        heading: words::HEADING_RUNNING.into(),
        lines,
    };
    (part, answered)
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

/// The keys of the done step lines the change-step answer holds back from this drawing (CP-685).
fn held_back_keys(status: &Status<'_, ChangeStep>, kept: &KeptSteps) -> Vec<String> {
    match status {
        Status::Value(change) => kept
            .held_back(change)
            .into_iter()
            .map(|suffix| format!("step-{suffix}"))
            .collect(),
        _ => Vec::new(),
    }
}

fn change_lines(
    status: Status<'_, ChangeStep>,
    held: &Held<ChangeStep>,
    kept: &KeptSteps,
) -> Vec<Line> {
    match status {
        Status::Value(change) => from_change(change, held, kept),
        Status::CannotBeShown => vec![plain("change", words::CHANGE_CANNOT_BE_SHOWN)],
        Status::Unreachable => vec![plain("change", words::CHANGE_UNREACHABLE)],
        Status::Unread => Vec::new(),
    }
}

fn from_change(change: &ChangeStep, held: &Held<ChangeStep>, kept: &KeptSteps) -> Vec<Line> {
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
            line.lines = step_lines(&kept.shown(change));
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

/// Each step the kept-step list draws, one line per entry. A running step has its run named where
/// it has more than one entry, or where it is the audit and the server gave its run, since the
/// audit's stone names the audit its run names (CP-711); a run given empty names none. A done step
/// says so in its state and names no run (CP-684).
fn step_lines(shown: &[ShownStep<'_>]) -> Vec<Line> {
    let mut lines = Vec::new();
    for step in shown {
        let several = step.entries.len() > 1;
        let is_audit = step.name == AUDIT_STEP;
        let names_its_run = |run: &str| several || (is_audit && !run.is_empty());
        for entry in &step.entries {
            let mut line = plain(
                &format!("step-{}", entry.suffix),
                &words::fill(words::STEP, &[(words::STEP_NAME, step.name)]),
            );
            if step.done {
                line.state = Some(LineState {
                    kind: LineStateKind::Done,
                    text: words::STEP_DONE.into(),
                });
            } else if let Some(run) = entry.run.filter(|run| names_its_run(run)) {
                let text = words::fill(words::STEP_RUN, &[(words::RUN_NAME, run)]);
                line.lines.push(plain("run", &text));
            }
            line.lines.push(plain("place", words::STEP_PLACE));
            lines.push(line);
        }
    }
    lines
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
