//! The shapes the ledger records a drawn view in.

use std::time::Duration;

use crate::domain::view::{Line, LineStateKind, PartKey};

/// Whose answer a group of lines was drawn from. `Running` is the "Nothing is running." line,
/// which draws on both readings of *Running now*.
///
/// ```
/// use ka_desk_core::Source;
/// assert_ne!(Source::ChangeStep, Source::Running);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    ChangeStep,
    WalkStates,
    Running,
    Journey,
}

/// The top-level line keys one source's answer drew in one part, in drawn order. `keys` is empty
/// for an answer drawn with no line. `held_back` lists the keys of lines the answer holds back from
/// this drawing, so the ledger keeps their marks for when they are drawn again; it is empty for
/// every answer but the change step's.
///
/// ```
/// use ka_desk_core::{Answered, PartKey, Source};
/// let count = Answered {
///     part: PartKey::Walked,
///     source: Source::Journey,
///     keys: vec!["count".into()],
///     held_back: Vec::new(),
/// };
/// assert_eq!(count.keys, ["count"]);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answered {
    pub part: PartKey,
    pub source: Source,
    pub keys: Vec<String>,
    pub held_back: Vec<String>,
}

/// The identity of one mark, and when it was first shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Stamp {
    pub(super) number: u64,
    pub(super) first_shown: Duration,
}

/// Gives out the stamps of one drawing.
pub(super) struct Stamper<'a> {
    issued: &'a mut u64,
    now: Duration,
}

impl<'a> Stamper<'a> {
    pub(super) fn new(issued: &'a mut u64, now: Duration) -> Self {
        Self { issued, now }
    }

    pub(super) fn stamp(&mut self) -> Stamp {
        *self.issued += 1;
        Stamp {
            number: *self.issued,
            first_shown: self.now,
        }
    }
}

/// What a line's mark says happened to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    New,
    Changed,
}

/// A mark standing on a line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Standing {
    pub(super) kind: Kind,
    pub(super) stamp: Stamp,
}

/// A line as it was last drawn: what it is matched by, the kind of state word it carried, its
/// mark, and the lines under it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Drawn {
    pub(super) key: String,
    pub(super) text: String,
    pub(super) state: Option<LineStateKind>,
    pub(super) standing: Option<Standing>,
    pub(super) lines: Vec<Drawn>,
}

impl Drawn {
    /// A line, and those under it, with no mark.
    pub(super) fn unmarked(line: &Line) -> Self {
        Self {
            key: line.key.clone(),
            text: line.text.clone(),
            state: state_kind(line),
            standing: None,
            lines: line.lines.iter().map(Self::unmarked).collect(),
        }
    }
}

/// The kind of state word a line carries, none when it carries none.
pub(super) fn state_kind(line: &Line) -> Option<LineStateKind> {
    line.state.as_ref().map(|state| state.kind)
}

/// The records of the lines an answer holds back from a drawing, taken from the group's earlier
/// lines at any depth and from its earlier store, so a line drawn again comes back with the mark it
/// had instead of a mark for coming back.
#[derive(Debug)]
pub(super) struct HeldBack {
    keys: Vec<String>,
    records: Vec<Drawn>,
}

impl HeldBack {
    /// What this drawing can take a line's earlier record from: the earlier lines whose key `keys`
    /// lists, and everything the earlier store holds, since the answer that draws a held line
    /// again does not list it.
    pub(super) fn collect(keys: &[String], earlier: &[Drawn], stored: &[Drawn]) -> Self {
        let mut records = Vec::new();
        for drawn in earlier {
            gather(drawn, keys, &mut records);
        }
        records.extend(stored.iter().cloned());
        Self {
            keys: keys.to_vec(),
            records,
        }
    }

    /// Whether the answer holds the line with this key back.
    pub(super) fn holds(&self, key: &str) -> bool {
        self.keys.iter().any(|held| held == key)
    }

    /// Takes the record `line` is drawn again as: the same key, words and state kind.
    pub(super) fn take(&mut self, line: &Line) -> Option<Drawn> {
        let at = self.records.iter().position(|record| {
            record.key == line.key && record.text == line.text && record.state == state_kind(line)
        })?;
        Some(self.records.remove(at))
    }

    /// The records that stay held once `drawn` is the group's new lines: those this answer still
    /// lists and the new lines do not draw. A record this answer does not list is dropped.
    pub(super) fn into_kept(self, drawn: &[Drawn]) -> Vec<Drawn> {
        let keys = self.keys;
        self.records
            .into_iter()
            .filter(|record| keys.contains(&record.key) && !draws(drawn, &record.key))
            .collect()
    }
}

/// Collects each record in `drawn`, and under it, whose key is listed, without going under one.
fn gather(drawn: &Drawn, keys: &[String], found: &mut Vec<Drawn>) {
    if keys.contains(&drawn.key) {
        found.push(drawn.clone());
    } else {
        for nested in &drawn.lines {
            gather(nested, keys, found);
        }
    }
}

/// Whether a line with this key stands among `lines`, at any depth.
fn draws(lines: &[Drawn], key: &str) -> bool {
    lines
        .iter()
        .any(|drawn| drawn.key == key || draws(&drawn.lines, key))
}
