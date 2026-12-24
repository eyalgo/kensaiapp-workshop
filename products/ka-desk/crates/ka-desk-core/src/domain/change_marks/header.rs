//! Which mark stands beside the header's state words (CP-505, CP-592 to CP-595).

use super::snapshot::{Stamp, Stamper};
use crate::domain::project::LatestChange;

/// The header's state words, and where they come from.
///
/// ```
/// use ka_desk_core::HeaderWords;
/// assert_ne!(HeaderWords::Unread, HeaderWords::NotGiven("State cannot be shown yet"));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeaderWords<'a> {
    /// The walk-states reading is offered and has not answered yet.
    Unread,
    /// The words are drawn while the reading is not given.
    NotGiven(&'a str),
    /// The words are drawn from the reading's answer.
    FromAnswer(&'a str),
}

/// Which of the three header marks stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum MarkKind {
    Updated,
    WalksWithdrawn,
    WalksBack,
}

/// The mark standing beside the header's words: its kind and its stamp.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct HeaderMark {
    pub(super) kind: MarkKind,
    pub(super) stamp: Stamp,
}

/// What the header remembers between drawings.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct HeaderRecord {
    answer_words: Option<String>,
    not_given_words: Option<String>,
    taken: Option<LatestChange>,
    standing: Option<HeaderMark>,
}

impl HeaderRecord {
    /// Takes one drawing's header words and the walks change it sees, and gives the mark to draw.
    pub(super) fn mark_for(
        &mut self,
        _words: HeaderWords<'_>,
        _walks_change: Option<LatestChange>,
        _stamper: &mut Stamper<'_>,
    ) -> Option<HeaderMark> {
        None
    }
}

#[cfg(test)]
mod tests;
