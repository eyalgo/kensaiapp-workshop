use std::path::PathBuf;
use std::time::Duration;

use super::{ProjectScreen, project_screen};
use crate::domain::project::{Held, OpenProject};
use crate::domain::words;
use crate::domain::{
    ChangeStatus, ChangeStep, Journey, Offers, PartKey, SeedState, Walk, WalkCase, WalkKind,
    WalkStates,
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

    let not_offered = project_screen(&running_walk(), Offers::default());
    assert_eq!(
        not_offered.state,
        words::STATE_WALK_RUNNING,
        "what was read stays, whatever is offered now"
    );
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
