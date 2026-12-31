//! The marks of the change in flight, where *Where the project stands* draws it.

use super::*;
use crate::domain::view::{LineState, LineStateKind};

#[test]
fn the_first_answer_marks_nothing() {
    let first = running_change("first", &["plan"])
        .with(
            PartKey::Stands,
            Source::Journey,
            open_stations(&["Walk it"]),
        )
        .with(
            PartKey::Walked,
            Source::Journey,
            vec![line("count", "79 stations")],
        )
        .state("Walk running");

    assert_nothing_marked(&first.draw(&ChangeMarks::default()));
}

#[test]
fn a_new_change_in_flight_marks_its_line_and_not_its_nested_step() {
    let marked = draw_all(&[
        &running_change("first", &["plan"]),
        &running_change("second", &["plan"]),
    ]);

    assert_eq!(says(&marked, "Change in flight: second"), Some(UPDATED_NOW));
    assert_eq!(says(&marked, "Step: plan"), None);
    assert!(gone_lines(&marked).is_empty());
}

#[test]
fn a_line_new_to_its_part_is_marked_new_and_its_nested_lines_are_not() {
    let nothing = shot().with(PartKey::Stands, Source::ChangeStep, Vec::new());

    let marked = draw_all(&[&nothing, &running_change("first", &["plan"])]);

    assert_eq!(says(&marked, "Change in flight: first"), Some(NEW_NOW));
    assert_eq!(mark_texts(&marked), vec![NEW_NOW]);
}

#[test]
fn a_new_step_under_the_same_change_is_marked_and_the_change_line_is_not() {
    let marked = draw_all(&[
        &running_change("first", &["plan"]),
        &running_change("first", &["plan", "review"]),
    ]);

    assert_eq!(says(&marked, "Step: review"), Some(NEW_NOW));
    assert_eq!(says(&marked, "Step: plan"), None);
    assert_eq!(says(&marked, "Change in flight: first"), None);
    assert_eq!(mark_texts(&marked), vec![NEW_NOW]);
}

#[test]
fn steps_with_the_same_name_are_matched_one_to_one_in_order() {
    let marked = draw_all(&[
        &running_change("first", &["review"]),
        &running_change("first", &["review", "review"]),
    ]);

    let steps = &marked.parts[0].lines[0].lines;
    assert_eq!(steps[0].mark, None);
    assert_eq!(
        steps[1].mark.as_ref().map(|mark| mark.text.as_str()),
        Some(NEW_NOW)
    );
    assert!(gone_lines(&marked).is_empty());
}

#[test]
fn a_state_file_line_replaced_by_a_running_change_line_is_one_left_and_one_new() {
    let unreadable = shot().with(
        PartKey::Stands,
        Source::ChangeStep,
        vec![line(
            "change-state",
            "The change's state can't be shown from this file:",
        )],
    );

    let marked = draw_all(&[&unreadable, &running_change("first", &["plan"])]);

    assert_eq!(says(&marked, "Change in flight: first"), Some(NEW_NOW));
    assert_eq!(gone_lines(&marked).len(), 1);
}

#[test]
fn a_step_leaving_draws_the_gone_line_right_after_the_change() {
    let both = running_change("first", &["plan", "review"]);
    let one = running_change("first", &["plan"]);

    let marked = draw_all(&[&both, &one]);

    let gone = gone_lines(&marked);
    assert_eq!(gone.len(), 1);
    assert_eq!(gone[0].text, GONE_NOW);
    assert!(gone[0].marks_change);
    assert_eq!(
        keys_in(&marked, PartKey::Stands),
        vec!["change", gone[0].key.as_str()]
    );
}

#[test]
fn an_unusable_answer_with_a_held_value_marks_nothing() {
    let read = running_change("first", &["plan"]);
    let mut held = read.clone();
    held.parts[0].lines[0].old = Some("Old · read at 14:05".into());

    assert_nothing_marked(&draw_all(&[&read, &held]));
}

#[test]
fn a_nested_line_leaving_draws_the_gone_line() {
    let marked = draw_all(&[
        &running_change("first", &["plan", "review"]),
        &running_change("first", &["plan"]),
    ]);

    assert_eq!(mark_texts(&marked), Vec::<&str>::new());
    assert_eq!(gone_lines(&marked).len(), 1);
}

