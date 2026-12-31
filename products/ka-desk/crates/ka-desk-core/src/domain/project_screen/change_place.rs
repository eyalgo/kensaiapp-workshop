//! The change in flight, from the change-step reading, where *Where the project stands* draws it
//! (CP-82). It draws on that reading alone, and a reading that cannot fill it says why.

use super::changed::reading_change_line;
use crate::domain::change_marks::{Answered, Source};
use crate::domain::project::{Held, KeptSteps, OpenProject, ShownStep};
use crate::domain::reading_view::{
    Status, answered_group, change_status, old_mark, plain, state_file_line,
};
use crate::domain::scene::AUDIT_STEP;
use crate::domain::view::{
    CHANGE_LINE_KEY, Line, LineState, LineStateKind, NOT_GIVEN_LINE_KEY_PREFIX, PartKey,
    STEP_LINE_KEY_PREFIX,
};
use crate::domain::words;
use crate::ports::{ChangeStatus, ChangeStep, Offers, Reading};

/// What the change in flight draws: its lines, and the group the change-step answer drew.
pub(super) struct ChangePlace {
    pub lines: Vec<Line>,
    pub answered: Option<Answered>,
}

/// The change's lines, with the reading's own change line after them while it has one. A reading
/// that has answered has its group even when it drew no line.
pub(super) fn change_place(project: &OpenProject, offers: Offers) -> ChangePlace {
    let status = change_status(project, offers);
    let mut answered = None;
    let mut lines = match &status {
        Status::Value(change) => {
            let drawn = change_lines(change, &project.change_step, &project.kept_steps);
            let mut group = answered_group(PartKey::Stands, Source::ChangeStep, &drawn);
            group.held_back = held_back_keys(change, &project.kept_steps);
            answered = Some(group);
            drawn
        }
        Status::CannotBeShown => vec![plain(CHANGE_LINE_KEY, words::CHANGE_CANNOT_BE_SHOWN)],
        Status::Unreachable => vec![plain(CHANGE_LINE_KEY, words::CHANGE_UNREACHABLE)],
        Status::Unread => vec![plain("reading", words::READING_JOURNEY)],
    };
    lines.extend(reading_change_line(project, Reading::ChangeStep));
    ChangePlace { lines, answered }
}

/// The keys of the done step lines the change-step answer holds back from this drawing (CP-685).
fn held_back_keys(change: &ChangeStep, kept: &KeptSteps) -> Vec<String> {
    kept.held_back(change)
        .into_iter()
        .map(|suffix| format!("{STEP_LINE_KEY_PREFIX}{suffix}"))
        .collect()
}

fn change_lines(change: &ChangeStep, held: &Held<ChangeStep>, kept: &KeptSteps) -> Vec<Line> {
    match change.status {
        ChangeStatus::Running => vec![in_flight(change, held, kept)],
        ChangeStatus::NothingPending => vec![nothing_pending(change, held)],
        ChangeStatus::Ended | ChangeStatus::NoStateFile => {
            let mut line = plain(CHANGE_LINE_KEY, words::NO_CHANGE);
            line.old = old_mark(held);
            vec![line]
        }
        ChangeStatus::Unreadable | ChangeStatus::NotAChangeWalk => vec![state_file_line(
            "change-state",
            words::CHANGE_STATE_FILE,
            &change.state_file,
            old_mark(held),
        )],
    }
}

fn named(change: &ChangeStep, key: &str, held: &Held<ChangeStep>) -> Line {
    let mut line = match &change.change {
        Some(name) => plain(
            key,
            &words::fill(words::CHANGE_IN_FLIGHT, &[(words::CHANGE_KEY, name)]),
        ),
        None => plain(key, words::CHANGE_IN_FLIGHT_NO_KEY),
    };
    line.old = old_mark(held);
    line
}

/// A change in flight, its steps under way: the three lines that cannot be shown yet, then the
/// lines only a screen reader is given for each step.
fn in_flight(change: &ChangeStep, held: &Held<ChangeStep>, kept: &KeptSteps) -> Line {
    let mut line = named(change, CHANGE_LINE_KEY, held);
    let shown = kept.shown(change);
    let under_way = shown.iter().any(|step| !step.done);
    line.lines = cannot_be_shown_lines(under_way);
    line.lines.extend(step_lines(&shown));
    line
}

/// The reading names a change and no step is under way, or names no change at all.
fn nothing_pending(change: &ChangeStep, held: &Held<ChangeStep>) -> Line {
    if change.change.is_none() {
        let mut line = plain(CHANGE_LINE_KEY, words::NO_CHANGE);
        line.old = old_mark(held);
        line.lines = vec![not_given("run-time", words::RUN_TIME_CANNOT_BE_SHOWN)];
        return line;
    }
    let mut line = named(change, CHANGE_LINE_KEY, held);
    line.lines = vec![plain("no-step", words::NO_STEP)];
    line.lines.extend(cannot_be_shown_lines(false));
    line
}

/// The change request's path, the running step's role with how long the run has gone, and the
/// rest of the chain: what the server gives no reading of yet. With no step under way there is no
/// role to ask for.
fn cannot_be_shown_lines(step_under_way: bool) -> Vec<Line> {
    let run_time = if step_under_way {
        format!(
            "{} {}",
            words::ROLE_CANNOT_BE_SHOWN,
            words::RUN_TIME_CANNOT_BE_SHOWN
        )
    } else {
        words::RUN_TIME_CANNOT_BE_SHOWN.to_string()
    };
    vec![
        not_given("request-path", words::REQUEST_PATH_CANNOT_BE_SHOWN),
        not_given("run-time", &run_time),
        not_given("chain", words::CHAIN_CANNOT_BE_SHOWN),
    ]
}

/// A line that says what no reading gives yet.
fn not_given(name: &str, text: &str) -> Line {
    plain(&format!("{NOT_GIVEN_LINE_KEY_PREFIX}{name}"), text)
}

/// Each step the kept-step list gives a screen reader, one line per entry, in the stones' order. A
/// running step has its run named where it has more than one entry, or where it is the audit and
/// the server gave its run, since the audit's stone names the audit its run names (CP-711); a run
/// given empty names none. A done step says so in its state and names no run (CP-684).
fn step_lines(shown: &[ShownStep<'_>]) -> Vec<Line> {
    let mut lines = Vec::new();
    for step in shown {
        let several = step.entries.len() > 1;
        let is_audit = step.name == AUDIT_STEP;
        let names_its_run = |run: &str| several || (is_audit && !run.is_empty());
        for entry in &step.entries {
            let mut line = plain(
                &format!("{STEP_LINE_KEY_PREFIX}{}", entry.suffix),
                &words::fill(words::STEP, &[(words::STEP_NAME, step.name)]),
            );
            line.unseen = true;
            line.state = Some(if step.done {
                LineState {
                    kind: LineStateKind::Done,
                    text: words::STEP_DONE.into(),
                }
            } else {
                LineState {
                    kind: LineStateKind::Running,
                    text: words::STEP_RUNNING.into(),
                }
            });
            if let Some(run) = entry.run.filter(|run| !step.done && names_its_run(run)) {
                let text = words::fill(words::STEP_RUN, &[(words::RUN_NAME, run)]);
                let mut run_line = plain("run", &text);
                run_line.unseen = true;
                line.lines.push(run_line);
            }
            lines.push(line);
        }
    }
    lines
}
