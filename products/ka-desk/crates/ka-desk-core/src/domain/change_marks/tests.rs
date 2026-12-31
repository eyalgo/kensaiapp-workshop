use std::path::PathBuf;
use std::time::Duration;

use super::{Answered, ChangeMarks, Drawing, HeaderWords, Marked, Source};
use crate::domain::project::{LatestChange, ReadingChange};
use crate::domain::view::{Line, Mark, Part, PartKey};
use crate::domain::words;
use crate::ports::Moment;

const NEW_NOW: &str = "New · just now";
const UPDATED_NOW: &str = "Updated · just now";
const GONE_NOW: &str = "Something shown here before is no longer given · just now";

/// One drawing of a project view, built by hand.
#[derive(Clone)]
struct Shot {
    instance: PathBuf,
    project: String,
    seconds: u64,
    lost: bool,
    parts: Vec<Part>,
    answered: Vec<Answered>,
    state: ShotState,
    walks_change: Option<LatestChange>,
}

/// The header's words of a hand-built drawing, and where they come from.
#[derive(Clone)]
enum ShotState {
    Unread,
    NotGiven(String),
    FromAnswer(String),
}

fn shot() -> Shot {
    Shot {
        instance: PathBuf::from("/work/inst"),
        project: "tracker18".into(),
        seconds: 100,
        lost: false,
        parts: Vec::new(),
        answered: Vec::new(),
        state: ShotState::Unread,
        walks_change: None,
    }
}

impl Shot {
    fn at(mut self, seconds: u64) -> Self {
        self.seconds = seconds;
        self
    }

    fn lost(mut self) -> Self {
        self.lost = true;
        self
    }

    fn project(mut self, name: &str) -> Self {
        self.project = name.into();
        self
    }

    fn instance(mut self, folder: &str) -> Self {
        self.instance = folder.into();
        self
    }

    /// The header's words, drawn from a walk-states answer.
    fn state(mut self, words: &str) -> Self {
        self.state = ShotState::FromAnswer(words.into());
        self
    }

    /// The header's words, drawn while the walk-states reading is not given.
    fn not_given(mut self, words: &str) -> Self {
        self.state = ShotState::NotGiven(words.into());
        self
    }

    /// The walks reading's latest change, as the open project holds it.
    fn walks(mut self, change: ReadingChange, number: u64) -> Self {
        self.walks_change = Some(LatestChange { change, number });
        self
    }

    /// Lines drawn from one reading's answer.
    fn with(mut self, key: PartKey, source: Source, lines: Vec<Line>) -> Self {
        self.answered.push(Answered {
            part: key,
            source,
            keys: lines.iter().map(|line| line.key.clone()).collect(),
            held_back: Vec::new(),
        });
        self.part_mut(key).lines.extend(lines);
        self
    }

    /// The change-step answer holds back the lines with these keys from this drawing.
    fn holding_back(mut self, keys: &[&str]) -> Self {
        let answer = self
            .answered
            .iter_mut()
            .find(|answer| answer.source == Source::ChangeStep)
            .expect("a change-step answer is drawn");
        answer.held_back = keys.iter().map(|key| (*key).to_owned()).collect();
        self
    }

    /// A line that says the same whatever a reading answers.
    fn fixed(mut self, key: PartKey, line: Line) -> Self {
        self.part_mut(key).lines.push(line);
        self
    }

    fn part_mut(&mut self, key: PartKey) -> &mut Part {
        let at = match self.parts.iter().position(|part| part.key == key) {
            Some(at) => at,
            None => {
                self.parts.push(Part {
                    key,
                    heading: "Heading".into(),
                    lines: Vec::new(),
                });
                self.parts.len() - 1
            }
        };
        &mut self.parts[at]
    }

