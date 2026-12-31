//! Writes the standing marks' words onto the view being drawn.

use std::time::Duration;

use super::snapshot::{Drawn, Kind, Stamp};
use crate::domain::age::age_words;
use crate::domain::view::{Line, Mark, Part, PartKey};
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

/// Puts the line for something no longer given at the end of *Running now*, and in the other
/// parts right after the last line drawn from the journey answer.
pub(super) fn insert_gone(part: &mut Part, journey_keys: &[String], stamp: Stamp, now: Duration) {
    let at = if part.key == PartKey::Running {
        part.lines.len()
    } else {
        part.lines
            .iter()
            .rposition(|line| journey_keys.contains(&line.key))
            .map_or(0, |last| last + 1)
    };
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
