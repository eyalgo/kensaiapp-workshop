//! The tests of the change in flight where *Where the project stands* draws it: each answer of the
//! change-step reading, the lines under the change, and the step lines only a screen reader gets.

use super::*;
use crate::domain::project::Arrival;
use crate::domain::{
    ChangeMarks, Drawing, HeaderWords, LineState, LineStateKind, Marked, SceneKind, Source,
};
use crate::ports::{Answer, Generation, WalkStep};

fn in_flight(key: &str) -> String {
    words::fill(words::CHANGE_IN_FLIGHT, &[(words::CHANGE_KEY, key)])
}

fn role_and_time() -> String {
    format!(
        "{} {}",
        words::ROLE_CANNOT_BE_SHOWN,
        words::RUN_TIME_CANNOT_BE_SHOWN
    )
}

fn the_cannot_be_shown_lines(under_way: bool) -> Vec<String> {
    let run_time = if under_way {
        role_and_time()
    } else {
        words::RUN_TIME_CANNOT_BE_SHOWN.to_string()
    };
    vec![
        words::REQUEST_PATH_CANNOT_BE_SHOWN.to_string(),
        run_time,
        words::CHAIN_CANNOT_BE_SHOWN.to_string(),
    ]
}

fn texts_under(line: &Line, count: usize) -> Vec<String> {
    line.lines
        .iter()
        .take(count)
        .map(|line| line.text.clone())
        .collect()
}

#[test]
fn the_project_screen_has_four_parts_in_order_and_none_for_what_is_running() {
    let screen = screen_of(&answered(
        change(ChangeStatus::Running, Some("k"), &[("plan", "run-1")]),
        vec![walk(WalkKind::Walk, WalkCase::Running)],
    ));
    let keys: Vec<PartKey> = screen.parts.iter().map(|part| part.key).collect();
    assert_eq!(
        keys,
        [
            PartKey::Waits,
            PartKey::Stands,
            PartKey::Next,
            PartKey::Walked
        ]
    );
    let headings: Vec<&str> = screen
        .parts
        .iter()
        .map(|part| part.heading.as_str())
        .collect();
    assert_eq!(
        headings,
        [
            words::HEADING_WAITS,
            words::HEADING_STANDS,
            words::HEADING_NEXT,
            words::HEADING_WALKED
        ]
    );
}

#[test]
fn a_running_change_names_its_key_and_the_three_lines_that_cannot_be_shown_yet() {
    let project = answered(
        change(
            ChangeStatus::Running,
            Some("2026-12-09_x"),
            &[("specs", "r1")],
        ),
        vec![],
    );
    let line = change_line(&project);
    assert_eq!(line.text, in_flight("2026-12-09_x"));
    assert_eq!(texts_under(&line, 3), the_cannot_be_shown_lines(true));
    let dump = format!("{line:?}");
    for guess in ["Developer", "Architect", "Tech Lead", "QA", "Stop the walk"] {
        assert!(!dump.contains(guess), "{guess}");
    }
    assert!(line.lines[..3].iter().all(|line| line.path.is_none()));
}

#[test]
fn the_rest_of_the_chain_is_said_once_and_no_step_line_repeats_it() {
    let project = answered(
        change(
            ChangeStatus::Running,
            Some("k"),
            &[("plan", "r1"), ("build", "r2")],
        ),
        vec![],
    );
    let all = format!("{:?}", change_line(&project));
    assert_eq!(all.matches(words::CHAIN_CANNOT_BE_SHOWN).count(), 1);
}

#[test]
fn a_running_change_with_no_key_says_so_in_today_s_words_and_still_draws_its_lines() {
    let project = answered(
        change(ChangeStatus::Running, None, &[("specs", "run-1")]),
        vec![],
    );
    let line = change_line(&project);
    assert_eq!(line.text, words::CHANGE_IN_FLIGHT_NO_KEY);
    assert_eq!(texts_under(&line, 3), the_cannot_be_shown_lines(true));
    assert_eq!(
        words_of(
            &step_lines_of(&line)
                .into_iter()
                .cloned()
                .collect::<Vec<_>>()
        ),
        ["Step: specs"]
    );
}