#[test]
fn a_line_that_left_and_comes_back_is_marked_new() {
    let marked = draw_all(&[
        &running_change("first", &["plan", "review"]),
        &running_change("first", &["plan"]),
        &running_change("first", &["plan", "review"]),
    ]);

    assert_eq!(says(&marked, "Step: review"), Some(NEW_NOW));
}

#[test]
fn a_changed_parent_and_its_changed_child_each_carry_their_own_mark() {
    let marked = draw_all(&[
        &running_change("first", &["plan"]),
        &running_change("second", &["review"]),
    ]);

    let parent = mark_of(&marked, "Change in flight: second").unwrap();
    let child = mark_of(&marked, "Step: review").unwrap();
    assert_eq!(parent.text, UPDATED_NOW);
    assert_eq!(child.text, UPDATED_NOW);
    assert_ne!(parent.key, child.key);
    assert_eq!(mark_texts(&marked), vec![UPDATED_NOW, UPDATED_NOW]);
    assert!(gone_lines(&marked).is_empty());
}

/// A step line with the lines under it, carrying the state word `done` when it is done.
fn step_line(key: &str, name: &str, done: bool, under: Vec<Line>) -> Line {
    let mut step = nested(key, &format!("Step: {name}"), under);
    if done {
        step.state = Some(LineState {
            kind: LineStateKind::Done,
            text: "done".into(),
        });
    }
    step
}

fn place_line() -> Line {
    line("place", "Its place in the chain can't be shown yet.")
}

/// The stands part with the change `c` and the given step lines under it.
fn change_with_steps(steps: Vec<Line>) -> Shot {
    shot().with(
        PartKey::Stands,
        Source::ChangeStep,
        vec![nested("change", "Change in flight: c", steps)],
    )
}

#[test]
fn a_nested_line_whose_words_stay_and_whose_state_turns_done_is_marked_updated() {
    let running = change_with_steps(vec![step_line("step-0", "plan", false, vec![place_line()])]);
    let done = change_with_steps(vec![step_line("step-0", "plan", true, vec![place_line()])]);

    let marked = draw_all(&[&running, &done]);

    assert_eq!(says(&marked, "Step: plan"), Some(UPDATED_NOW));
    assert_eq!(
        says(&marked, "Change in flight: c"),
        Some("plan done · just now"),
        "the change's own line says which step turned"
    );
    assert_eq!(
        mark_texts(&marked),
        vec!["plan done · just now", UPDATED_NOW]
    );
    assert!(gone_lines(&marked).is_empty());
}

#[test]
fn a_nested_line_whose_state_goes_is_marked_updated() {
    let done = change_with_steps(vec![step_line("step-0", "plan", true, vec![place_line()])]);
    let running = change_with_steps(vec![step_line("step-0", "plan", false, vec![place_line()])]);

    let marked = draw_all(&[&done, &running]);

    assert_eq!(says(&marked, "Step: plan"), Some(UPDATED_NOW));
    assert_eq!(mark_texts(&marked), vec![UPDATED_NOW]);
}

#[test]
fn a_line_with_the_same_words_and_the_same_state_keeps_its_mark() {
    let running = change_with_steps(vec![step_line("step-0", "plan", false, vec![place_line()])]);
    let done = change_with_steps(vec![step_line("step-0", "plan", true, vec![place_line()])]);

    let first = draw_all(&[&running, &done]);
    let again = done.clone().at(220).draw(&first.after);

    let kept = mark_of(&again, "Step: plan").expect("the standing mark stays");
    let first_shown = mark_of(&first, "Step: plan").expect("the mark was given");
    assert_eq!(kept.key, first_shown.key);
    assert!(kept.text.starts_with("Updated"), "{}", kept.text);
    assert_ne!(kept.text, UPDATED_NOW, "its age counts from the first view");
    assert_eq!(mark_texts(&again).len(), 2, "the step's mark and the word");
    let word = says(&again, "Change in flight: c").expect("the word stands");
    assert_eq!(word, "plan done · 2 min ago");
}

#[test]
fn a_nested_line_not_in_the_view_before_that_comes_back_done_is_marked_new() {
    let before = change_with_steps(vec![step_line("step-0", "plan", false, vec![place_line()])]);
    let after = change_with_steps(vec![
        step_line("step-0", "plan", false, vec![place_line()]),
        step_line("step-1", "review", true, vec![place_line()]),
    ]);

    let marked = draw_all(&[&before, &after]);

    assert_eq!(says(&marked, "Step: review"), Some(NEW_NOW));
    assert_eq!(says(&marked, "Step: plan"), None);
}

