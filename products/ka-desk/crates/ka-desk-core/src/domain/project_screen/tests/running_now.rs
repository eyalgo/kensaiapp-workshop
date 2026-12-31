//! The tests of the running-now part: each walk, its steps and its runs.

use super::*;
use crate::domain::project::Arrival;
use crate::domain::{LineState, LineStateKind, Source};
use crate::ports::{Answer, Generation};

#[test]
fn a_running_change_names_its_key_and_its_step_and_says_the_place_cannot_be_shown_and_names_no_role()
 {
    let project = answered(
        change(
            ChangeStatus::Running,
            Some("2026-12-09_x"),
            &[("specs", "run-1")],
        ),
        vec![],
    );
    let lines = running_lines(&project);
    assert_eq!(lines.len(), 1);
    let expected = words::fill(
        words::CHANGE_IN_FLIGHT,
        &[(words::CHANGE_KEY, "2026-12-09_x")],
    );
    assert_eq!(lines[0].text, expected);
    let steps = &lines[0].lines;
    assert_eq!(words_of(steps), ["Step: specs"]);
    assert_eq!(words_of(&steps[0].lines), [words::STEP_PLACE]);
    for role in ["Developer", "Architect", "Tech Lead", "QA"] {
        assert!(!format!("{lines:?}").contains(role));
    }
}

#[test]
fn a_running_change_with_no_key_says_the_change_cannot_be_shown_and_still_lists_its_steps() {
    let project = answered(
        change(ChangeStatus::Running, None, &[("specs", "run-1")]),
        vec![],
    );
    let lines = running_lines(&project);
    assert_eq!(words_of(&lines), [words::CHANGE_IN_FLIGHT_NO_KEY]);
    assert_eq!(words_of(&lines[0].lines), ["Step: specs"]);
}

#[test]
fn two_steps_named_audit_each_show_their_run() {
    let project = answered(
        change(
            ChangeStatus::Running,
            Some("k"),
            &[
                ("audit", "audit-a"),
                ("audit", "audit-b"),
                ("merge", "audit-c"),
            ],
        ),
        vec![],
    );
    let steps = &running_lines(&project)[0].lines;
    for (step, name) in [(&steps[0], "audit-a"), (&steps[1], "audit-b")] {
        let lines = words_of(&step.lines);
        let expected = words::fill(words::STEP_RUN, &[(words::RUN_NAME, name)]);
        assert_eq!(lines, [expected.as_str(), words::STEP_PLACE]);
        let own = own_words_of_the_run_line(lines[0], name);
        assert!(holds_no_form_of_run(&own), "the line's own words: {own}");
    }
    assert_eq!(
        words_of(&steps[2].lines),
        [words::STEP_PLACE],
        "a name alone needs no run"
    );
}

#[test]
fn a_run_name_that_itself_holds_run_is_shown_as_given() {
    let project = answered(
        change(
            ChangeStatus::Running,
            Some("k"),
            &[("plan", "run-1"), ("plan", "run-2")],
        ),
        vec![],
    );
    let steps = &running_lines(&project)[0].lines;
    for (step, name) in [(&steps[0], "run-1"), (&steps[1], "run-2")] {
        let line = words_of(&step.lines)[0];
        assert!(line.contains(name), "the server's name is shown as given");
        let own = own_words_of_the_run_line(line, name);
        assert!(holds_no_form_of_run(&own), "the line's own words: {own}");
    }
}

#[test]
fn a_running_build_idea_queue_waiting_on_row_three_with_no_move_shows_row_three() {
    let row = WalkStep {
        row: Some("3".into()),
        ..WalkStep::default()
    };
    let project = answered(
        nothing_in_flight(),
        vec![step_walk(WalkKind::BuildIdea, vec![row])],
    );
    let lines = running_lines(&project);
    assert_eq!(words_of(&lines), [words::OWED_RUNNING]);
    assert_eq!(words_of(&lines[0].lines), ["Owed move 3"]);
}