#[test]
fn nothing_pending_with_a_change_says_no_step_is_under_way_and_asks_no_role() {
    let project = answered(change(ChangeStatus::NothingPending, Some("k"), &[]), vec![]);
    let line = change_line(&project);
    assert_eq!(line.text, in_flight("k"));
    let mut expected = vec![words::NO_STEP.to_string()];
    expected.extend(the_cannot_be_shown_lines(false));
    assert_eq!(texts_under(&line, 4), expected);
    assert!(!format!("{line:?}").contains(words::ROLE_CANNOT_BE_SHOWN));
}

#[test]
fn nothing_pending_with_no_change_says_so_and_how_long_the_run_has_gone_cannot_be_shown() {
    let project = answered(nothing_in_flight(), vec![]);
    let line = change_line(&project);
    assert_eq!(line.text, words::NO_CHANGE);
    assert_eq!(words_of(&line.lines), [words::RUN_TIME_CANNOT_BE_SHOWN]);
}

#[test]
fn an_ended_change_and_no_state_file_say_no_change_is_in_flight_and_nothing_under_it() {
    for status in [ChangeStatus::Ended, ChangeStatus::NoStateFile] {
        let project = answered(change(status, None, &[]), vec![]);
        let line = change_line(&project);
        assert_eq!(line.text, words::NO_CHANGE);
        assert!(line.lines.is_empty());
    }
}

#[test]
fn an_unreadable_change_state_and_a_not_a_change_walk_state_show_the_state_file_path() {
    for status in [ChangeStatus::Unreadable, ChangeStatus::NotAChangeWalk] {
        let project = answered(change(status, None, &[]), vec![]);
        let lines = change_place_lines(&project);
        assert_eq!(words_of(&lines), [words::CHANGE_STATE_FILE]);
        assert_eq!(lines[0].path.as_deref(), Some("/work/inst/change.json"));
    }
}

#[test]
fn a_reading_not_answered_yet_not_given_or_never_reached_says_so_in_today_s_words() {
    let lines = change_place_lines(&project());
    assert_eq!(words_of(&lines), [words::READING_JOURNEY]);

    let none = project_screen(&project(), Offers::default());
    assert_eq!(
        words_of(&all_part_lines(&none, PartKey::Stands)),
        [
            words::STANDS_CANNOT_BE_SHOWN,
            words::CHANGE_CANNOT_BE_SHOWN,
            words::FINISH_LINE_CANNOT_BE_SHOWN
        ]
    );

    let mut unusable = project();
    unusable.change_step.unusable = true;
    assert_eq!(
        words_of(&change_place_lines(&unusable)),
        [words::CHANGE_CANNOT_BE_SHOWN]
    );

    let mut lost = project();
    lost.lost_since = Some(at(30, "14:09"));
    assert_eq!(
        words_of(&change_place_lines(&lost)),
        [words::CHANGE_UNREACHABLE]
    );
}

#[test]
fn a_reading_no_longer_offered_shows_nothing_it_held_and_says_it_cannot_be_shown_yet() {
    let project = answered(
        change(ChangeStatus::Running, Some("k"), &[("plan", "r1")]),
        vec![],
    );
    let journey_only = Offers {
        journey: true,
        change_step: false,
        walk_states: false,
    };
    let screen = project_screen(&project, journey_only);
    let stands = all_part_lines(&screen, PartKey::Stands);
    assert!(
        stands
            .iter()
            .any(|line| line.text == words::CHANGE_CANNOT_BE_SHOWN)
    );
    assert!(!format!("{stands:?}").contains("Step: plan"));
}

#[test]
fn the_change_stands_after_the_open_station_and_before_the_seed_and_without_a_station_too() {
    let mut project = stands_and_walked_project();
    project.change_step = held(
        change(ChangeStatus::Running, Some("k"), &[("plan", "r1")]),
        10,
        "14:05",
    );
    let keys = keys_of(&all_stands_lines(&project))
        .into_iter()
        .map(str::to_string)
        .collect::<Vec<_>>();
    assert_eq!(keys, ["open-0", "change", "seed", "finish"]);

    let mut none_open = journey_with(vec![], SeedState::NotPicked);
    none_open.change_step = project.change_step.clone();
    let keys: Vec<String> = keys_of(&all_stands_lines(&none_open))
        .into_iter()
        .map(str::to_string)
        .collect();
    assert_eq!(keys, ["no-station", "change", "seed", "finish"]);
}

