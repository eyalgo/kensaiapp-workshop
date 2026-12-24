//! Which mark stands beside the header's state words (CP-505, CP-592 to CP-595).

use super::snapshot::{Stamp, Stamper};
use crate::domain::project::{LatestChange, ReadingChange};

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
    ///
    /// A change not taken yet stamps its own mark: a withdrawal at once, a return only on words
    /// drawn from an answer, so until then the withdrawal's mark stands. A drawing with no such
    /// change runs CP-505's comparison on words from an answer. The standing mark is kept through
    /// words that are not from an answer, and an `Updated` mark is drawn only on those that are.
    pub(super) fn mark_for(
        &mut self,
        words: HeaderWords<'_>,
        walks_change: Option<LatestChange>,
        stamper: &mut Stamper<'_>,
    ) -> Option<HeaderMark> {
        let fresh = walks_change.filter(|change| self.taken != Some(*change));
        match (fresh, words) {
            (Some(change), _) if change.change == ReadingChange::Withdrawn => {
                self.take(change, MarkKind::WalksWithdrawn, stamper);
                self.keep_answer_words(words);
            }
            (Some(change), HeaderWords::FromAnswer(_)) => {
                self.take(change, MarkKind::WalksBack, stamper);
                self.keep_answer_words(words);
            }
            (Some(_), _) => {}
            (None, HeaderWords::FromAnswer(answer)) => {
                let before = self
                    .answer_words
                    .as_deref()
                    .or(self.not_given_words.as_deref());
                if before.is_some_and(|before| before != answer) {
                    self.stand(MarkKind::Updated, stamper);
                }
                self.keep_answer_words(words);
            }
            (None, _) => {}
        }
        match words {
            HeaderWords::NotGiven(not_given) => self.not_given_words = Some(not_given.to_string()),
            HeaderWords::FromAnswer(_) => self.not_given_words = None,
            HeaderWords::Unread => {}
        }
        self.standing.filter(|mark| {
            mark.kind != MarkKind::Updated || matches!(words, HeaderWords::FromAnswer(_))
        })
    }

    fn take(&mut self, change: LatestChange, kind: MarkKind, stamper: &mut Stamper<'_>) {
        self.stand(kind, stamper);
        self.taken = Some(change);
    }

    fn stand(&mut self, kind: MarkKind, stamper: &mut Stamper<'_>) {
        self.standing = Some(HeaderMark {
            kind,
            stamp: stamper.stamp(),
        });
    }

    fn keep_answer_words(&mut self, words: HeaderWords<'_>) {
        if let HeaderWords::FromAnswer(answer) = words {
            self.answer_words = Some(answer.to_string());
        }
    }
}

#[cfg(test)]
mod tests;
