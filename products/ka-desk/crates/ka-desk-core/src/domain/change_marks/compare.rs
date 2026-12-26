//! Matches one group's newly drawn lines against the lines it drew last.

use super::snapshot::{Drawn, Kind, Stamper, Standing, state_kind};
use crate::domain::view::Line;

/// The new record of a group's lines, and whether an earlier line, at any depth, has left.
pub(super) struct Compared {
    pub(super) lines: Vec<Drawn>,
    pub(super) left: bool,
}

/// Pairs sibling lines by identical words first, so an unchanged line stays unmarked when another
/// is inserted before it and shifts the keys. What remains pairs by key: its words changed.
pub(super) fn compare(earlier: &[Drawn], lines: &[&Line], stamper: &mut Stamper<'_>) -> Compared {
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

    let mut left = free.contains(&true);
    let lines = lines
        .iter()
        .zip(pairs)
        .map(|(line, pair)| {
            let Some(before) = pair else {
                return new_line(line, stamper);
            };
            let standing = if before.text == line.text && before.state == state_kind(line) {
                before.standing
            } else {
                Some(Standing {
                    kind: Kind::Changed,
                    stamp: stamper.stamp(),
                })
            };
            let children: Vec<&Line> = line.lines.iter().collect();
            let nested = compare(&before.lines, &children, stamper);
            left |= nested.left;
            Drawn {
                key: line.key.clone(),
                text: line.text.clone(),
                state: state_kind(line),
                standing,
                lines: nested.lines,
            }
        })
        .collect();
    Compared { lines, left }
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

/// A line new to its siblings is marked, and its mark covers the lines under it.
fn new_line(line: &Line, stamper: &mut Stamper<'_>) -> Drawn {
    Drawn {
        standing: Some(Standing {
            kind: Kind::New,
            stamp: stamper.stamp(),
        }),
        ..Drawn::unmarked(line)
    }
}
