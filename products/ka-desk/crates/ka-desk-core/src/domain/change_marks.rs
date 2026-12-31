//! Keeps the marks standing on the project view the owner last looked at (CP-502 to CP-509).
//!
//! The ledger is a value: drawing against it gives the marked view and the ledger as it stands
//! once that view is drawn.

mod compare;
mod header;
mod place;
mod snapshot;
mod step_word;

use std::path::{Path, PathBuf};
use std::time::Duration;

pub use header::HeaderWords;
pub use snapshot::{Answered, Source};

use self::header::{HeaderRecord, MarkKind};
use self::snapshot::{Drawn, HeldBack, Stamp, Stamper};
use self::step_word::StepWord;
use super::project::LatestChange;
use super::view::{CHANGE_STEP_CHANGED_KEY_PREFIX, Line, Mark, Part, PartKey};
use super::words;
use crate::ports::Moment;

/// What the project view last drew from each reading's answer, for the project it last showed,
/// with the marks standing on it. Nothing here outlives the launch.
///
/// ```
/// use ka_desk_core::{ChangeMarks, Drawing, HeaderWords};
/// let marked = ChangeMarks::default().mark(Drawing {
///     instance: std::path::Path::new("/work/inst"),
///     project: "tracker18",
///     now: None,
///     lost: false,
///     parts: Vec::new(),
///     answered: Vec::new(),
///     state: HeaderWords::FromAnswer("Walk running"),
///     walks_change: None,
/// });
/// assert_eq!(marked.state_mark, None);
/// assert_ne!(marked.after, ChangeMarks::default());
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChangeMarks {
    shown: Option<(PathBuf, String)>,
    groups: Vec<Group>,
    gone: Vec<Gone>,
    header: HeaderRecord,
    /// How many mark keys were given out. It only grows, so no key is given twice.
    issued: u64,
}

/// The lines one reading's answer last drew in one part.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Group {
    part: PartKey,
    source: Source,
    lines: Vec<Drawn>,
    /// The records of the lines the last answer held back from its drawing, kept as they stood.
    held: Vec<Drawn>,
    /// The word beside the change's name, on the change-step answer's group alone.
    step_word: Option<StepWord>,
}

/// A part's line saying that something shown there is no longer given.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Gone {
    part: PartKey,
    source: Source,
    stamp: Stamp,
}

/// One project view about to be drawn, still unmarked. `state` is the header's state words and
/// where they come from, and `walks_change` is the walks reading's latest withdrawal or return,
/// when it has had one.
///
/// ```
/// use ka_desk_core::{Drawing, HeaderWords};
/// let drawing = Drawing {
///     instance: std::path::Path::new("/work/inst"),
///     project: "tracker18",
///     now: None,
///     lost: true,
///     parts: Vec::new(),
///     answered: Vec::new(),
///     state: HeaderWords::Unread,
///     walks_change: None,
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
    pub state: HeaderWords<'a>,
    pub walks_change: Option<LatestChange>,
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
    /// use ka_desk_core::{Answered, ChangeMarks, Drawing, HeaderWords, Line, Part, PartKey, Source};
    /// let count = |ledger: &ChangeMarks, text: &str| {
    ///     let line = Line {
    ///         key: "count".into(),
    ///         text: text.into(),
    ///         path: None,
    ///         old: None,
    ///         state: None,
    ///         lines: Vec::new(),
    ///         marks_change: false,
    ///         unseen: false,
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
    ///             held_back: Vec::new(),
    ///         }],
    ///         state: HeaderWords::Unread,
    ///         walks_change: None,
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
        let state_mark = after
            .header
            .mark_for(
                drawing.state,
                drawing.walks_change,
                &mut Stamper::new(&mut after.issued, now),
            )
            .map(|mark| place::mark(template_of(mark.kind), mark.stamp, now));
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
                held: Vec::new(),
                step_word: None,
            });
            return;
        };
        let issued_before = self.issued;
        let mut stamper = Stamper::new(&mut self.issued, now);
        let mut held = HeldBack::collect(&answered.held_back, &group.lines, &group.held);
        let compared = compare::compare(&group.lines, &lines, &mut held, &mut stamper);
        let earlier = std::mem::replace(&mut group.lines, compared.lines);
        group.held = held.into_kept(&group.lines);
        group.step_word = step_word::after(
            group.step_word.take(),
            &earlier,
            &group.lines,
            issued_before,
            &mut stamper,
        );
        if compared.left {
            let gone = Gone {
                part: answered.part,
                source: answered.source,
                stamp: stamper.stamp(),
            };
            self.gone
                .retain(|earlier| earlier.part != gone.part || earlier.source != gone.source);
            self.gone.push(gone);
        }
    }

    /// Writes the marks of the answers this view draws onto one of its parts.
    fn write_onto(&self, part: &mut Part, answered: &[Answered], now: Duration) {
        let key = part.key;
        let drawn = |source: Source| {
            answered
                .iter()
                .find(|answer| answer.part == key && answer.source == source)
        };
        for group in &self.groups {
            if group.part == key && drawn(group.source).is_some() {
                place::write_marks(&mut part.lines, &group.lines, now);
                if let Some(word) = &group.step_word {
                    place::write_step_word(&mut part.lines, word, now);
                }
            }
        }
        for gone in &self.gone {
            if let Some(answer) = drawn(gone.source).filter(|_| gone.part == key) {
                let keys = own_keys(part, answer);
                place::insert_gone(part, &keys, gone.stamp, now);
            }
        }
    }
}

/// The keys of the lines an answer drew in a part. The change-step answer's own withdrawal and
/// return line closes its block, so it counts too.
fn own_keys(part: &Part, answered: &Answered) -> Vec<String> {
    let mut keys = answered.keys.clone();
    if answered.source == Source::ChangeStep {
        keys.extend(
            part.lines
                .iter()
                .filter(|line| line.key.starts_with(CHANGE_STEP_CHANGED_KEY_PREFIX))
                .map(|line| line.key.clone()),
        );
    }
    keys
}

/// The words of the header mark of one kind, before its age.
fn template_of(kind: MarkKind) -> &'static str {
    match kind {
        MarkKind::Updated => words::STATE_MARK,
        MarkKind::WalksWithdrawn => words::HEADER_MARK_WITHDRAWN,
        MarkKind::WalksBack => words::HEADER_MARK_BACK,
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
