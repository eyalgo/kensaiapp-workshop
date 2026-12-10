use std::path::PathBuf;
use std::time::Duration;

use super::{ProjectScreen, project_screen};
use crate::domain::project::{Held, OpenProject};
use crate::domain::words;
use crate::domain::{
    ChangeStatus, ChangeStep, Journey, JourneyChange, Line, Offers, OpenStation, PartKey,
    SeedState, SeedStation, StepRun, Walk, WalkCase, WalkKind, WalkStates, WalkStep,
};
use crate::ports::Moment;

fn at(seconds: u64, clock: &str) -> Moment {
    Moment {
        since_start: Duration::from_secs(seconds),
        clock_time: clock.into(),
    }
}

fn held<T>(value: T, seconds: u64, clock: &str) -> Held<T> {
    Held {
        value: Some(value),
        read_at: Some(at(seconds, clock)),
        old: false,
        generation: Some(crate::domain::Generation(1)),
        unusable: false,
    }
}

fn project() -> OpenProject {
    OpenProject::new(1, PathBuf::from("/work/inst"), "tracker18".into())
}

fn everything_offered() -> Offers {
    Offers {
        journey: true,
        change_step: true,
        walk_states: true,
    }
}

fn journey_of(trail_entries: usize) -> Journey {
    Journey {
        seed: SeedState::NotPicked,
        trail_entries,
        open_stations: vec![],
    }
}

fn walk(kind: WalkKind, case: WalkCase) -> Walk {
    Walk {
        kind,
        state_file: "/work/inst/state.json".into(),
        case,
        steps: vec![],
    }
}

fn walks(list: Vec<Walk>) -> WalkStates {
    WalkStates { walks: list }
}

fn running_walk() -> OpenProject {
    let mut project = project();
    project.walk_states = held(
        walks(vec![walk(WalkKind::Walk, WalkCase::Running)]),
        10,
        "14:05",
    );
    project
}

fn screen_of(project: &OpenProject) -> ProjectScreen {
    project_screen(project, everything_offered())
}

fn texts(screen: &ProjectScreen, key: PartKey) -> Vec<String> {
    screen
        .parts
        .iter()
        .find(|part| part.key == key)
        .expect("every part is there")
        .lines
        .iter()
        .map(|line| line.text.clone())
        .collect()
}

#[test]
fn the_state_reads_walk_running_when_any_walk_is_running() {
    let mut project = project();
    project.walk_states = held(
        walks(vec![
            walk(WalkKind::Change, WalkCase::Ended),
            walk(WalkKind::BuildIdea, WalkCase::Running),
        ]),
        10,
        "14:05",
    );
    assert_eq!(screen_of(&project).state, words::STATE_WALK_RUNNING);
}

#[test]
fn the_state_cannot_be_shown_before_an_answer_while_not_offered_and_when_no_walk_runs() {
    let before_an_answer = screen_of(&project());
    assert_eq!(before_an_answer.state, words::STATE_CANNOT_BE_SHOWN);

    // CP-88: "That includes ... the time while the server does not offer it". A connected
    // server that stops offering `read_walk_states` leaves nothing standing in for it (CP-73).
    let not_offered = project_screen(&running_walk(), Offers::default());
    assert_eq!(not_offered.state, words::STATE_CANNOT_BE_SHOWN);
    assert_eq!(not_offered.old, None);
    let never = project_screen(&project(), Offers::default());
    assert_eq!(never.state, words::STATE_CANNOT_BE_SHOWN);

    let mut none_running = project();
    none_running.walk_states = held(
        walks(vec![walk(WalkKind::Walk, WalkCase::Ended)]),
        10,
        "14:05",
    );
    assert_eq!(screen_of(&none_running).state, words::STATE_CANNOT_BE_SHOWN);
}

#[test]
fn the_state_never_reads_resting() {
    let mut states = vec![
        screen_of(&project()),
        screen_of(&running_walk()),
        project_screen(&project(), Offers::default()),
    ];
    let mut lost = running_walk();
    lost.walk_states.old = true;
    states.push(screen_of(&lost));
    for screen in states {
        for banned in [
            "Resting",
            "waiting on you",
            "No journey yet",
            "Not read yet",
        ] {
            assert!(!screen.state.contains(banned), "{}", screen.state);
            assert!(!screen.title.contains(banned), "{}", screen.title);
        }
    }
}

#[test]
fn the_old_mark_shows_beside_the_state_while_the_reading_is_old() {
    let mut project = running_walk();
    assert_eq!(screen_of(&project).old, None);
    project.walk_states.old = true;
    let screen = screen_of(&project);
    assert_eq!(
        screen.state,
        words::STATE_WALK_RUNNING,
        "the state keeps its words"
    );
    assert_eq!(screen.old.as_deref(), Some(words::OLD));
}