    fn draw(&self, ledger: &ChangeMarks) -> Marked {
        let now = Moment {
            since_start: Duration::from_secs(self.seconds),
            clock_time: "14:05".into(),
        };
        ledger.mark(Drawing {
            instance: &self.instance,
            project: &self.project,
            now: Some(&now),
            lost: self.lost,
            parts: self.parts.clone(),
            answered: self.answered.clone(),
            state: match &self.state {
                ShotState::Unread => HeaderWords::Unread,
                ShotState::NotGiven(words) => HeaderWords::NotGiven(words),
                ShotState::FromAnswer(words) => HeaderWords::FromAnswer(words),
            },
            walks_change: self.walks_change,
        })
    }
}

/// Draws `shots` one after another and gives the last one's result.
fn draw_all(shots: &[&Shot]) -> Marked {
    let mut ledger = ChangeMarks::default();
    let mut last = None;
    for shot in shots {
        let marked = shot.draw(&ledger);
        ledger = marked.after.clone();
        last = Some(marked);
    }
    last.expect("at least one drawing")
}

fn line(key: &str, text: &str) -> Line {
    nested(key, text, Vec::new())
}

fn nested(key: &str, text: &str, lines: Vec<Line>) -> Line {
    Line {
        key: key.into(),
        text: text.into(),
        path: None,
        old: None,
        state: None,
        lines,
        marks_change: false,
        unseen: false,
        mark: None,
    }
}

fn all_lines(marked: &Marked) -> Vec<&Line> {
    fn walk<'a>(lines: &'a [Line], found: &mut Vec<&'a Line>) {
        for line in lines {
            found.push(line);
            walk(&line.lines, found);
        }
    }
    let mut found = Vec::new();
    for part in &marked.parts {
        walk(&part.lines, &mut found);
    }
    found
}

fn mark_of<'a>(marked: &'a Marked, text: &str) -> Option<&'a Mark> {
    all_lines(marked)
        .into_iter()
        .find(|line| line.text == text)
        .unwrap_or_else(|| panic!("no line reads {text}"))
        .mark
        .as_ref()
}

fn says<'a>(marked: &'a Marked, text: &str) -> Option<&'a str> {
    mark_of(marked, text).map(|mark| mark.text.as_str())
}

/// Every line mark's words, in drawn order.
fn mark_texts(marked: &Marked) -> Vec<&str> {
    all_lines(marked)
        .into_iter()
        .filter_map(|line| line.mark.as_ref())
        .map(|mark| mark.text.as_str())
        .collect()
}

fn gone_lines(marked: &Marked) -> Vec<&Line> {
    all_lines(marked)
        .into_iter()
        .filter(|line| line.key.starts_with("changed-gone-"))
        .collect()
}

fn keys_in(marked: &Marked, key: PartKey) -> Vec<&str> {
    marked
        .parts
        .iter()
        .find(|part| part.key == key)
        .expect("the part is drawn")
        .lines
        .iter()
        .map(|line| line.key.as_str())
        .collect()
}

fn assert_nothing_marked(marked: &Marked) {
    assert_eq!(mark_texts(marked), Vec::<&str>::new());
    assert!(gone_lines(marked).is_empty());
    assert_eq!(marked.state_mark, None);
}

/// The change in flight with its steps, each running.
fn change_in_flight(name: &str, steps: &[&str]) -> Vec<Line> {
    let steps = steps
        .iter()
        .enumerate()
        .map(|(index, step)| {
            nested(
                &format!("step-{index}"),
                &format!("Step: {step}"),
                vec![line("place", "Its place in the chain can't be shown yet.")],
            )
        })
        .collect();
    vec![nested(
        "change",
        &format!("Change in flight: {name}"),
        steps,
    )]
}

fn running_change(name: &str, steps: &[&str]) -> Shot {
    shot().with(
        PartKey::Stands,
        Source::ChangeStep,
        change_in_flight(name, steps),
    )
}

/// *Where the project stands* with the given journey lines and the finish line after them.
fn stands(lines: Vec<Line>) -> Shot {
    shot().with(PartKey::Stands, Source::Journey, lines).fixed(
        PartKey::Stands,
        line("finish", "The finish line can't be shown yet."),
    )
}

fn open_stations(names: &[&str]) -> Vec<Line> {
    names
        .iter()
        .enumerate()
        .map(|(index, name)| line(&format!("open-{index}"), &format!("Open station: {name}")))
        .collect()
}

