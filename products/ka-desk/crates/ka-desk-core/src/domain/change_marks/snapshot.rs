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
/// for an answer drawn with no line.
///
/// ```
/// use ka_desk_core::{Answered, PartKey, Source};
/// let count = Answered {
///     part: PartKey::Walked,
///     source: Source::Journey,
///     keys: vec!["count".into()],
/// };
/// assert_eq!(count.keys, ["count"]);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answered {
    pub part: PartKey,
    pub source: Source,
    pub keys: Vec<String>,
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