/// Holds at the base: a nested line that leaves already draws the removal line, and the change
/// keeps that (Example 11).
#[test]
fn a_nested_run_line_leaving_when_its_step_turns_done_draws_the_removal_line() {
    let run = line("run", "Identified as: run-1");
    let running = change_with_steps(vec![step_line(
        "step-0",
        "plan",
        false,
        vec![place_line(), run],
    )]);
    let done = change_with_steps(vec![step_line("step-0", "plan", true, vec![place_line()])]);

    let marked = draw_all(&[&running, &done]);

    let gone = gone_lines(&marked);
    assert_eq!(gone.len(), 1);
    assert_eq!(gone[0].text, GONE_NOW);
    assert_eq!(
        keys_in(&marked, PartKey::Stands).last().copied(),
        Some(gone[0].key.as_str())
    );
}

/// The stands part with the change `c`, its place line and the given steps, and the stands part with
/// the given open stations, which no answer of the change step touches.
fn steps_beside_stations(steps: Vec<Line>, stations: &[&str]) -> Shot {
    change_with_steps(steps).with(PartKey::Stands, Source::Journey, open_stations(stations))
}

#[test]
fn a_held_back_done_line_that_is_not_drawn_leaves_no_removal_line_and_keeps_its_record() {
    let both = change_with_steps(vec![
        step_line("step-0", "plan", true, vec![place_line()]),
        step_line("step-1", "review", false, vec![place_line()]),
    ]);
    let held = change_with_steps(vec![step_line(
        "step-1",
        "review",
        false,
        vec![place_line()],
    )])
    .holding_back(&["step-0"]);

    let marked = draw_all(&[&both, &held]);

    assert!(gone_lines(&marked).is_empty());
    assert_eq!(mark_texts(&marked), Vec::<&str>::new());
    let kept: Vec<&str> = marked.after.groups[0]
        .held
        .iter()
        .map(|record| record.key.as_str())
        .collect();
    assert_eq!(kept, vec!["step-0"]);
}

#[test]
fn a_held_back_line_drawn_again_carries_its_earlier_mark_at_its_first_shown_age() {
    let running = change_with_steps(vec![step_line("step-0", "plan", false, vec![place_line()])]);
    let done = change_with_steps(vec![
        step_line("step-0", "plan", true, vec![place_line()]),
        step_line("step-1", "review", false, vec![place_line()]),
    ]);
    let held = change_with_steps(vec![step_line(
        "step-1",
        "review",
        false,
        vec![place_line()],
    )])
    .holding_back(&["step-0"]);
    let first = draw_all(&[&running, &done]);
    let given = mark_of(&first, "Step: plan")
        .expect("turning done is marked")
        .key
        .clone();

    let held_back = held.clone().at(130).draw(&first.after);
    let again = done.clone().at(220).draw(&held_back.after);

    let back = mark_of(&again, "Step: plan").expect("the kept mark is drawn again");
    assert_eq!(back.key, given);
    assert!(back.text.starts_with("Updated"), "{}", back.text);
    assert_ne!(back.text, UPDATED_NOW, "its age counts from its first view");
    assert!(!again.first_given.contains(&back.key));
    assert!(again.first_given.is_empty());
    assert!(gone_lines(&again).is_empty());
}

#[test]
fn a_parent_leaving_still_draws_the_removal_line_with_a_held_back_line_under_it() {
    let both = change_with_steps(vec![
        step_line("step-0", "plan", true, vec![place_line()]),
        step_line("step-1", "review", false, vec![place_line()]),
    ]);
    let walk_ended = shot()
        .with(PartKey::Stands, Source::ChangeStep, Vec::new())
        .holding_back(&["step-0"]);

    let marked = draw_all(&[&both, &walk_ended]);

    let gone = gone_lines(&marked);
    assert_eq!(gone.len(), 1);
    assert_eq!(
        keys_in(&marked, PartKey::Stands).last().copied(),
        Some(gone[0].key.as_str())
    );
}