#[test]
fn the_title_names_the_project_the_state_and_the_old_mark() {
    let fill = |template: &str| words::fill(template, &[(words::PROJECT_NAME, "tracker18")]);
    let mut running = running_walk();
    assert_eq!(
        screen_of(&running).title,
        fill(words::TITLE_PROJECT_WALK_RUNNING)
    );
    running.walk_states.old = true;
    assert_eq!(
        screen_of(&running).title,
        fill(words::TITLE_PROJECT_WALK_RUNNING_OLD)
    );

    let mut other = project();
    assert_eq!(
        screen_of(&other).title,
        fill(words::TITLE_PROJECT_CANNOT_BE_SHOWN)
    );
    other.walk_states = held(walks(vec![]), 10, "14:05");
    other.walk_states.old = true;
    assert_eq!(
        screen_of(&other).title,
        fill(words::TITLE_PROJECT_CANNOT_BE_SHOWN_OLD)
    );
}

#[test]
fn waits_leads_with_the_fixed_words_above_four_lines_and_no_count() {
    let lines = texts(&screen_of(&project()), PartKey::Waits);
    assert_eq!(
        lines,
        vec![
            words::WAITS_LEAD,
            words::WAITS_STOPPED,
            words::WAITS_GONE,
            words::WAITS_CHOICES,
            words::WAITS_DOCUMENTS,
        ]
    );
    assert!(
        lines
            .iter()
            .all(|text| !text.chars().any(|c| c.is_ascii_digit()))
    );
}

#[test]
fn next_says_the_unpicked_seeds_cannot_be_shown_yet_and_never_that_there_are_none() {
    let lines = texts(&screen_of(&project()), PartKey::Next);
    assert_eq!(lines, vec![words::NEXT_CANNOT_BE_SHOWN]);
    assert!(!lines[0].contains("No seed") && !lines[0].contains("none"));
}

#[test]
fn walked_shows_seventy_nine_stations_with_the_two_lines() {
    let mut project = project();
    project.journey = held(journey_of(79), 10, "14:05");
    assert_eq!(
        texts(&screen_of(&project), PartKey::Walked),
        vec![
            "79 stations",
            words::WALKED_SEEDS_CANNOT_BE_SHOWN,
            words::WALKED_CHANGES_CANNOT_BE_SHOWN,
        ]
    );
    project.journey = held(journey_of(1), 10, "14:05");
    assert_eq!(texts(&screen_of(&project), PartKey::Walked)[0], "1 station");
}

#[test]
fn walked_shows_zero_stations_with_the_two_lines_and_never_nothing_walked_yet() {
    let mut project = project();
    project.journey = held(journey_of(0), 10, "14:05");
    let lines = texts(&screen_of(&project), PartKey::Walked);
    assert_eq!(
        lines,
        vec![
            "0 stations",
            words::WALKED_SEEDS_CANNOT_BE_SHOWN,
            words::WALKED_CHANGES_CANNOT_BE_SHOWN,
        ]
    );
    assert!(
        lines
            .iter()
            .all(|text| !text.contains("Nothing has been walked"))
    );
}

#[test]
fn a_lost_server_shows_the_lost_line_with_the_last_read_time() {
    let mut project = project();
    project.journey = held(journey_of(3), 10, "14:05");
    project.change_step = held(
        ChangeStep {
            state_file: "s".into(),
            status: ChangeStatus::NothingPending,
            change: None,
            steps: vec![],
        },
        20,
        "14:07",
    );
    assert_eq!(screen_of(&project).lost, None);

    project.journey.old = true;
    project.change_step.old = true;
    project.lost_since = Some(at(30, "14:09"));
    let expected = words::fill(words::LOST_LINE, &[(words::TIME_READ, "14:07")]);
    assert_eq!(screen_of(&project).lost, Some(expected));
}

#[test]
fn a_part_never_read_says_the_server_cannot_be_reached() {
    let mut project = project();
    project.journey = held(journey_of(3), 10, "14:05");
    project.journey.old = true;
    project.lost_since = Some(at(30, "14:09"));
    let lines = texts(&screen_of(&project), PartKey::Running);
    assert_eq!(
        lines,
        vec![
            words::CHANGE_UNREACHABLE.to_string(),
            words::WALKS_UNREACHABLE.to_string(),
        ]
    );
}

#[test]
fn a_recovered_server_shows_reading_again_and_no_lost_line() {
    let mut project = running_walk();
    project.reading_again_until = Some(Duration::from_secs(15));
    let screen = screen_of(&project);
    assert_eq!(screen.reading_again.as_deref(), Some(words::READING_AGAIN));
    assert_eq!(screen.lost, None);
}

#[test]
fn five_parts_come_in_the_fixed_order_and_none_is_hidden() {
    let keys: Vec<PartKey> = screen_of(&project())
        .parts
        .iter()
        .map(|part| part.key)
        .collect();
    assert_eq!(
        keys,
        [
            PartKey::Waits,
            PartKey::Running,
            PartKey::Stands,
            PartKey::Next,
            PartKey::Walked
        ]
    );
    let screen = screen_of(&project());
    let headings: Vec<&str> = screen
        .parts
        .iter()
        .map(|part| part.heading.as_str())
        .collect();
    assert_eq!(
        headings,
        [
            words::HEADING_WAITS,
            words::HEADING_RUNNING,
            words::HEADING_STANDS,
            words::HEADING_NEXT,
            words::HEADING_WALKED
        ]
    );
}

