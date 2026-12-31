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
    /// Whether the word calls some step running.
    running: bool,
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

/// The word after one answer drew `lines`, given the word before it.
///
/// The steps the answer stamped (their stamps are numbered above `issued_before`) make a new word,
/// unless the change's own line was stamped too, which takes the word away: another change in
/// flight, or the same one reworded, is the news and not a step. An answer that stamped none keeps
/// the word, except that a step leaving with no evidence takes away a word that calls a step
/// running, since that step is no longer given.
pub(super) fn after(
    before: Option<StepWord>,
    lines: &[Drawn],
    issued_before: u64,
    left: bool,
    stamper: &mut Stamper<'_>,
) -> Option<StepWord> {
    let change = lines.iter().find(|line| line.key == CHANGE_LINE_KEY)?;
    let stamped = |drawn: &Drawn| {
        drawn
            .standing
            .is_some_and(|standing| standing.stamp.number > issued_before)
    };
    if stamped(change) {
        return None;
    }
    let changed: Vec<(&str, LineStateKind)> = change
        .lines
        .iter()
        .filter(|line| line.key.starts_with(STEP_LINE_KEY_PREFIX) && stamped(line))
        .filter_map(|line| Some((step_name(&line.text)?, line.state?)))
        .collect();
    if let Some(steps) = said(&changed) {
        return Some(StepWord {
            steps: steps.0,
            running: steps.1,
            stamp: stamper.stamp(),
        });
    }
    before.filter(|word| !(left && word.running))
}

/// The step's name, read back out of its line's words.
fn step_name(text: &str) -> Option<&str> {
    let (before, after) = words::STEP.split_once(words::STEP_NAME)?;
    text.strip_prefix(before)?.strip_suffix(after)
}

/// What the changed steps say, in the stones' order, and whether any of them is running. A step
/// is said once however many runs it has, and a step with a running run reads as running.
fn said(changed: &[(&str, LineStateKind)]) -> Option<(String, bool)> {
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
    let running = each.iter().any(|(_, kind)| *kind == LineStateKind::Running);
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
