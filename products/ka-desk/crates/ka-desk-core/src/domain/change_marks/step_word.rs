//! The word beside the change's name that says which steps the newest changing answer turned
//! running or done: "plan done, build running · just now".

use std::time::Duration;

use super::snapshot::{Drawn, Stamp, Stamper};
use crate::domain::age::age_words;
use crate::domain::view::{CHANGE_LINE_KEY, LineStateKind, STEP_LINE_KEY_PREFIX};
use crate::domain::words;

/// The word standing beside the change's name, with the stamp that gives its mark its key and age.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct StepWord {
    /// The steps and what became of them, as the word says them before its age.
    steps: String,
    /// The steps the word calls running, by name.
    running: Vec<String>,
    pub(super) stamp: Stamp,
}

impl StepWord {
    /// The whole word as it reads `now`. The age is joined on, never filled in, so a step named
    /// like a placeholder reads as typed.
    pub(super) fn text(&self, now: Duration) -> String {
        let age = age_words(now.saturating_sub(self.stamp.first_shown));
        format!("{}{}{age}", self.steps, words::MARK_AGE_JOIN)
    }
}

/// The word after one answer drew `lines` over the `earlier` ones, given the word before it.
///
/// The steps the answer stamped (their stamps are numbered above `issued_before`) and the steps it
/// gave a new run make a new word, unless the change's own line was stamped too, which takes the
/// word away: another change in flight, or the same one reworded, is the news and not a step. An
/// answer that did neither keeps the word while every step it calls running is still given; once
/// one of them is no longer given, the word goes. A step stays given while any of its parallel runs
/// is (CONTENT.md, *A kept step*: "the step stays running").
pub(super) fn after(
    before: Option<StepWord>,
    earlier: &[Drawn],
    lines: &[Drawn],
    issued_before: u64,
    stamper: &mut Stamper<'_>,
) -> Option<StepWord> {
    let change = change_line(lines)?;
    let stamped = |drawn: &Drawn| {
        drawn
            .standing
            .is_some_and(|standing| standing.stamp.number > issued_before)
    };
    if stamped(change) {
        return None;
    }
    let runs_before: Vec<(&str, &str)> = change_line(earlier)
        .into_iter()
        .flat_map(step_lines)
        .flat_map(named_runs)
        .collect();
    let has_new_run = |line: &Drawn| named_runs(line).any(|run| !runs_before.contains(&run));
    let changed: Vec<(&str, LineStateKind)> = step_lines(change)
        .filter(|line| stamped(line) || has_new_run(line))
        .filter_map(|line| Some((step_name(&line.text)?, line.state?)))
        .collect();
    if let Some((steps, running)) = said(&changed) {
        return Some(StepWord {
            steps,
            running,
            stamp: stamper.stamp(),
        });
    }
    let given: Vec<&str> = step_lines(change)
        .filter_map(|line| step_name(&line.text))
        .collect();
    before.filter(|word| {
        word.running
            .iter()
            .all(|name| given.contains(&name.as_str()))
    })
}

fn change_line(lines: &[Drawn]) -> Option<&Drawn> {
    lines.iter().find(|line| line.key == CHANGE_LINE_KEY)
}

/// The step lines under the change's line.
fn step_lines(change: &Drawn) -> impl Iterator<Item = &Drawn> {
    change
        .lines
        .iter()
        .filter(|line| line.key.starts_with(STEP_LINE_KEY_PREFIX))
}

/// The runs a step line names under it, each with the step's name.
fn named_runs(step: &Drawn) -> impl Iterator<Item = (&str, &str)> {
    let name = step_name(&step.text);
    step.lines
        .iter()
        .filter_map(move |line| Some((name?, run_name(&line.text)?)))
}

/// The step's name, read back out of its line's words.
fn step_name(text: &str) -> Option<&str> {
    filled_in(words::STEP, words::STEP_NAME, text)
}

/// The run's name, read back out of its line's words.
fn run_name(text: &str) -> Option<&str> {
    filled_in(words::STEP_RUN, words::RUN_NAME, text)
}

/// What stands in `text` where `template` has `placeholder`.
fn filled_in<'a>(template: &str, placeholder: &str, text: &'a str) -> Option<&'a str> {
    let (before, after) = template.split_once(placeholder)?;
    text.strip_prefix(before)?.strip_suffix(after)
}

/// What the changed steps say, in the stones' order, and the names of those it calls running. A
/// step is said once however many runs it has, and a step with a running run reads as running.
fn said(changed: &[(&str, LineStateKind)]) -> Option<(String, Vec<String>)> {
    let mut each: Vec<(&str, LineStateKind)> = Vec::new();
    for &(name, kind) in changed {
        match each.iter_mut().find(|(said, _)| *said == name) {
            Some(found) if kind == LineStateKind::Running => found.1 = kind,
            Some(_) => {}
            None => each.push((name, kind)),
        }
    }
    if each.is_empty() {
        return None;
    }
    let running = each
        .iter()
        .filter(|(_, kind)| *kind == LineStateKind::Running)
        .map(|(name, _)| (*name).to_string())
        .collect();
    let steps: Vec<String> = each
        .iter()
        .map(|(name, kind)| format!("{name} {}", state_word(*kind)))
        .collect();
    Some((steps.join(", "), running))
}

fn state_word(kind: LineStateKind) -> &'static str {
    match kind {
        LineStateKind::Done => words::STEP_DONE,
        LineStateKind::Running => words::STEP_RUNNING,
    }
}