fn change(status: ChangeStatus, key: Option<&str>, steps: &[(&str, &str)]) -> ChangeStep {
    ChangeStep {
        state_file: "/work/inst/change.json".into(),
        status,
        change: key.map(str::to_string),
        steps: steps
            .iter()
            .map(|(step, run)| StepRun {
                step: (*step).into(),
                run: (*run).into(),
            })
            .collect(),
    }
}

/// A project whose two readings have both answered.
fn answered(change_step: ChangeStep, walk_list: Vec<Walk>) -> OpenProject {
    let mut project = project();
    project.change_step = held(change_step, 10, "14:05");
    project.walk_states = held(walks(walk_list), 10, "14:05");
    project
}

fn nothing_in_flight() -> ChangeStep {
    change(ChangeStatus::NothingPending, None, &[])
}

fn running_lines(project: &OpenProject) -> Vec<Line> {
    screen_of(project)
        .parts
        .into_iter()
        .find(|part| part.key == PartKey::Running)
        .expect("the running part is always there")
        .lines
}

fn words_of(lines: &[Line]) -> Vec<&str> {
    lines.iter().map(|line| line.text.as_str()).collect()
}

fn step_walk(kind: WalkKind, steps: Vec<WalkStep>) -> Walk {
    Walk {
        kind,
        state_file: "/work/inst/walk.json".into(),
        case: WalkCase::Running,
        steps,
    }
}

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

/// What a run line says once the run name the server gave is taken out.
fn own_words_of_the_run_line(text: &str, run_name: &str) -> String {
    text.replace(run_name, "")
}