#[test]
fn a_running_build_idea_queue_with_a_move_shows_the_move() {
    let row = WalkStep {
        row: Some("3".into()),
        move_name: Some("audit-pass".into()),
        ..WalkStep::default()
    };
    let project = answered(
        nothing_in_flight(),
        vec![step_walk(WalkKind::BuildIdea, vec![row])],
    );
    assert_eq!(
        words_of(&running_lines(&project)[0].lines),
        ["Owed move 3: audit-pass"]
    );
}

#[test]
fn a_running_product_docs_walk_shows_its_document() {
    let document = WalkStep {
        document: Some("SRS".into()),
        ..WalkStep::default()
    };
    let project = answered(
        nothing_in_flight(),
        vec![step_walk(WalkKind::ProductDocs, vec![document])],
    );
    let lines = running_lines(&project);
    assert_eq!(words_of(&lines), [words::DOCUMENTS_RUNNING]);
    assert_eq!(words_of(&lines[0].lines), ["Document: SRS"]);
}

#[test]
fn a_running_walk_waiting_on_no_step_says_so() {
    let project = answered(
        nothing_in_flight(),
        vec![step_walk(WalkKind::Change, vec![])],
    );
    let lines = running_lines(&project);
    assert_eq!(words_of(&lines), [words::CHANGE_WALK_RUNNING]);
    assert_eq!(words_of(&lines[0].lines), [words::NO_STEP]);
}

#[test]
fn an_unreadable_change_state_and_a_not_a_change_walk_state_show_the_state_file_path() {
    for status in [ChangeStatus::Unreadable, ChangeStatus::NotAChangeWalk] {
        let project = answered(change(status, None, &[]), vec![]);
        let lines = running_lines(&project);
        assert_eq!(words_of(&lines), [words::CHANGE_STATE_FILE]);
        assert_eq!(lines[0].path.as_deref(), Some("/work/inst/change.json"));
    }
}

#[test]
fn a_walk_whose_case_is_unreadable_or_not_a_walk_of_its_kind_says_that_walks_state_cannot_be_shown_with_its_path()
 {
    for case in [WalkCase::Unreadable, WalkCase::NotAWalkOfItsKind] {
        let mut walk = step_walk(WalkKind::BuildIdea, vec![]);
        walk.case = case;
        let project = answered(nothing_in_flight(), vec![walk]);
        let lines = running_lines(&project);
        assert_eq!(words_of(&lines), [words::OWED_STATE_FILE]);
        assert_eq!(lines[0].path.as_deref(), Some("/work/inst/walk.json"));
    }
}

#[test]
fn before_an_answer_the_part_says_it_is_being_read_never_nothing_is_running() {
    let lines = running_lines(&project());
    assert_eq!(words_of(&lines), [words::READING_JOURNEY]);

    let mut half = project();
    half.walk_states = held(walks(vec![]), 10, "14:05");
    let lines = running_lines(&half);
    assert_eq!(words_of(&lines), [words::READING_JOURNEY]);
}

#[test]
fn nothing_is_running_shows_once_both_readings_answered_with_nothing_running() {
    let ended = walk(WalkKind::Walk, WalkCase::Ended);
    let project = answered(nothing_in_flight(), vec![ended]);
    assert_eq!(words_of(&running_lines(&project)), [words::NOTHING_RUNNING]);
}

#[test]
fn a_reading_not_offered_says_so_and_never_says_nothing_is_running() {
    let none = project_screen(&project(), Offers::default());
    let running = &none.parts[1].lines;
    assert_eq!(
        words_of(running),
        [words::CHANGE_CANNOT_BE_SHOWN, words::WALKS_CANNOT_BE_SHOWN]
    );

    let mut unusable = project();
    unusable.change_step.unusable = true;
    unusable.walk_states.unusable = true;
    let lines = running_lines(&unusable);
    assert_eq!(
        words_of(&lines),
        [words::CHANGE_CANNOT_BE_SHOWN, words::WALKS_CANNOT_BE_SHOWN]
    );
}

