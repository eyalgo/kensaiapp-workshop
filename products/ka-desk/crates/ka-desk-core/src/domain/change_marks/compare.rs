//! Matches one group's newly drawn lines against the lines it drew last.

use super::snapshot::{Drawn, HeldBack, Kind, Stamper, Standing, state_kind};
use crate::domain::view::{Line, NOT_GIVEN_LINE_KEY_PREFIX};

/// The new record of a group's lines, and whether an earlier line, at any depth, has left. A line
/// saying what no reading gives yet counts for neither: it takes no mark, and it never left.
pub(super) struct Compared {
    pub(super) lines: Vec<Drawn>,
    pub(super) left: bool,
}

/// Pairs sibling lines by identical words first, so an unchanged line stays unmarked when another
/// is inserted before it and shifts the keys. What remains pairs by key: its words changed. A line
/// the answer holds back does not count as one that left, and a line with no pair that is one of
/// those drawn again takes the record it had.
pub(super) fn compare(
    earlier: &[Drawn],
    lines: &[&Line],
    held: &mut HeldBack,
    stamper: &mut Stamper<'_>,
) -> Compared {
    let mut free = vec![true; earlier.len()];
    let by_words: Vec<Option<usize>> = lines
        .iter()
        .map(|line| {
            claim(earlier, &mut free, |drawn| {
                drawn.text == line.text && drawn.key == line.key
            })
            .or_else(|| claim(earlier, &mut free, |drawn| drawn.text == line.text))
        })
        .collect();
    let pairs: Vec<Option<&Drawn>> = by_words
        .into_iter()
        .zip(lines)
        .map(|(found, line)| {
            found
                .or_else(|| claim(earlier, &mut free, |drawn| drawn.key == line.key))
                .and_then(|at| earlier.get(at))
        })
        .collect();

    let mut left = earlier
        .iter()
        .zip(&free)
        .any(|(drawn, free)| *free && !held.holds(&drawn.key) && is_news(&drawn.key));
    let lines = lines
        .iter()
        .zip(pairs)
        .map(|(line, pair)| {
            let Some(before) = pair else {
                return match held.take(line) {
                    Some(record) => paired(line, &record, held, stamper).0,
                    None => new_line(line, held, stamper),
                };
            };
            let (drawn, nested_left) = paired(line, before, held, stamper);
            left |= nested_left;
            drawn
        })
        .collect();
    Compared { lines, left }
}

/// A line paired with its record: it keeps the record's mark while its words and its state kind are
/// the record's, and is marked updated when either differs. Also whether a line under it left.
fn paired(
    line: &Line,
    before: &Drawn,
    held: &mut HeldBack,
    stamper: &mut Stamper<'_>,
) -> (Drawn, bool) {
    let standing = if before.text == line.text && before.state == state_kind(line) {
        before.standing
    } else {
        newly_standing(line, Kind::Changed, stamper)
    };
    let children: Vec<&Line> = line.lines.iter().collect();
    let nested = compare(&before.lines, &children, held, stamper);
    let drawn = Drawn {
        key: line.key.clone(),
        text: line.text.clone(),
        state: state_kind(line),
        standing,
        lines: nested.lines,
    };
    (drawn, nested.left)
}

/// Whether a line with this key tells of something a reading gives.
fn is_news(key: &str) -> bool {
    !key.starts_with(NOT_GIVEN_LINE_KEY_PREFIX)
}

/// The mark a new or changed line now stands with, none on a line that is no news.
fn newly_standing(line: &Line, kind: Kind, stamper: &mut Stamper<'_>) -> Option<Standing> {
    is_news(&line.key).then(|| Standing {
        kind,
        stamp: stamper.stamp(),
    })
}

/// Takes the first earlier line still free that is `wanted`, so each is paired once.
fn claim(earlier: &[Drawn], free: &mut [bool], wanted: impl Fn(&Drawn) -> bool) -> Option<usize> {
    let at = earlier
        .iter()
        .zip(free.iter())
        .position(|(drawn, free)| *free && wanted(drawn))?;
    free[at] = false;
    Some(at)
}

/// A line new to its siblings is marked, and its mark covers the lines under it, except those
/// that come back as a record the answer held.
fn new_line(line: &Line, held: &mut HeldBack, stamper: &mut Stamper<'_>) -> Drawn {
    Drawn {
        standing: newly_standing(line, Kind::New, stamper),
        lines: under_new(&line.lines, held, stamper),
        ..Drawn::unmarked(line)
    }
}

/// The lines under a newly drawn line: unmarked, or the record they come back as.
fn under_new(lines: &[Line], held: &mut HeldBack, stamper: &mut Stamper<'_>) -> Vec<Drawn> {
    lines
        .iter()
        .map(|line| match held.take(line) {
            Some(record) => paired(line, &record, held, stamper).0,
            None => Drawn {
                lines: under_new(&line.lines, held, stamper),
                ..Drawn::unmarked(line)
            },
        })
        .collect()
}
