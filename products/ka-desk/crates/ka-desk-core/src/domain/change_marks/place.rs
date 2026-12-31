//! Writes the standing marks' words onto the view being drawn.

use std::time::Duration;

use super::snapshot::{Drawn, Kind, Stamp};
use super::step_word::StepWord;
use crate::domain::age::age_words;
use crate::domain::view::{CHANGE_LINE_KEY, Line, Mark, Part};
use crate::domain::words;

/// The key of the mark numbered `number`. The one place the key's form is written.
pub(super) fn mark_key(number: u64) -> String {
    format!("mark-{number}")
}

/// The mark of `template` as it reads `now`.
pub(super) fn mark(template: &str, stamp: Stamp, now: Duration) -> Mark {
    Mark {
        key: mark_key(stamp.number),
        text: aged(template, stamp, now),
    }
}

/// Writes each recorded line's mark onto the drawn line with its key, and onto those under it.
/// The record was just built from these lines, so nested lines correspond in order.
pub(super) fn write_marks(lines: &mut [Line], record: &[Drawn], now: Duration) {
    for drawn in record {
        if let Some(line) = lines.iter_mut().find(|line| line.key == drawn.key) {
            write_mark(line, drawn, now);
        }
    }
}

fn write_mark(line: &mut Line, drawn: &Drawn, now: Duration) {
    line.mark = drawn.standing.map(|standing| {
        let template = match standing.kind {
            Kind::New => words::MARK_NEW,
            Kind::Changed => words::MARK_CHANGED,
        };
        mark(template, standing.stamp, now)
    });
    for (nested, drawn) in line.lines.iter_mut().zip(&drawn.lines) {
        write_mark(nested, drawn, now);
    }
}

/// Puts the mark of the word beside the change's name on its line, in place of the mark the line
/// stands with.
pub(super) fn write_step_word(lines: &mut [Line], word: &StepWord, now: Duration) {
    if let Some(change) = lines.iter_mut().find(|line| line.key == CHANGE_LINE_KEY) {
        change.mark = Some(Mark {
            key: mark_key(word.stamp.number),
            text: word.text(now),
        });
    }
}

/// Puts the line for something no longer given right after the last line its own reading's answer
/// drew in the part.
pub(super) fn insert_gone(part: &mut Part, own_keys: &[String], stamp: Stamp, now: Duration) {
    let at = part
        .lines
        .iter()
        .rposition(|line| own_keys.contains(&line.key))
        .map_or(0, |last| last + 1);
    part.lines.insert(
        at,
        Line {
            key: format!("changed-gone-{}", stamp.number),
            text: aged(words::PART_GONE, stamp, now),
            path: None,
            old: None,
            state: None,
            lines: Vec::new(),
            marks_change: true,
            unseen: false,
            mark: None,
        },
    );
}

fn aged(template: &str, stamp: Stamp, now: Duration) -> String {
    let age = age_words(now.saturating_sub(stamp.first_shown));
    words::fill(template, &[(words::AGE, &age)])
}
