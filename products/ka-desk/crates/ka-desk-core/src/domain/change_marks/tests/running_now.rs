//! The marks of *Running now*.

use super::*;

fn walk_line() -> Line {
    line("walk-0", "The walk is running.")
}

fn with_walks(shot: Shot, lines: Vec<Line>) -> Shot {
    shot.with(PartKey::Running, Source::WalkStates, lines)
}

#[test]
fn the_first_answer_marks_nothing() {
    let first = with_walks(running_change("first", &["plan"]), vec![walk_line()])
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
    let nothing = shot().with(PartKey::Running, Source::ChangeStep, Vec::new());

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
        PartKey::Running,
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
fn an_answer_drawn_with_no_line_then_with_lines_marks_the_new_lines() {
    let none = with_walks(shot(), Vec::new());

    let marked = draw_all(&[&none, &with_walks(shot(), vec![walk_line()])]);

    assert_eq!(says(&marked, "The walk is running."), Some(NEW_NOW));
}

#[test]
fn nothing_is_running_that_appears_after_a_walk_ends_is_marked() {
    let walking =
        with_walks(shot(), vec![walk_line()]).with(PartKey::Running, Source::Running, Vec::new());
    let ended = with_walks(shot(), Vec::new()).with(
        PartKey::Running,
        Source::Running,
        vec![line("nothing", "Nothing is running.")],
    );

    let marked = draw_all(&[&walking, &ended]);

    assert_eq!(says(&marked, "Nothing is running."), Some(NEW_NOW));
    assert_eq!(gone_lines(&marked).len(), 1);
}

#[test]
fn a_walk_line_leaving_draws_the_gone_line_at_the_end_of_running_now() {
    let both = with_walks(running_change("first", &["plan"]), vec![walk_line()]);
    let walk_over = with_walks(running_change("first", &["plan"]), Vec::new());

    let marked = draw_all(&[&both, &walk_over]);

    let gone = gone_lines(&marked);
    assert_eq!(gone.len(), 1);
    assert_eq!(gone[0].text, GONE_NOW);
    assert!(gone[0].marks_change);
    assert_eq!(
        keys_in(&marked, PartKey::Running),
        vec!["change", gone[0].key.as_str()]
    );
}

#[test]
fn walk_states_no_longer_answered_marks_nothing_in_running_now() {
    let both = with_walks(running_change("first", &["plan"]), vec![walk_line()]);
    let withdrawn = running_change("first", &["plan"]).fixed(
        PartKey::Running,
        line("walks", "Which walks are running can't be shown yet."),
    );

    assert_nothing_marked(&draw_all(&[&both, &withdrawn]));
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
