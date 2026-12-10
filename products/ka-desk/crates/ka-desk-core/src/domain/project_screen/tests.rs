use super::{ProjectScreen, project_screen};
use crate::domain::project::{Held, OpenProject};
use crate::domain::words;
use crate::domain::{
    ChangeStatus, ChangeStep, Journey, JourneyChange, Line, Offers, OpenStation, PartKey,
    SeedState, SeedStation, StepRun, Walk, WalkCase, WalkKind, WalkStates, WalkStep,
};
use crate::ports::Moment;
use std::path::PathBuf;
use std::time::Duration;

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

/// What a run line says once the run name the server gave is taken out.
fn own_words_of_the_run_line(text: &str, run_name: &str) -> String {
    text.replace(run_name, "")
}

fn holds_no_form_of_run(own_words: &str) -> bool {
    let lower = own_words.to_lowercase();
    !lower.contains("run") && !lower.contains("ran")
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

fn walked_lines(project: &OpenProject, offers: Offers) -> Vec<Line> {
    part_lines(&project_screen(project, offers), PartKey::Walked)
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

mod change_lines;
mod running_now;
mod stands;
mod state_and_parts;
mod walked_and_change_ages;