#[test]
fn a_lost_server_keeps_the_state_it_last_read_marked_old() {
    // CP-89 and CP-91: while the server is lost nothing is offered, and the state keeps its
    // words, marked old.
    let mut lost = running_walk();
    lost.walk_states.old = true;
    lost.lost_since = Some(at(30, "14:09"));
    lost.walks_listed_at_loss = true;
    let screen = project_screen(&lost, Offers::default());
    assert_eq!(screen.state, words::STATE_WALK_RUNNING);
    assert_eq!(screen.old.as_deref(), Some(words::OLD));
}

#[test]
fn a_reading_no_longer_offered_shows_nothing_it_held_and_says_it_cannot_be_shown_yet() {
    // CP-73: "A reading the server does not offer leaves each part that needs it saying it
    // cannot be shown yet, and nothing stands in for it." The server is connected, not lost.
    let running = change(
        ChangeStatus::Running,
        Some("2026-12-09_a"),
        &[("plan", "r1")],
    );
    let project = answered(running, vec![walk(WalkKind::Walk, WalkCase::Running)]);
    let journey_only = Offers {
        journey: true,
        change_step: false,
        walk_states: false,
    };
    let screen = project_screen(&project, journey_only);
    let lines = &screen.parts[1].lines;
    assert_eq!(
        words_of(lines),
        [words::CHANGE_CANNOT_BE_SHOWN, words::WALKS_CANNOT_BE_SHOWN]
    );
    assert_eq!(screen.state, words::STATE_CANNOT_BE_SHOWN);
}

#[test]
fn while_lost_every_line_drawn_from_a_held_reading_carries_its_old_mark() {
    // CP-91: "Every part keeps its last reading, marked "old" in words with the time it was
    // read." The lines that say what a reading found absent are drawn from that reading too.
    let mut project = answered(nothing_in_flight(), vec![]);
    project.change_step.read_at = Some(at(10, "14:05"));
    project.walk_states.read_at = Some(at(12, "14:07"));
    project.journey = held(journey_of(0), 11, "14:06");
    for old in [
        &mut project.journey.old,
        &mut project.change_step.old,
        &mut project.walk_states.old,
    ] {
        *old = true;
    }
    project.lost_since = Some(at(30, "14:09"));
    let screen = project_screen(&project, Offers::default());
    let mark = |clock: &str| {
        Some(words::fill(
            words::OLD_READ_AT,
            &[(words::TIME_READ, clock)],
        ))
    };

    let running = &screen.parts[1].lines;
    assert_eq!(words_of(running), [words::NOTHING_RUNNING]);
    assert_eq!(
        running[0].old,
        mark("14:05"),
        "the older of the two readings it draws on"
    );

    let stands = &screen.parts[2].lines;
    let marks: Vec<(&str, Option<String>)> = stands
        .iter()
        .map(|line| (line.text.as_str(), line.old.clone()))
        .collect();
    assert_eq!(
        marks,
        [
            (words::NO_STATION_OPEN, mark("14:06")),
            (words::NO_SEED_PICKED, mark("14:06")),
            (words::FINISH_LINE_CANNOT_BE_SHOWN, None),
        ]
    );
}

#[test]
fn a_walk_that_reads_as_running_shows_as_running_with_no_launch_check() {
    let step = WalkStep {
        step: Some("audit".into()),
        ..WalkStep::default()
    };
    let project = answered(
        nothing_in_flight(),
        vec![step_walk(WalkKind::Walk, vec![step])],
    );
    let lines = running_lines(&project);
    assert_eq!(words_of(&lines), [words::WALK_RUNNING]);
    assert_eq!(words_of(&lines[0].lines), ["Step: audit"]);
}

