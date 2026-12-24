//! Keeps the marks standing on the project view the owner last looked at (CP-502 to CP-509).
//!
//! The ledger is a value: drawing against it gives the marked view and the ledger as it stands
//! once that view is drawn.

mod compare;
mod header;
mod place;
mod snapshot;

use std::path::{Path, PathBuf};
use std::time::Duration;

pub use header::HeaderWords;
pub use snapshot::{Answered, Source};

use self::snapshot::{Drawn, Stamp, Stamper};
use super::view::{Line, Mark, Part, PartKey};
use super::words;
use crate::ports::Moment;

/// What the project view last drew from each reading's answer, for the project it last showed,
/// with the marks standing on it. Nothing here outlives the launch.
///
/// ```
/// use ka_desk_core::{ChangeMarks, Drawing};
/// let marked = ChangeMarks::default().mark(Drawing {
///     instance: std::path::Path::new("/work/inst"),
///     project: "tracker18",
///     now: None,
///     lost: false,
///     parts: Vec::new(),
///     answered: Vec::new(),
///     state_from_answer: Some("Walk running"),
/// });
/// assert_eq!(marked.state_mark, None);
/// assert_ne!(marked.after, ChangeMarks::default());
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChangeMarks {
    shown: Option<(PathBuf, String)>,
    groups: Vec<Group>,
    gone: Vec<Gone>,
    header: Option<Header>,
    /// How many mark keys were given out. It only grows, so no key is given twice.
    issued: u64,
}

/// The lines one reading's answer last drew in one part.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Group {
    part: PartKey,
    source: Source,
    lines: Vec<Drawn>,
}

/// A part's line saying that something shown there is no longer given.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Gone {
    part: PartKey,
    source: Source,
    stamp: Stamp,
}

/// The header's state words last drawn from an answer, with their mark.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Header {
    words: String,
    mark: Option<Stamp>,
}

/// One project view about to be drawn, still unmarked. `state_from_answer` is the header's state
/// words, given only while they come from an answer.
///
/// ```
/// use ka_desk_core::Drawing;
/// let drawing = Drawing {
///     instance: std::path::Path::new("/work/inst"),
///     project: "tracker18",
///     now: None,
///     lost: true,
///     parts: Vec::new(),
///     answered: Vec::new(),
///     state_from_answer: None,
/// };
/// assert!(drawing.lost);
/// ```
#[derive(Debug)]
pub struct Drawing<'a> {
    pub instance: &'a Path,
    pub project: &'a str,
    pub now: Option<&'a Moment>,
    pub lost: bool,
    pub parts: Vec<Part>,
    pub answered: Vec<Answered>,
    pub state_from_answer: Option<&'a str>,
}

/// A drawn view with its marks, and the ledger as it stands after it.
///
/// ```
/// use ka_desk_core::{ChangeMarks, Marked};
/// let marked = Marked {
///     parts: Vec::new(),
///     state_mark: None,
///     first_given: Vec::new(),
///     after: ChangeMarks::default(),
/// };
/// assert!(marked.parts.is_empty());
/// ```
#[derive(Debug, Clone)]
pub struct Marked {
    pub parts: Vec<Part>,
    pub state_mark: Option<Mark>,
    /// The keys of the marks this drawing gave for the first time. Empty while the server is lost,
    /// on the first drawing for a project and when standing marks are only drawn again.
    pub first_given: Vec<String>,
    pub after: ChangeMarks,
}

/// Two drawings are equal when they drew the same view and leave the same ledger. `first_given`
/// says what one drawing gave, not what it drew, so drawing the same view again equals it.
impl PartialEq for Marked {
    fn eq(&self, other: &Self) -> bool {
        self.parts == other.parts
            && self.state_mark == other.state_mark
            && self.after == other.after
    }
}

impl Eq for Marked {}