mod change_in_flight;
mod header_and_ends;
mod stands_and_walked;
mod step_word;

fn independent(steps: &[&str], stations: &[&str], seconds: u64) -> Shot {
    running_change("first", steps)
        .with(PartKey::Stands, Source::Journey, open_stations(stations))
        .fixed(
            PartKey::Stands,
            line(
                "journey-back",
                "Station and seed details shown again · just now",
            ),
        )
        .fixed(
            PartKey::Stands,
            line("finish", "The finish line can't be shown yet."),
        )
        .at(seconds)
}

/// The one removal line standing right after the line whose key begins with `before`, in *Where
/// the project stands*: the change's after `change`, the journey's after its last `open-` line.
fn gone_following<'a>(marked: &'a Marked, before: &str) -> &'a Line {
    let part = marked
        .parts
        .iter()
        .find(|part| part.key == PartKey::Stands)
        .unwrap();
    let gone: Vec<_> = part
        .lines
        .windows(2)
        .filter(|pair| pair[0].key.starts_with(before) && pair[1].key.starts_with("changed-gone-"))
        .map(|pair| &pair[1])
        .collect();
    assert_eq!(
        gone.len(),
        1,
        "after {before}: {:?}",
        keys_in(marked, PartKey::Stands)
    );
    gone[0]
}

fn two_stamps() -> (Marked, Marked) {
    let removed = draw_all(&[
        &independent(&["plan", "review"], &["One"], 100),
        &independent(&["plan"], &["One"], 160),
    ]);
    let station = independent(&["plan"], &["One", "Two"], 280).draw(&removed.after);
    (removed, station)
}

/// The shot with a change in flight at `steps`, drawn from the change-step answer.
fn in_flight(steps: &[&str]) -> Shot {
    shot().with(
        PartKey::Stands,
        Source::ChangeStep,
        change_in_flight("c", steps),
    )
}

#[test]
fn first_given_holds_the_keys_of_the_marks_a_drawing_gives_and_only_those() {
    let marked = draw_all(&[
        &in_flight(&["plan", "build"]),
        &in_flight(&["review", "test"]).at(120),
    ]);

    let mut given = marked.first_given.clone();
    given.sort();
    let mut keys = vec![
        mark_of(&marked, "Step: review")
            .expect("marked")
            .key
            .clone(),
        mark_of(&marked, "Step: test").expect("marked").key.clone(),
    ];
    keys.sort();
    assert_eq!(given, keys);
}

#[test]
fn a_redraw_of_standing_marks_gives_none() {
    let marked = draw_all(&[
        &in_flight(&["plan"]),
        &in_flight(&["review"]).at(120),
        &in_flight(&["review"]).at(130),
    ]);

    assert_eq!(says(&marked, "Step: review"), Some("Updated · just now"));
    assert_eq!(marked.first_given, Vec::<String>::new());
}

#[test]
fn the_first_drawing_for_a_project_gives_none() {
    let marked = draw_all(&[&in_flight(&["plan"])]);

    assert_eq!(marked.first_given, Vec::<String>::new());
}

#[test]
fn a_lost_drawing_gives_none() {
    let marked = draw_all(&[
        &in_flight(&["plan"]),
        &in_flight(&["review"]).at(120).lost(),
    ]);

    assert_eq!(marked.first_given, Vec::<String>::new());
}

#[test]
fn mark_keys_keep_counting_across_a_switch_to_another_project() {
    let first = draw_all(&[&in_flight(&["plan"]), &in_flight(&["review"]).at(120)]);
    assert!(!first.first_given.is_empty());

    let started = in_flight(&["plan"]).project("other").draw(&first.after);
    let next = in_flight(&["review"])
        .project("other")
        .at(120)
        .draw(&started.after);

    assert!(!next.first_given.is_empty());
    for key in &next.first_given {
        assert!(
            !first.first_given.contains(key),
            "{key} was handed out for the first project and again for the other"
        );
    }
}