/// A project that took each change-step answer in turn, with the walks answered as none.
fn fed(answers: Vec<ChangeStep>) -> OpenProject {
    let mut project = project();
    project.walk_states = held(walks(vec![]), 10, "14:05");
    for (index, value) in answers.into_iter().enumerate() {
        let answer = Answer::Read {
            generation: Generation(1),
            value,
        };
        let arrival = Arrival {
            open_serial: 1,
            core_generation: Generation(1),
        };
        project.apply_change_step(&answer, arrival, &at(10 + index as u64, "14:05"));
    }
    project
}

fn running_change(steps: &[(&str, &str)]) -> ChangeStep {
    change(ChangeStatus::Running, Some("k"), steps)
}

fn done_state() -> Option<LineState> {
    Some(LineState {
        kind: LineStateKind::Done,
        text: words::STEP_DONE.into(),
    })
}

#[test]
fn plan_then_review_lists_a_done_step_line_with_its_state_and_a_running_step_line_with_none() {
    let project = fed(vec![
        running_change(&[("plan", "run-1")]),
        running_change(&[("review", "run-2")]),
    ]);

    let steps = &running_lines(&project)[0].lines;

    assert_eq!(words_of(steps), ["Step: plan", "Step: review"]);
    assert_eq!(
        steps
            .iter()
            .map(|line| line.key.as_str())
            .collect::<Vec<_>>(),
        ["step-0", "step-1"]
    );
    assert_eq!(steps[0].state, done_state());
    assert_eq!(steps[1].state, None);
    assert_eq!(words_of(&steps[0].lines), [words::STEP_PLACE]);
}

#[test]
fn parallel_runs_of_a_done_step_are_one_line_with_no_identified_as_line() {
    let project = fed(vec![
        running_change(&[("plan", "run-1"), ("plan", "run-2")]),
        running_change(&[("review", "run-3")]),
    ]);

    let steps = &running_lines(&project)[0].lines;

    assert_eq!(words_of(steps), ["Step: plan", "Step: review"]);
    assert_eq!(steps[0].state, done_state());
    assert_eq!(words_of(&steps[0].lines), [words::STEP_PLACE]);
}

#[test]
fn the_place_line_stands_under_every_step_line_done_or_running() {
    let project = fed(vec![
        running_change(&[("plan", "run-1")]),
        running_change(&[("review", "run-2"), ("review", "run-3")]),
    ]);

    let steps = &running_lines(&project)[0].lines;

    assert_eq!(steps.len(), 3);
    for step in steps {
        assert_eq!(
            step.lines.last().map(|line| line.text.as_str()),
            Some(words::STEP_PLACE)
        );
    }
}

#[test]
fn the_change_step_group_lists_the_held_back_keys_for_a_nameless_held_answer_and_none_for_the_kept_change()
 {
    let mut project = fed(vec![
        running_change(&[("plan", "run-1")]),
        running_change(&[("review", "run-2")]),
    ]);
    let held_back = |project: &OpenProject| {
        screen_of(project)
            .answered
            .into_iter()
            .find(|group| group.source == Source::ChangeStep)
            .expect("the change step answered")
            .held_back
    };
    assert_eq!(held_back(&project), Vec::<String>::new());

    project.change_step = held(
        change(ChangeStatus::Running, None, &[("close", "run-4")]),
        10,
        "14:05",
    );
    assert_eq!(held_back(&project), ["step-0"]);
}

#[test]
fn a_done_lines_words_are_the_step_words_and_its_state_is_exactly_the_done_word() {
    let project = fed(vec![
        running_change(&[("plan", "run-1")]),
        running_change(&[("review", "run-2")]),
    ]);

    let done = &running_lines(&project)[0].lines[0];

    assert_eq!(done.text, "Step: plan");
    let state = done.state.as_ref().expect("the step is done");
    assert_eq!(state.text, words::STEP_DONE);
    assert_eq!(state.text, "done");
    for word in ["passed", "approved", "succeeded", "merged", "ended"] {
        assert!(
            !done.text.contains(word) && !state.text.contains(word),
            "{word}"
        );
    }
}