fn holds_no_form_of_run(own_words: &str) -> bool {
    let lower = own_words.to_lowercase();
    !lower.contains("run") && !lower.contains("ran")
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

fn station(name: &str, path: &str, reached_when: Option<&str>) -> OpenStation {
    OpenStation {
        name: name.into(),
        path: path.into(),
        reached_when: reached_when.map(str::to_string),
    }
}

fn seed_station(name: &str, ticked: bool, path: &str) -> SeedStation {
    SeedStation {
        name: name.into(),
        ticked,
        path: path.into(),
    }
}

fn journey_with(open: Vec<OpenStation>, seed: SeedState) -> OpenProject {
    let mut project = project();
    project.journey = held(
        Journey {
            seed,
            trail_entries: 0,
            open_stations: open,
        },
        10,
        "14:05",
    );
    project
}

fn picked(path: Option<&str>, stations: Vec<SeedStation>) -> SeedState {
    SeedState::Picked {
        path: path.map(str::to_string),
        stations,
    }
}

fn stands_lines(project: &OpenProject) -> Vec<Line> {
    screen_of(project)
        .parts
        .into_iter()
        .find(|part| part.key == PartKey::Stands)
        .expect("the stands part is always there")
        .lines
}

const SEED: &str = "/work/inst/journeys/tracker18/seed-a.md";

#[test]
fn an_open_station_shows_its_name_its_path_and_its_reached_when_as_given() {
    let reached = "When <b>done</b> & more\n  lines";
    let project = journey_with(
        vec![station("specs", "/p/specs.md", Some(reached))],
        SeedState::NotPicked,
    );
    let lines = stands_lines(&project);
    assert_eq!(lines[0].text, "Open station: specs");
    assert_eq!(lines[0].path.as_deref(), Some("/p/specs.md"));
    assert_eq!(
        words_of(&lines[0].lines),
        [format!("Reached when: {reached}")]
    );
}

#[test]
fn an_open_station_with_a_null_reached_when_says_it_has_none() {
    let project = journey_with(
        vec![station("specs", "/p/specs.md", None)],
        SeedState::NotPicked,
    );
    let lines = stands_lines(&project);
    assert_eq!(words_of(&lines[0].lines), [words::NO_REACHED_WHEN]);
}

#[test]
fn a_picked_seed_with_five_stations_two_ticked_the_third_open_shows_two_of_five_and_marks_the_third_open()
 {
    let stations = vec![
        seed_station("one", true, "/p/one.md"),
        seed_station("two", true, "/p/two.md"),
        seed_station("three", false, "/p/three.md"),
        seed_station("four", false, "/p/four.md"),
        seed_station("five", false, "/p/five.md"),
    ];
    let project = journey_with(
        vec![station("three", "/p/three.md", None)],
        picked(Some(SEED), stations),
    );
    let lines = stands_lines(&project);
    let seed = lines
        .iter()
        .find(|line| line.key == "seed")
        .expect("the seed line");
    assert_eq!(
        words_of(&seed.lines),
        [
            "one · ticked",
            "two · ticked",
            "three · open · not ticked",
            "four · not ticked",
            "five · not ticked",
            "2 of 5 stations ticked",
        ]
    );
}

#[test]
fn a_seed_is_named_by_the_last_part_of_its_path() {
    let project = journey_with(vec![], picked(Some(SEED), vec![]));
    let lines = stands_lines(&project);
    let seed = lines
        .iter()
        .find(|line| line.key == "seed")
        .expect("the seed line");
    assert_eq!(seed.text, "Picked seed: seed-a.md");
}

#[test]
fn a_seed_station_whose_path_matches_no_open_station_is_not_marked() {
    let project = journey_with(
        vec![station("other", "/p/other.md", None)],
        picked(Some(SEED), vec![seed_station("one", false, "/p/one.md")]),
    );
    let lines = stands_lines(&project);
    let seed = lines
        .iter()
        .find(|line| line.key == "seed")
        .expect("the seed line");
    assert_eq!(seed.lines[0].text, "one · not ticked");
}

#[test]
fn a_picked_seed_with_a_null_path_says_its_name_cannot_be_shown_and_lists_its_stations() {
    let project = journey_with(
        vec![],
        picked(None, vec![seed_station("one", true, "/p/one.md")]),
    );
    let lines = stands_lines(&project);
    let seed = lines
        .iter()
        .find(|line| line.key == "seed")
        .expect("the seed line");
    assert_eq!(seed.text, words::SEED_NO_NAME);
    assert_eq!(seed.path, None, "no path, so nothing to copy");
    assert_eq!(
        words_of(&seed.lines),
        ["one · ticked", "1 of 1 station ticked"]
    );
}

#[test]
fn no_open_station_and_no_picked_seed_say_so_and_the_finish_line_cannot_be_shown_yet() {
    let project = journey_with(vec![], SeedState::NotPicked);
    assert_eq!(
        words_of(&stands_lines(&project)),
        [
            words::NO_STATION_OPEN,
            words::NO_SEED_PICKED,
            words::FINISH_LINE_CANNOT_BE_SHOWN,
        ]
    );
}

#[test]
fn a_picked_seed_with_no_stations_says_so_and_shows_no_count() {
    let project = journey_with(vec![], picked(Some(SEED), vec![]));
    let lines = stands_lines(&project);
    let seed = lines
        .iter()
        .find(|line| line.key == "seed")
        .expect("the seed line");
    assert_eq!(words_of(&seed.lines), [words::SEED_NO_STATIONS]);
}

#[test]
fn each_path_the_part_shows_carries_its_copy_target() {
    let project = journey_with(
        vec![
            station("a", "/p/a.md", None),
            station("b", "/p/b.md", Some("x")),
        ],
        picked(Some(SEED), vec![seed_station("one", false, "/p/one.md")]),
    );
    let lines = stands_lines(&project);
    let paths: Vec<Option<&str>> = lines.iter().map(|line| line.path.as_deref()).collect();
    assert_eq!(paths, [Some("/p/a.md"), Some("/p/b.md"), Some(SEED), None]);
}

/// A project whose journey reading holds the open station "Look", a picked seed and 79 trail
/// entries.
fn stands_and_walked_project() -> OpenProject {
    let mut project = journey_with(
        vec![station("Look", "/p/look.md", Some("the look is done"))],
        picked(Some(SEED), vec![seed_station("Look", false, "/p/look.md")]),
    );
    if let Some(journey) = project.journey.value.as_mut() {
        journey.trail_entries = 79;
    }
    project
}

fn without_journey() -> Offers {
    Offers {
        journey: false,
        ..everything_offered()
    }
}

fn part_lines(screen: &ProjectScreen, key: PartKey) -> Vec<Line> {
    screen
        .parts
        .iter()
        .find(|part| part.key == key)
        .expect("every part is there")
        .lines
        .clone()
}

fn keys_of(lines: &[Line]) -> Vec<&str> {
    lines.iter().map(|line| line.key.as_str()).collect()
}

fn the_old_mark() -> String {
    words::fill(words::OLD_READ_AT, &[(words::TIME_READ, "14:05")])
}

#[test]
fn with_the_reading_offered_the_stands_part_reads_as_before() {
    let lines = part_lines(
        &project_screen(&stands_and_walked_project(), everything_offered()),
        PartKey::Stands,
    );
    assert_eq!(keys_of(&lines), ["open-0", "seed", "finish"]);
    assert_eq!(lines[0].text, "Open station: Look");
    assert_eq!(
        words_of(&lines[0].lines),
        ["Reached when: the look is done"]
    );
    assert_eq!(lines[1].text, "Picked seed: seed-a.md");
    assert_eq!(lines[2].text, words::FINISH_LINE_CANNOT_BE_SHOWN);
}

#[test]
fn withdrawn_while_connected_the_stands_part_says_it_cannot_be_shown_and_draws_nothing_held() {
    let lines = part_lines(
        &project_screen(&stands_and_walked_project(), without_journey()),
        PartKey::Stands,
    );
    assert_eq!(keys_of(&lines), ["journey-unavailable", "finish"]);
    assert_eq!(lines[0].text, words::STANDS_CANNOT_BE_SHOWN);
    assert_eq!(lines[1].text, words::FINISH_LINE_CANNOT_BE_SHOWN);
    let shown = format!("{lines:?}");
    for held in [
        "Look",
        "look.md",
        "seed-a",
        words::NO_STATION_OPEN,
        words::NO_SEED_PICKED,
    ] {
        assert!(!shown.contains(held), "{held} is not shown");
    }
    for line in &lines {
        assert_eq!(line.old, None);
        assert_eq!(line.path, None);
        assert!(line.lines.is_empty());
    }
}

#[test]
fn an_offer_that_came_back_and_is_not_yet_answered_reads_as_withdrawn() {
    let mut project = stands_and_walked_project();
    project.journey_returning = true;
    let lines = part_lines(&screen_of(&project), PartKey::Stands);
    assert_eq!(keys_of(&lines), ["journey-unavailable", "finish"]);
    assert_eq!(lines[0].text, words::STANDS_CANNOT_BE_SHOWN);
}

#[test]
fn an_offer_that_came_back_and_was_answered_draws_the_reading() {
    let project = stands_and_walked_project();
    assert!(!project.journey_returning);
    let lines = part_lines(&screen_of(&project), PartKey::Stands);
    assert_eq!(lines[0].text, "Open station: Look");
    assert!(!keys_of(&lines).contains(&"journey-unavailable"));
}

#[test]
fn lost_after_a_withdrawal_keeps_the_held_reading_marked_old() {
    let mut project = stands_and_walked_project();
    project.journey_offered = false;
    project.journey.old = true;
    project.lost_since = Some(at(20, "14:06"));
    let lines = part_lines(
        &project_screen(&project, Offers::default()),
        PartKey::Stands,
    );
    assert_eq!(lines[0].text, "Open station: Look");
    assert_eq!(lines[0].old, Some(the_old_mark()));
    assert_eq!(lines[1].old, Some(the_old_mark()));
    assert!(!keys_of(&lines).contains(&"journey-unavailable"));
}

#[test]
fn an_unusable_answer_while_offered_keeps_the_previous_value_marked_old() {
    let mut project = stands_and_walked_project();
    project.journey.old = true;
    project.journey.unusable = true;
    let lines = part_lines(&screen_of(&project), PartKey::Stands);
    assert_eq!(lines[0].text, "Open station: Look");
    assert_eq!(lines[0].old, Some(the_old_mark()));
}

#[test]
fn a_journey_answer_that_failed_its_check_with_nothing_held_says_it_cannot_be_shown() {
    let mut project = project();
    project.journey.unusable = true;
    let lines = part_lines(&screen_of(&project), PartKey::Stands);
    assert_eq!(keys_of(&lines), ["journey-unavailable", "finish"]);
}

#[test]
fn the_unavailable_line_stands_where_the_first_open_station_stood() {
    let project = stands_and_walked_project();
    let offered = part_lines(&screen_of(&project), PartKey::Stands);
    let withdrawn = part_lines(
        &project_screen(&project, without_journey()),
        PartKey::Stands,
    );
    let first_open = offered.iter().position(|line| line.key == "open-0");
    let unavailable = withdrawn
        .iter()
        .position(|line| line.key == "journey-unavailable");
    assert_eq!(first_open, Some(0));
    assert_eq!(unavailable, first_open);
}

#[test]
fn the_header_the_title_and_running_now_read_the_same_whether_or_not_the_journey_is_offered() {
    let mut project = stands_and_walked_project();
    project.walk_states = held(
        walks(vec![walk(WalkKind::Walk, WalkCase::Running)]),
        10,
        "14:05",
    );
    let offered = project_screen(&project, everything_offered());
    let withdrawn = project_screen(&project, without_journey());
    assert_eq!(offered.title, withdrawn.title);
    assert_eq!(offered.state, withdrawn.state);
    assert_eq!(offered.old, withdrawn.old);
    assert_eq!(offered.lost, withdrawn.lost);
    assert_eq!(offered.reading_again, withdrawn.reading_again);
    assert_eq!(
        part_lines(&offered, PartKey::Running),
        part_lines(&withdrawn, PartKey::Running)
    );
}

fn walked_lines(project: &OpenProject, offers: Offers) -> Vec<Line> {
    part_lines(&project_screen(project, offers), PartKey::Walked)
}

#[test]
fn with_the_reading_offered_walked_shows_the_count_as_before() {
    let lines = walked_lines(&stands_and_walked_project(), everything_offered());
    assert_eq!(keys_of(&lines), ["count", "seeds", "changes"]);
    assert_eq!(
        words_of(&lines),
        [
            "79 stations",
            words::WALKED_SEEDS_CANNOT_BE_SHOWN,
            words::WALKED_CHANGES_CANNOT_BE_SHOWN,
        ]
    );
}

#[test]
fn withdrawn_while_connected_walked_says_the_count_cannot_be_shown_and_keeps_the_other_two_lines() {
    let lines = walked_lines(&stands_and_walked_project(), without_journey());
    assert_eq!(keys_of(&lines), ["count-unavailable", "seeds", "changes"]);
    assert_eq!(
        words_of(&lines),
        [
            words::WALKED_COUNT_CANNOT_BE_SHOWN,
            words::WALKED_SEEDS_CANNOT_BE_SHOWN,
            words::WALKED_CHANGES_CANNOT_BE_SHOWN,
        ]
    );
    let shown = format!("{lines:?}");
    for held in ["79", "0 stations", "1 station"] {
        assert!(!shown.contains(held), "{held} is not shown");
    }
    assert!(!shown.contains(" stations"), "no station count is shown");
    assert!(lines.iter().all(|line| line.old.is_none()));
}

#[test]
fn an_offer_that_came_back_and_is_not_yet_answered_walked_reads_as_withdrawn() {
    let mut project = stands_and_walked_project();
    project.journey_returning = true;
    let lines = walked_lines(&project, everything_offered());
    assert_eq!(keys_of(&lines), ["count-unavailable", "seeds", "changes"]);
    assert_eq!(lines[0].text, words::WALKED_COUNT_CANNOT_BE_SHOWN);
}

#[test]
fn an_offer_that_came_back_and_was_answered_walked_shows_the_count() {
    let mut project = stands_and_walked_project();
    project.journey_returning = false;
    if let Some(journey) = project.journey.value.as_mut() {
        journey.trail_entries = 80;
    }
    let lines = walked_lines(&project, everything_offered());
    assert_eq!(keys_of(&lines), ["count", "seeds", "changes"]);
    assert_eq!(lines[0].text, "80 stations");
}

#[test]
fn lost_after_a_withdrawal_walked_shows_the_held_count_marked_old() {
    let mut project = stands_and_walked_project();
    project.journey_offered = false;
    project.journey.old = true;
    project.lost_since = Some(at(20, "14:06"));
    let lines = walked_lines(&project, Offers::default());
    assert_eq!(keys_of(&lines), ["count", "seeds", "changes"]);
    assert_eq!(lines[0].text, "79 stations");
    assert_eq!(lines[0].old, Some(the_old_mark()));
}

#[test]
fn a_journey_answer_that_failed_its_check_with_nothing_held_says_the_count_cannot_be_shown() {
    let mut project = project();
    project.journey.unusable = true;
    let lines = walked_lines(&project, everything_offered());
    assert_eq!(keys_of(&lines), ["count-unavailable", "seeds", "changes"]);
}

/// The project after the journey reading was withdrawn at 100 seconds, with the latest moment
/// given `elapsed` seconds later.
fn withdrawn_at_100(elapsed: u64) -> OpenProject {
    let mut project = stands_and_walked_project();
    project.journey_offered = false;
    project.journey_change = Some(JourneyChange::Withdrawn(at(100, "14:05")));
    project.seen_at = Some(at(100 + elapsed, "14:06"));
    project
}

fn returned_at_100(elapsed: u64) -> OpenProject {
    let mut project = stands_and_walked_project();
    project.journey_change = Some(JourneyChange::Back(at(100, "14:05")));
    project.seen_at = Some(at(100 + elapsed, "14:06"));
    project
}

fn age_in_minutes(count: &str) -> String {
    words::fill(words::AGE_MINUTES, &[(words::AGE_COUNT, count)])
}

fn age_in_hours(count: &str) -> String {
    words::fill(words::AGE_HOURS, &[(words::AGE_COUNT, count)])
}

fn age_in_days(count: &str) -> String {
    words::fill(words::AGE_DAYS, &[(words::AGE_COUNT, count)])
}

fn withdrawn_words(age: &str) -> String {
    words::fill(words::STANDS_WITHDRAWN, &[(words::AGE, age)])
}

/// The words of *Where the project stands*' change line, with `elapsed` seconds since the
/// withdrawal.
fn stands_change_words(elapsed: u64) -> String {
    let lines = part_lines(
        &project_screen(&withdrawn_at_100(elapsed), without_journey()),
        PartKey::Stands,
    );
    lines
        .iter()
        .find(|line| line.key == "changed-withdrawn")
        .map(|line| line.text.clone())
        .expect("the change line is drawn")
}

#[test]
fn the_change_line_reads_just_now_at_zero_and_at_fifty_nine_seconds() {
    for elapsed in [0, 59] {
        assert_eq!(
            stands_change_words(elapsed),
            withdrawn_words(words::AGE_JUST_NOW)
        );
    }
}

#[test]
fn the_change_line_counts_whole_minutes_and_never_rounds_up() {
    assert_eq!(
        stands_change_words(60),
        withdrawn_words(&age_in_minutes("1"))
    );
    assert_eq!(
        stands_change_words(3_599),
        withdrawn_words(&age_in_minutes("59"))
    );
}

#[test]
fn the_change_line_counts_whole_hours_and_never_rounds_up() {
    assert_eq!(
        stands_change_words(3_600),
        withdrawn_words(&age_in_hours("1"))
    );
    assert_eq!(
        stands_change_words(86_399),
        withdrawn_words(&age_in_hours("23"))
    );
}

#[test]
fn the_change_line_counts_whole_days() {
    assert_eq!(
        stands_change_words(86_400),
        withdrawn_words(words::AGE_ONE_DAY)
    );
    assert_eq!(
        stands_change_words(172_800),
        withdrawn_words(&age_in_days("2"))
    );
}

#[test]
fn a_change_later_than_the_latest_moment_seen_reads_just_now() {
    let mut project = withdrawn_at_100(0);
    project.seen_at = Some(at(40, "14:04"));
    let lines = part_lines(
        &project_screen(&project, without_journey()),
        PartKey::Stands,
    );
    let changed = lines
        .iter()
        .find(|line| line.key == "changed-withdrawn")
        .unwrap();
    assert_eq!(changed.text, withdrawn_words(words::AGE_JUST_NOW));
}

#[test]
fn with_nothing_seen_after_the_change_the_age_reads_the_changes_own_moment() {
    let mut project = withdrawn_at_100(0);
    project.seen_at = None;
    let lines = part_lines(
        &project_screen(&project, without_journey()),
        PartKey::Stands,
    );
    let changed = lines
        .iter()
        .find(|line| line.key == "changed-withdrawn")
        .unwrap();
    assert_eq!(changed.text, withdrawn_words(words::AGE_JUST_NOW));
}

#[test]
fn a_withdrawal_adds_the_change_line_beside_each_part() {
    let screen = project_screen(&withdrawn_at_100(0), without_journey());
    let stands = part_lines(&screen, PartKey::Stands);
    assert_eq!(
        keys_of(&stands),
        ["journey-unavailable", "changed-withdrawn", "finish"]
    );
    let walked = part_lines(&screen, PartKey::Walked);
    assert_eq!(
        keys_of(&walked),
        ["count-unavailable", "changed-withdrawn", "seeds", "changes"]
    );
    assert_eq!(stands[1].text, withdrawn_words(words::AGE_JUST_NOW));
    assert_eq!(
        walked[1].text,
        words::fill(
            words::WALKED_WITHDRAWN,
            &[(words::AGE, words::AGE_JUST_NOW)]
        )
    );
    for line in [&stands[1], &walked[1]] {
        assert_eq!(line.path, None);
        assert_eq!(line.old, None);
    }
}

#[test]
fn the_same_unanswered_return_keeps_the_withdrawn_words() {
    let mut project = withdrawn_at_100(5);
    project.journey_offered = true;
    project.journey_returning = true;
    let screen = project_screen(&project, everything_offered());
    for (key, template) in [
        (PartKey::Stands, words::STANDS_WITHDRAWN),
        (PartKey::Walked, words::WALKED_WITHDRAWN),
    ] {
        let lines = part_lines(&screen, key);
        let changed = lines
            .iter()
            .find(|line| line.key == "changed-withdrawn")
            .unwrap();
        assert_eq!(
            changed.text,
            words::fill(template, &[(words::AGE, words::AGE_JUST_NOW)])
        );
    }
}

/// Whether `key` is either change line's.
fn is_change_key(key: &str) -> bool {
    matches!(key, "changed-withdrawn" | "changed-back")
}

/// The text of the change line in the part `key`, when it is drawn.
fn change_text(screen: &ProjectScreen, key: PartKey) -> Option<String> {
    part_lines(screen, key)
        .into_iter()
        .find(|line| is_change_key(&line.key))
        .map(|line| line.text)
}

// CP-110, CP-112 and CP-439, Examples 1 to 3, 9 and 10, driven through the open project's own
// state changes rather than set by hand: withdrawn at 100 s, offered again three minutes later,
// and answered one second after that with two open stations and 80 trail entries.
#[test]
fn a_withdrawal_then_a_return_answered_with_two_open_stations_draws_both_parts_from_that_answer() {
    let mut project = stands_and_walked_project();
    project.see_offers(false, &at(100, "14:05"));
    let withdrawn = project_screen(&project, without_journey());
    assert_eq!(
        keys_of(&part_lines(&withdrawn, PartKey::Stands)),
        ["journey-unavailable", "changed-withdrawn", "finish"]
    );
    assert_eq!(
        keys_of(&part_lines(&withdrawn, PartKey::Walked)),
        ["count-unavailable", "changed-withdrawn", "seeds", "changes"]
    );

    project.see_offers(true, &at(280, "14:08"));
    let offered_again = project_screen(&project, everything_offered());
    assert_eq!(
        keys_of(&part_lines(&offered_again, PartKey::Stands)),
        ["journey-unavailable", "changed-withdrawn", "finish"],
        "nothing held from before the withdrawal is drawn until the answer lands"
    );
    assert_eq!(
        change_text(&offered_again, PartKey::Stands),
        Some(withdrawn_words(&age_in_minutes("3")))
    );

    let answer = crate::domain::Answer::Read {
        generation: crate::domain::Generation(1),
        value: Journey {
            seed: picked(Some(SEED), vec![seed_station("Look", false, "/p/look.md")]),
            trail_entries: 80,
            open_stations: vec![
                station("Look", "/p/look.md", None),
                station("Read", "/p/read.md", None),
            ],
        },
    };
    let arrival = crate::domain::Arrival {
        open_serial: project.open_serial,
        core_generation: crate::domain::Generation(1),
    };
    project.apply_journey(&answer, arrival, &at(281, "14:08"));
    let back = project_screen(&project, everything_offered());
    let stands = part_lines(&back, PartKey::Stands);
    assert_eq!(
        keys_of(&stands),
        ["open-0", "open-1", "seed", "changed-back", "finish"]
    );
    assert_eq!(stands[0].path.as_deref(), Some("/p/look.md"));
    assert_eq!(stands[1].path.as_deref(), Some("/p/read.md"));
    assert!(stands.iter().all(|line| line.old.is_none()));
    assert_eq!(
        stands[3].text,
        words::fill(words::STANDS_BACK, &[(words::AGE, words::AGE_JUST_NOW)])
    );
    let walked = part_lines(&back, PartKey::Walked);
    assert_eq!(
        keys_of(&walked),
        ["count", "changed-back", "seeds", "changes"]
    );
    assert_eq!(walked[0].text, "80 stations");
    assert_eq!(
        walked[1].text,
        words::fill(words::WALKED_BACK, &[(words::AGE, words::AGE_JUST_NOW)])
    );
}

#[test]
fn a_return_replaces_the_words_under_its_own_key() {
    let screen = project_screen(&returned_at_100(90), everything_offered());
    let stands = part_lines(&screen, PartKey::Stands);
    assert_eq!(
        keys_of(&stands),
        ["open-0", "seed", "changed-back", "finish"]
    );
    assert_eq!(
        stands[2].text,
        words::fill(words::STANDS_BACK, &[(words::AGE, &age_in_minutes("1"))])
    );
    let walked = part_lines(&screen, PartKey::Walked);
    assert_eq!(
        keys_of(&walked),
        ["count", "changed-back", "seeds", "changes"]
    );
    assert_eq!(
        walked[1].text,
        words::fill(words::WALKED_BACK, &[(words::AGE, &age_in_minutes("1"))])
    );
}

#[test]
fn no_change_line_shows_while_the_server_is_lost() {
    for mut project in [withdrawn_at_100(5), returned_at_100(5)] {
        project.lost_since = Some(at(110, "14:07"));
        let screen = project_screen(&project, Offers::default());
        for key in [PartKey::Stands, PartKey::Walked] {
            assert!(
                !keys_of(&part_lines(&screen, key))
                    .into_iter()
                    .any(is_change_key)
            );
        }
        project.lost_since = None;
        let found = project_screen(&project, everything_offered());
        assert!(
            keys_of(&part_lines(&found, PartKey::Stands))
                .into_iter()
                .any(is_change_key)
        );
    }
}

#[test]
fn an_offered_project_that_never_changed_has_no_change_line() {
    let screen = project_screen(&stands_and_walked_project(), everything_offered());
    for key in [PartKey::Stands, PartKey::Walked] {
        assert!(
            !keys_of(&part_lines(&screen, key))
                .into_iter()
                .any(is_change_key)
        );
    }
}

#[test]
fn no_other_part_has_a_change_line() {
    let project = withdrawn_at_100(0);
    for key in [PartKey::Waits, PartKey::Running, PartKey::Next] {
        assert_eq!(super::changed::changed_line(&project, key), None);
    }
}

#[test]
fn before_the_first_journey_answer_walked_draws_no_count_line() {
    let lines = walked_lines(&project(), everything_offered());
    assert_eq!(keys_of(&lines), ["seeds", "changes"]);
}

/// Each change line of the part `key` as its key and whether it marks a change.
fn change_marks(project: &OpenProject, offers: Offers, key: PartKey) -> Vec<(String, bool)> {
    part_lines(&project_screen(project, offers), key)
        .into_iter()
        .filter(|line| is_change_key(&line.key))
        .map(|line| (line.key, line.marks_change))
        .collect()
}

#[test]
fn a_change_line_is_keyed_by_its_kind_and_marks_a_change() {
    for key in [PartKey::Stands, PartKey::Walked] {
        // A later age changes the words and keeps the key.
        for elapsed in [0, 90] {
            assert_eq!(
                change_marks(&withdrawn_at_100(elapsed), without_journey(), key),
                [("changed-withdrawn".to_string(), true)]
            );
            assert_eq!(
                change_marks(&returned_at_100(elapsed), everything_offered(), key),
                [("changed-back".to_string(), true)]
            );
        }
    }
}

/// The keys of the lines that mark a change, nested lines included.
fn marking_keys(lines: &[Line]) -> Vec<String> {
    lines
        .iter()
        .flat_map(|line| {
            let own = line.marks_change.then(|| line.key.clone());
            own.into_iter().chain(marking_keys(&line.lines))
        })
        .collect()
}

#[test]
fn no_other_line_marks_a_change() {
    let mut lost = withdrawn_at_100(5);
    lost.lost_since = Some(at(110, "14:07"));
    let screens = [
        project_screen(&stands_and_walked_project(), everything_offered()),
        project_screen(&running_walk(), everything_offered()),
        project_screen(&lost, Offers::default()),
        project_screen(&withdrawn_at_100(0), without_journey()),
        project_screen(&returned_at_100(0), everything_offered()),
    ];

    for screen in screens {
        for part in &screen.parts {
            assert!(
                marking_keys(&part.lines)
                    .iter()
                    .all(|key| is_change_key(key)),
                "{:?}",
                part.lines
            );
        }
    }
}
