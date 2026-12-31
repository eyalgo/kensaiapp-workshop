//! The word beside the change's name that names the steps the newest changing answer turned
//! running or done.

use super::*;
use crate::domain::view::{LineState, LineStateKind};

/// A step line in the given state, with the run lines under it.
fn step(key: &str, name: &str, kind: LineStateKind, runs: &[&str]) -> Line {
    let mut line = nested(
        key,
        &format!("Step: {name}"),
        runs.iter()
            .enumerate()
            .map(|(index, run)| {
                self::line(
                    &format!("{key}-run-{index}"),
                    &format!("Identified as {run}"),
                )
            })
            .collect(),
    );
    line.state = Some(LineState {
        kind,
        text: match kind {
            LineStateKind::Done => "done",
            LineStateKind::Running => "running",
        }
        .into(),
    });
    line
}

fn change(name: &str, steps: Vec<Line>) -> Shot {
    shot().with(
        PartKey::Stands,
        Source::ChangeStep,
        vec![nested(
            "change",
            &format!("Change in flight: {name}"),
            steps,
        )],
    )
}

fn word<'a>(marked: &'a Marked, name: &str) -> Option<&'a Mark> {
    mark_of(marked, &format!("Change in flight: {name}"))
}

use LineStateKind::{Done, Running};

#[test]
fn a_projects_first_reading_gives_no_word() {
    let first = change("c", vec![step("step-0", "plan", Done, &["r1"])]);

    assert_nothing_marked(&first.draw(&ChangeMarks::default()));
}

#[test]
fn the_word_names_each_step_the_answer_turned_in_the_stones_order() {
    let before = change("c", vec![step("step-0", "plan", Running, &["r1"])]);
    let after = change(
        "c",
        vec![
            step("step-0", "plan", Done, &["r1"]),
            step("step-1", "build", Running, &["r2"]),
        ],
    );

    let marked = draw_all(&[&before, &after]);

    assert_eq!(
        says(&marked, "Change in flight: c"),
        Some("plan done, build running · just now")
    );
}

#[test]
fn a_step_with_several_runs_is_named_once_and_running_wins() {
    let before = change("c", Vec::new());
    let after = change(
        "c",
        vec![
            step("step-0", "build", Done, &["r1"]),
            step("step-1", "build", Running, &["r2"]),
        ],
    );

    let marked = draw_all(&[&before, &after]);

    assert_eq!(
        says(&marked, "Change in flight: c"),
        Some("build running · just now")
    );
}

#[test]
fn the_word_ages_and_stands_under_the_same_key_without_rising_again() {
    let before = change("c", vec![step("step-0", "plan", Running, &["r1"])]);
    let after = change("c", vec![step("step-0", "plan", Done, &["r1"])]);
    let first = draw_all(&[&before, &after]);

    let later = after.clone().at(220).draw(&first.after);

    let kept = word(&later, "c").expect("the word stands");
    assert_eq!(kept.key, word(&first, "c").expect("the word was given").key);
    assert_eq!(kept.text, "plan done · 2 min ago");
    assert!(later.first_given.is_empty());
}

#[test]
fn a_later_changing_answer_replaces_the_word() {
    let one = change("c", vec![step("step-0", "plan", Running, &["r1"])]);
    let two = change("c", vec![step("step-0", "plan", Done, &["r1"])]);
    let three = change(
        "c",
        vec![
            step("step-0", "plan", Done, &["r1"]),
            step("step-1", "build", Running, &["r2"]),
        ],
    );
    let first = draw_all(&[&one, &two]);

    let next = three.at(130).draw(&first.after);

    let replaced = word(&next, "c").expect("a word stands");
    assert_ne!(replaced.key, word(&first, "c").expect("the first word").key);
    assert_eq!(replaced.text, "build running · just now");
}

#[test]
fn another_change_in_flight_takes_the_word_away() {
    let one = change("c", vec![step("step-0", "plan", Running, &["r1"])]);
    let two = change("c", vec![step("step-0", "plan", Done, &["r1"])]);
    let other = change("d", vec![step("step-0", "plan", Done, &["r1"])]);
    let first = draw_all(&[&one, &two]);

    let next = other.at(130).draw(&first.after);

    assert_eq!(says(&next, "Change in flight: d"), Some(UPDATED_NOW));
    assert!(
        mark_texts(&next)
            .iter()
            .all(|text| !text.contains("plan done"))
    );
}

#[test]
fn a_running_step_leaving_takes_a_running_word_away_and_a_done_word_stays() {
    let one = change("c", Vec::new());
    let running = change("c", vec![step("step-0", "plan", Running, &["r1"])]);
    let done = change("c", vec![step("step-0", "plan", Done, &["r1"])]);
    let gone = change("c", Vec::new());

    let calls_running = draw_all(&[&one, &running]);
    let left = gone.clone().at(130).draw(&calls_running.after);
    assert!(
        word(&left, "c").is_none(),
        "the running step is no longer given"
    );

    let calls_done = draw_all(&[&running, &done]);
    let left = gone.at(200).draw(&calls_done.after);
    assert_eq!(
        says(&left, "Change in flight: c"),
        Some("plan done · 1 min ago")
    );
}

#[test]
fn a_step_named_like_a_placeholder_or_with_markup_is_worded_as_given() {
    for name in ["{age}", "<img src=x onerror=alert(1)>"] {
        let before = change("c", Vec::new());
        let after = change("c", vec![step("step-0", name, Done, &["r1"])]);

        let marked = draw_all(&[&before, &after]);

        assert_eq!(
            says(&marked, "Change in flight: c").map(str::to_owned),
            Some(format!("{name} done · just now"))
        );
    }
}