#[test]
fn running_now_lists_the_steps_the_scene_draws_in_the_same_order() {
    let mut project = fed(vec![
        running_change(&[("plan", "run-1"), ("review", "run-2")]),
        running_change(&[("plan", "run-1")]),
        running_change(&[("close", "run-3"), ("close", "run-4")]),
    ]);
    project.journey = held(journey_of(0), 10, "14:05");

    let lines = &running_lines(&project)[0].lines;
    let from_lines: Vec<(String, &str, bool)> = lines
        .iter()
        .map(|line| {
            let suffix = line.key.strip_prefix("step-").expect("a step line");
            let name = line.text.strip_prefix("Step: ").expect("a step's words");
            (suffix.to_owned(), name, line.state.is_some())
        })
        .collect();
    let scene = crate::domain::scene::scene_of(&project, everything_offered());
    let from_stones: Vec<(String, &str, bool)> = scene
        .objects
        .iter()
        .filter(|object| object.kind == crate::domain::SceneKind::Stone)
        .map(|object| {
            let suffix = object.key.strip_prefix("stone-").expect("a stone's key");
            (suffix.to_owned(), object.name.as_str(), object.done)
        })
        .collect();

    assert_eq!(from_lines, from_stones);
    assert_eq!(
        from_lines,
        [
            ("0".to_owned(), "plan", true),
            ("1".to_owned(), "review", true),
            ("2".to_owned(), "close", false),
            ("2-1".to_owned(), "close", false),
        ]
    );
}

#[test]
fn a_nameless_held_answer_lists_only_its_own_steps_and_no_done_line() {
    let mut project = fed(vec![
        running_change(&[("plan", "run-1")]),
        running_change(&[("review", "run-2")]),
    ]);
    project.change_step = held(
        change(ChangeStatus::Running, None, &[("close", "run-4")]),
        10,
        "14:05",
    );

    let lines = running_lines(&project);

    assert_eq!(words_of(&lines), [words::CHANGE_IN_FLIGHT_NO_KEY]);
    let steps = &lines[0].lines;
    assert_eq!(words_of(steps), ["Step: close"]);
    assert_eq!(steps[0].key, "step-unnamed-0");
    assert_eq!(steps[0].state, None);
}

#[test]
fn a_lone_running_audit_names_its_run() {
    let project = answered(
        running_change(&[("audit", "audit-development-design")]),
        vec![],
    );
    let steps = &running_lines(&project)[0].lines;
    assert_eq!(words_of(steps), ["Step: audit"]);
    let run = words::fill(
        words::STEP_RUN,
        &[(words::RUN_NAME, "audit-development-design")],
    );
    assert_eq!(words_of(&steps[0].lines), [run.as_str(), words::STEP_PLACE]);
    assert_eq!(steps[0].lines[0].key, "run");
}

#[test]
fn a_lone_running_step_of_another_name_names_no_run() {
    let project = answered(running_change(&[("design", "run-1")]), vec![]);
    let steps = &running_lines(&project)[0].lines;
    assert_eq!(words_of(&steps[0].lines), [words::STEP_PLACE]);
}

#[test]
fn a_done_audit_names_no_run_and_says_done() {
    let project = fed(vec![
        running_change(&[("audit", "audit-development-design")]),
        running_change(&[("merge", "run-2")]),
    ]);
    let steps = &running_lines(&project)[0].lines;
    assert_eq!(words_of(steps), ["Step: audit", "Step: merge"]);
    assert_eq!(steps[0].state, done_state());
    assert_eq!(words_of(&steps[0].lines), [words::STEP_PLACE]);
}

/// The server's run is a required string, so a run given empty is the one run not given: the
/// stone then says "Audit", and the panel names no run, as the change text's "A running audit
/// alone, with no run given" says.
#[test]
fn a_lone_running_audit_with_an_empty_run_names_no_run() {
    let project = answered(running_change(&[("audit", "")]), vec![]);
    let steps = &running_lines(&project)[0].lines;
    assert_eq!(words_of(steps), ["Step: audit"]);
    assert_eq!(words_of(&steps[0].lines), [words::STEP_PLACE]);
}