impl ChangeMarks {
    /// Marks what differs from the view drawn before. Another project starts with no mark. While
    /// the server is lost nothing is marked and the same project's ledger does not move.
    ///
    /// ```
    /// use ka_desk_core::{Answered, ChangeMarks, Drawing, Line, Part, PartKey, Source};
    /// let count = |ledger: &ChangeMarks, text: &str| {
    ///     let line = Line {
    ///         key: "count".into(),
    ///         text: text.into(),
    ///         path: None,
    ///         old: None,
    ///         lines: Vec::new(),
    ///         marks_change: false,
    ///         mark: None,
    ///     };
    ///     ledger.mark(Drawing {
    ///         instance: std::path::Path::new("/work/inst"),
    ///         project: "tracker18",
    ///         now: None,
    ///         lost: false,
    ///         parts: vec![Part { key: PartKey::Walked, heading: "Walked".into(), lines: vec![line] }],
    ///         answered: vec![Answered {
    ///             part: PartKey::Walked,
    ///             source: Source::Journey,
    ///             keys: vec!["count".into()],
    ///         }],
    ///         state_from_answer: None,
    ///     })
    /// };
    /// let first = count(&ChangeMarks::default(), "79 stations");
    /// let second = count(&first.after, "80 stations");
    /// let mark = second.parts[0].lines[0].mark.as_ref().unwrap();
    /// assert_eq!(mark.text, "Updated · just now");
    /// ```
    pub fn mark(&self, drawing: Drawing<'_>) -> Marked {
        let mut after = self.for_project(drawing.instance, drawing.project);
        let mut parts = drawing.parts;
        if drawing.lost {
            return Marked {
                parts,
                state_mark: None,
                first_given: Vec::new(),
                after,
            };
        }
        let now = drawing.now.map_or(Duration::ZERO, |now| now.since_start);
        let issued_before = after.issued;
        for answered in &drawing.answered {
            after.record(answered, &parts, now);
        }
        for part in &mut parts {
            after.write_onto(part, &drawing.answered, now);
        }
        let state_mark = drawing
            .state_from_answer
            .and_then(|words| after.record_header(words, now))
            .map(|stamp| place::mark(words::STATE_MARK, stamp, now));
        let first_given = (issued_before + 1..=after.issued)
            .map(place::mark_key)
            .collect();
        Marked {
            parts,
            state_mark,
            first_given,
            after,
        }
    }

    /// This ledger while it is about the same project, and otherwise an empty one for the other.
    fn for_project(&self, instance: &Path, project: &str) -> Self {
        let same = self
            .shown
            .as_ref()
            .is_some_and(|(folder, name)| folder == instance && name == project);
        if same {
            return self.clone();
        }
        Self {
            shown: Some((instance.to_path_buf(), project.to_string())),
            issued: self.issued,
            ..Self::default()
        }
    }

    /// Takes one answer's drawn lines into the record. The first drawing of a group marks nothing.
    fn record(&mut self, answered: &Answered, parts: &[Part], now: Duration) {
        let lines = drawn_from(parts, answered);
        let Some(group) = self
            .groups
            .iter_mut()
            .find(|group| group.part == answered.part && group.source == answered.source)
        else {
            self.groups.push(Group {
                part: answered.part,
                source: answered.source,
                lines: lines.into_iter().map(Drawn::unmarked).collect(),
            });
            return;
        };
        let mut stamper = Stamper::new(&mut self.issued, now);
        let compared = compare::compare(&group.lines, &lines, &mut stamper);
        group.lines = compared.lines;
        if compared.left {
            let gone = Gone {
                part: answered.part,
                source: answered.source,
                stamp: stamper.stamp(),
            };
            self.gone.retain(|earlier| earlier.part != gone.part);
            self.gone.push(gone);
        }
    }

    /// Writes the marks of the answers this view draws onto one of its parts.
    fn write_onto(&self, part: &mut Part, answered: &[Answered], now: Duration) {
        let drawn = |source: Source| {
            answered
                .iter()
                .find(|answer| answer.part == part.key && answer.source == source)
        };
        for group in &self.groups {
            if group.part == part.key && drawn(group.source).is_some() {
                place::write_marks(&mut part.lines, &group.lines, now);
            }
        }
        let gone = self
            .gone
            .iter()
            .find(|gone| gone.part == part.key && drawn(gone.source).is_some());
        if let Some(gone) = gone {
            let journey_keys = drawn(Source::Journey).map_or(&[][..], |answer| &answer.keys);
            place::insert_gone(part, journey_keys, gone.stamp, now);
        }
    }

    /// Takes the header's words into the record and gives the mark standing on them.
    fn record_header(&mut self, words: &str, now: Duration) -> Option<Stamp> {
        let mark = match &self.header {
            None => None,
            Some(header) if header.words == words => header.mark,
            Some(_) => Some(Stamper::new(&mut self.issued, now).stamp()),
        };
        self.header = Some(Header {
            words: words.to_string(),
            mark,
        });
        mark
    }
}

/// The top-level lines of its part that an answer drew, in drawn order.
fn drawn_from<'a>(parts: &'a [Part], answered: &Answered) -> Vec<&'a Line> {
    let Some(part) = parts.iter().find(|part| part.key == answered.part) else {
        return Vec::new();
    };
    answered
        .keys
        .iter()
        .filter_map(|key| part.lines.iter().find(|line| &line.key == key))
        .collect()
}

#[cfg(test)]
mod tests;