#[test]
fn a_line_drawn_again_under_a_newly_drawn_parent_takes_its_kept_mark() {
    let running = change_with_steps(vec![step_line("step-0", "plan", false, vec![place_line()])]);
    let done = change_with_steps(vec![step_line("step-0", "plan", true, vec![place_line()])]);
    let walk_ended = shot()
        .with(PartKey::Stands, Source::ChangeStep, Vec::new())
        .holding_back(&["step-0"]);
    let first = draw_all(&[&running, &done]);
    let given = mark_of(&first, "Step: plan")
        .expect("turning done is marked")
        .key
        .clone();

    let ended = walk_ended.at(130).draw(&first.after);
    let back = done.clone().at(160).draw(&ended.after);

    assert_eq!(says(&back, "Change in flight: c"), Some(NEW_NOW));
    let step = mark_of(&back, "Step: plan").expect("the kept mark is drawn");
    assert_eq!(step.key, given);
    assert!(step.text.starts_with("Updated"), "{}", step.text);
}

#[test]
fn a_held_back_record_a_later_answer_no_longer_lists_is_dropped_and_the_line_drawn_after_is_marked_new()
 {
    let running = change_with_steps(vec![step_line("step-0", "plan", false, vec![place_line()])]);
    let done = change_with_steps(vec![
        step_line("step-0", "plan", true, vec![place_line()]),
        step_line("step-1", "review", false, vec![place_line()]),
    ]);
    let held = change_with_steps(vec![step_line(
        "step-1",
        "review",
        false,
        vec![place_line()],
    )]);
    let held_back = held.clone().holding_back(&["step-0"]);

    let kept = draw_all(&[&running, &done, &held_back]);
    assert_eq!(kept.after.groups[0].held.len(), 1);
    let dropped = held.draw(&kept.after);
    assert!(dropped.after.groups[0].held.is_empty());
    let back = done.draw(&dropped.after);

    assert_eq!(says(&back, "Step: plan"), Some(NEW_NOW));
}

#[test]
fn an_answer_with_no_held_back_keys_changes_nothing_for_any_other_group() {
    let both = steps_beside_stations(
        vec![
            step_line("step-0", "plan", true, vec![place_line()]),
            step_line("step-1", "review", false, vec![place_line()]),
        ],
        &["One", "Two"],
    );
    let next = steps_beside_stations(
        vec![step_line("step-1", "review", false, vec![place_line()])],
        &["One"],
    )
    .holding_back(&["step-0"]);

    let marked = draw_all(&[&both, &next]);

    assert_eq!(
        gone_in_part(&marked, PartKey::Stands).len(),
        1,
        "the held-back step leaves no removal line, and the station that left does"
    );
    gone_following(&marked, "open-");
}

fn gone_in_part(marked: &Marked, key: PartKey) -> Vec<&Line> {
    marked
        .parts
        .iter()
        .filter(|part| part.key == key)
        .flat_map(|part| part.lines.iter())
        .filter(|line| line.key.starts_with("changed-gone-"))
        .collect()
}

/// The change `c` as in flight, with the line saying what no reading gives, and a step under it.
fn change_saying_what_is_not_given(words: &str) -> Shot {
    change_with_steps(vec![
        line("not-given-run-time", words),
        step_line("step-0", "plan", false, vec![]),
    ])
}

#[test]
fn a_line_saying_what_no_reading_gives_carries_no_mark_when_it_is_reworded_or_first_drawn() {
    let role_and_time = change_saying_what_is_not_given("The role and the time.");
    let time_alone = change_saying_what_is_not_given("The time.");
    let no_change = shot().with(
        PartKey::Stands,
        Source::ChangeStep,
        vec![line("change", "No change is in flight.")],
    );

    assert_nothing_marked(&draw_all(&[&role_and_time, &time_alone]));
    let begun = draw_all(&[&no_change, &role_and_time]);
    assert_eq!(says(&begun, "Change in flight: c"), Some(UPDATED_NOW));
    assert_eq!(says(&begun, "The role and the time."), None);
}

#[test]
fn a_line_saying_what_no_reading_gives_leaves_no_removal_line_when_it_goes() {
    let no_step = change_with_steps(vec![line("not-given-run-time", "The time.")]);
    let nothing_under = change_with_steps(Vec::new());

    assert_nothing_marked(&draw_all(&[&no_step, &nothing_under]));
}