#[test]
fn the_change_stands_while_the_journey_reading_is_not_given_and_is_not_read_yet() {
    let mut project = project();
    project.change_step = held(
        change(ChangeStatus::Running, Some("k"), &[("plan", "r1")]),
        10,
        "14:05",
    );
    let screen = project_screen(&project, without_journey());
    let keys: Vec<String> = all_part_lines(&screen, PartKey::Stands)
        .iter()
        .map(|line| line.key.clone())
        .collect();
    assert_eq!(keys, ["journey-unavailable", "change", "finish"]);
    let unread = all_stands_lines(&project);
    assert_eq!(keys_of(&unread), ["change", "finish"]);
}

#[test]
fn no_walk_gets_a_line_of_its_own_and_the_header_still_follows_the_walks_reading() {
    let walks_running = vec![
        step_walk(WalkKind::Change, vec![]),
        step_walk(
            WalkKind::BuildIdea,
            vec![WalkStep {
                row: Some("3".into()),
                ..WalkStep::default()
            }],
        ),
        step_walk(
            WalkKind::ProductDocs,
            vec![WalkStep {
                document: Some("SRS".into()),
                ..WalkStep::default()
            }],
        ),
        step_walk(WalkKind::Walk, vec![]),
    ];
    let project = answered(nothing_in_flight(), walks_running);
    let screen = screen_of(&project);
    let everything = format!("{:?}", screen.parts);
    for word in [
        "Owed move",
        "Document: SRS",
        "Nothing is running",
        "walk.json",
    ] {
        assert!(!everything.contains(word), "{word}");
    }
    assert_eq!(screen.state, words::STATE_WALK_RUNNING);
    assert_eq!(
        all_part_lines(&screen, PartKey::Stands).len(),
        2,
        "the change and the finish line only"
    );
}

#[test]
fn a_walk_that_is_not_the_changes_own_leaves_the_change_place_as_it_was() {
    let bare = answered(nothing_in_flight(), vec![]);
    let with_walk = answered(
        nothing_in_flight(),
        vec![step_walk(WalkKind::BuildIdea, vec![])],
    );
    assert_eq!(all_stands_lines(&bare), all_stands_lines(&with_walk));
}

fn plain_state(kind: LineStateKind, text: &str) -> Option<LineState> {
    Some(LineState {
        kind,
        text: text.into(),
    })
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

#[test]
fn every_step_line_is_for_a_screen_reader_only_and_names_its_state() {
    let project = fed(vec![
        running_change(&[("plan", "run-1")]),
        running_change(&[("review", "run-2")]),
    ]);
    let line = change_line(&project);
    let steps = step_lines_of(&line);
    assert_eq!(
        steps
            .iter()
            .map(|step| step.text.as_str())
            .collect::<Vec<_>>(),
        ["Step: plan", "Step: review"]
    );
    assert_eq!(
        keys_of(&steps.iter().copied().cloned().collect::<Vec<_>>()),
        ["step-0", "step-1"]
    );
    assert!(steps.iter().all(|step| step.unseen));
    assert_eq!(steps[0].state, plain_state(LineStateKind::Done, "done"));
    assert_eq!(
        steps[1].state,
        plain_state(LineStateKind::Running, "running")
    );
    assert!(!line.unseen, "the change's own line is drawn");
}

#[test]
fn a_running_step_with_several_runs_names_each_run_and_the_run_lines_are_unseen_too() {
    let project = answered(
        running_change(&[
            ("audit", "audit-a"),
            ("audit", "audit-b"),
            ("merge", "audit-c"),
        ]),
        vec![],
    );
    let line = change_line(&project);
    let steps = step_lines_of(&line);
    for (step, name) in [(steps[0], "audit-a"), (steps[1], "audit-b")] {
        let run = &step.lines[0];
        let expected = words::fill(words::STEP_RUN, &[(words::RUN_NAME, name)]);
        assert_eq!(run.text, expected);
        assert!(run.unseen);
        assert_eq!(step.lines.len(), 1);
    }
    assert!(steps[2].lines.is_empty(), "a name alone needs no run");
}

#[test]
fn five_audits_running_at_once_give_a_screen_reader_five_steps_each_with_its_run() {
    let audits: Vec<(&str, &str)> = ["a", "b", "c", "d", "e"]
        .iter()
        .map(|run| ("audit", *run))
        .collect();
    let project = answered(running_change(&audits), vec![]);
    let line = change_line(&project);
    let steps = step_lines_of(&line);
    assert_eq!(steps.len(), 5);
    for (step, run) in steps.iter().zip(["a", "b", "c", "d", "e"]) {
        assert_eq!(step.text, "Step: audit");
        assert_eq!(step.state, plain_state(LineStateKind::Running, "running"));
        let expected = words::fill(words::STEP_RUN, &[(words::RUN_NAME, run)]);
        assert_eq!(words_of(&step.lines), [expected.as_str()]);
        assert!(step.unseen && step.lines.iter().all(|run| run.unseen));
    }
}

#[test]
fn a_run_name_that_itself_holds_run_is_shown_as_given() {
    let project = answered(
        running_change(&[("plan", "run-1"), ("plan", "run-2")]),
        vec![],
    );
    let line = change_line(&project);
    for (step, name) in step_lines_of(&line).into_iter().zip(["run-1", "run-2"]) {
        assert!(step.lines[0].text.contains(name));
        let own = own_words_of_the_run_line(&step.lines[0].text, name);
        assert!(holds_no_form_of_run(&own), "the line's own words: {own}");
    }
}

#[test]
fn parallel_runs_of_a_done_step_are_one_line_with_no_identified_as_line() {
    let project = fed(vec![
        running_change(&[("plan", "run-1"), ("plan", "run-2")]),
        running_change(&[("review", "run-3")]),
    ]);
    let line = change_line(&project);
    let steps = step_lines_of(&line);
    assert_eq!(steps.len(), 2);
    assert_eq!(steps[0].state, plain_state(LineStateKind::Done, "done"));
    assert!(steps[0].lines.is_empty());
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
    let line = change_line(&project);
    let done = step_lines_of(&line)[0];
    assert_eq!(done.text, "Step: plan");
    let state = done.state.as_ref().expect("the step is done");
    assert_eq!(state.text, "done");
    for word in ["passed", "approved", "succeeded", "merged", "ended"] {
        assert!(
            !done.text.contains(word) && !state.text.contains(word),
            "{word}"
        );
    }
}

#[test]
fn the_step_lines_are_the_stones_in_the_same_order() {
    let mut project = fed(vec![
        running_change(&[("plan", "run-1"), ("review", "run-2")]),
        running_change(&[("plan", "run-1")]),
        running_change(&[("close", "run-3"), ("close", "run-4")]),
    ]);
    project.journey = held(journey_of(0), 10, "14:05");

    let line = change_line(&project);
    let from_lines: Vec<(String, &str, bool)> = step_lines_of(&line)
        .into_iter()
        .map(|line| {
            let suffix = line.key.strip_prefix("step-").expect("a step line");
            let name = line.text.strip_prefix("Step: ").expect("a step's words");
            let done = line
                .state
                .as_ref()
                .is_some_and(|s| s.kind == LineStateKind::Done);
            (suffix.to_owned(), name, done)
        })
        .collect();
    let scene = crate::domain::scene::scene_of(&project, everything_offered());
    let from_stones: Vec<(String, &str, bool)> = scene
        .objects
        .iter()
        .filter(|object| object.kind == SceneKind::Stone)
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
    let line = change_line(&project);
    assert_eq!(line.text, words::CHANGE_IN_FLIGHT_NO_KEY);
    let steps = step_lines_of(&line);
    assert_eq!(steps.len(), 1);
    assert_eq!(steps[0].text, "Step: close");
    assert_eq!(steps[0].key, "step-unnamed-0");
}

#[test]
fn a_lone_running_audit_names_its_run_and_a_done_one_or_one_with_none_given_names_none() {
    let project = answered(running_change(&[("audit", "audit-x")]), vec![]);
    let line = change_line(&project);
    let run = words::fill(words::STEP_RUN, &[(words::RUN_NAME, "audit-x")]);
    assert_eq!(words_of(&step_lines_of(&line)[0].lines), [run.as_str()]);
    assert_eq!(step_lines_of(&line)[0].lines[0].key, "run");

    let empty = answered(running_change(&[("audit", "")]), vec![]);
    assert!(step_lines_of(&change_line(&empty))[0].lines.is_empty());

    let other = answered(running_change(&[("design", "run-1")]), vec![]);
    assert!(step_lines_of(&change_line(&other))[0].lines.is_empty());

    let done = fed(vec![
        running_change(&[("audit", "audit-x")]),
        running_change(&[("merge", "run-2")]),
    ]);
    let line = change_line(&done);
    assert!(step_lines_of(&line)[0].lines.is_empty());
    assert_eq!(
        step_lines_of(&line)[0].state,
        plain_state(LineStateKind::Done, "done")
    );
}

#[test]
fn a_change_key_step_name_or_run_that_holds_markup_is_carried_as_the_plain_text_given() {
    let project = answered(
        change(
            ChangeStatus::Running,
            Some("<img src=x onerror=alert(1)>"),
            &[
                ("<b>plan</b> {age}", "<i>run</i>"),
                ("<b>plan</b> {age}", "r2"),
            ],
        ),
        vec![],
    );
    let line = change_line(&project);
    assert_eq!(line.text, in_flight("<img src=x onerror=alert(1)>"));
    let steps = step_lines_of(&line);
    assert_eq!(steps[0].text, "Step: <b>plan</b> {age}");
    assert!(steps[0].lines[0].text.contains("<i>run</i>"));
}

/// One drawing of the project's screen through the mark ledger, at `seconds`.
fn marked(ledger: &ChangeMarks, project: &OpenProject, seconds: u64) -> Marked {
    let screen = screen_of(project);
    let now = at(seconds, "14:05");
    ledger.mark(Drawing {
        instance: std::path::Path::new("/work/inst"),
        project: "tracker18",
        now: Some(&now),
        lost: false,
        parts: screen.parts,
        answered: screen.answered,
        state: HeaderWords::Unread,
        walks_change: None,
    })
}

/// The marks on the lines under the change that say what cannot be shown yet, by their words.
fn cannot_be_shown_marks(marked: &Marked) -> Vec<(String, Option<String>)> {
    let said = [
        words::REQUEST_PATH_CANNOT_BE_SHOWN.to_string(),
        role_and_time(),
        words::RUN_TIME_CANNOT_BE_SHOWN.to_string(),
        words::CHAIN_CANNOT_BE_SHOWN.to_string(),
    ];
    let stands = marked
        .parts
        .iter()
        .find(|part| part.key == PartKey::Stands)
        .expect("the part is drawn");
    let change = stands
        .lines
        .iter()
        .find(|line| line.key == "change")
        .expect("the change's line is drawn");
    change
        .lines
        .iter()
        .filter(|line| said.contains(&line.text))
        .map(|line| {
            (
                line.text.clone(),
                line.mark.as_ref().map(|mark| mark.text.clone()),
            )
        })
        .collect()
}

/// Request item 5: a step's change is told by the one word beside the change's name, and a step
/// that leaves with nothing in its place by the removal line. The lines the project screen draws
/// under the change say what no reading gives, so their coming, their rewording and their going
/// carry no mark (CONTENT.md, § Item updates: "An unchanged reading must not be described as a fresh
/// update").
#[test]
fn the_lines_saying_what_cannot_be_shown_yet_take_no_mark_as_a_change_comes_rests_and_steps_again()
{
    let mut project = project();
    project.walk_states = held(walks(vec![]), 10, "14:05");
    let mut ledger = ChangeMarks::default();
    let answers = [
        nothing_in_flight(),
        running_change(&[("plan", "run-1")]),
        change(ChangeStatus::NothingPending, Some("k"), &[]),
        running_change(&[("plan", "run-1")]),
    ];
    let mut drawn = Vec::new();
    for (index, value) in answers.into_iter().enumerate() {
        let seconds = 10 * (index as u64 + 1);
        let answer = Answer::Read {
            generation: Generation(1),
            value,
        };
        let arrival = Arrival {
            open_serial: 1,
            core_generation: Generation(1),
        };
        project.apply_change_step(&answer, arrival, &at(seconds, "14:05"));
        let marks = marked(&ledger, &project, seconds);
        ledger = marks.after.clone();
        drawn.push(marks);
    }

    let [_, came, rested, stepped] = &drawn[..] else {
        panic!("four drawings");
    };
    for (drawing, count) in [(came, 3), (rested, 3), (stepped, 3)] {
        let lines = cannot_be_shown_marks(drawing);
        assert_eq!(lines.len(), count, "{lines:?}");
        assert!(lines.iter().all(|(_, mark)| mark.is_none()), "{lines:?}");
    }
    assert!(
        mark_of_change(came).is_some(),
        "the change's name is marked"
    );
    assert_eq!(
        mark_of_change(stepped).as_deref(),
        Some("plan running · just now")
    );
}

fn mark_of_change(marked: &Marked) -> Option<String> {
    marked
        .parts
        .iter()
        .flat_map(|part| &part.lines)
        .find(|line| line.key == "change")
        .and_then(|line| line.mark.as_ref().map(|mark| mark.text.clone()))
}
