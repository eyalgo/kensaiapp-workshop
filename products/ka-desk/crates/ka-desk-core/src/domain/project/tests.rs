use std::path::PathBuf;
use std::time::Duration;

use super::{Arrival, OpenProject, READING_AGAIN_FOR};
use crate::domain::{
    Answer, ChangeStatus, ChangeStep, Generation, Journey, LossCause, SeedState, UnusableKind,
    WalkStates,
};
use crate::ports::Moment;

fn at(seconds: u64) -> Moment {
    Moment {
        since_start: Duration::from_secs(seconds),
        clock_time: format!("t{seconds}"),
    }
}

fn project() -> OpenProject {
    OpenProject::new(1, PathBuf::from("/work/inst"), "demo".into())
}

fn arrival(generation: u64) -> Arrival {
    Arrival {
        open_serial: 1,
        core_generation: Generation(generation),
    }
}

fn journey() -> Journey {
    Journey {
        seed: SeedState::NotPicked,
        trail_entries: 2,
        open_stations: vec![],
    }
}

fn change_step() -> ChangeStep {
    ChangeStep {
        state_file: "state.json".into(),
        status: ChangeStatus::Running,
        change: None,
        steps: vec![],
    }
}

fn read<T>(generation: u64, value: T) -> Answer<T> {
    Answer::Read {
        generation: Generation(generation),
        value,
    }
}

fn unusable<T>(generation: u64) -> Answer<T> {
    Answer::Unusable {
        generation: Generation(generation),
        kind: UnusableKind::WrongType,
    }
}

fn lost<T>() -> Answer<T> {
    Answer::Lost {
        cause: LossCause::Exited,
    }
}

#[test]
fn a_valid_answer_is_held_with_its_read_time_and_is_not_old() {
    let mut project = project();
    project.apply_journey(&read(3, journey()), arrival(3), &at(10));
    assert_eq!(project.journey.value, Some(journey()));
    assert_eq!(project.journey.read_at, Some(at(10)));
    assert_eq!(project.journey.generation, Some(Generation(3)));
    assert!(!project.journey.old);
}

#[test]
fn an_unusable_answer_with_a_previous_value_keeps_it_marked_old_with_its_time() {
    let mut project = project();
    project.apply_journey(&read(1, journey()), arrival(1), &at(10));
    project.apply_journey(&unusable(1), arrival(1), &at(20));
    assert_eq!(project.journey.value, Some(journey()));
    assert_eq!(project.journey.read_at, Some(at(10)));
    assert!(project.journey.old);
}

#[test]
fn an_unusable_answer_with_no_previous_value_leaves_the_part_unavailable() {
    let mut project = project();
    project.apply_change_step(&unusable(1), arrival(1), &at(20));
    assert_eq!(project.change_step.value, None);
    assert_eq!(project.change_step.read_at, None);
    assert_eq!(project.change_step.generation, None);
    assert!(!project.change_step.old);
    assert!(
        project.change_step.unusable,
        "the answer came and could not be used"
    );
    project.apply_change_step(&read(1, change_step()), arrival(1), &at(30));
    assert!(!project.change_step.unusable, "a valid answer clears it");
}

#[test]
fn a_loss_marks_every_held_part_old_and_leaves_a_never_read_part_unread() {
    let mut project = project();
    project.apply_journey(&read(1, journey()), arrival(1), &at(10));
    project.apply_change_step(&read(1, change_step()), arrival(1), &at(10));
    project.apply_walk_states(&lost(), arrival(1), &at(20));
    assert!(project.journey.old);
    assert!(project.change_step.old);
    assert_eq!(project.walk_states.value, None);
    assert!(!project.walk_states.old);
    assert_eq!(project.lost_since, Some(at(20)));

    project.apply_journey(&lost(), arrival(1), &at(30));
    assert_eq!(
        project.lost_since,
        Some(at(20)),
        "a loss records when it began"
    );
}

#[test]
fn the_first_valid_answer_after_a_loss_ends_the_lost_state_and_starts_reading_again() {
    let mut project = project();
    project.apply_journey(&read(1, journey()), arrival(1), &at(10));
    project.apply_journey(&lost(), arrival(1), &at(20));
    project.apply_journey(&read(2, journey()), arrival(2), &at(40));
    assert_eq!(project.lost_since, None);
    assert_eq!(
        project.reading_again_until,
        Some(Duration::from_secs(40) + READING_AGAIN_FOR)
    );
    assert!(!project.journey.old);
    assert_eq!(project.journey.read_at, Some(at(40)));
}

#[test]
fn another_part_clears_its_old_mark_only_on_its_own_valid_answer() {
    let mut project = project();
    project.apply_journey(&read(1, journey()), arrival(1), &at(10));
    project.apply_change_step(&read(1, change_step()), arrival(1), &at(10));
    project.apply_journey(&lost(), arrival(1), &at(20));
    project.apply_journey(&read(2, journey()), arrival(2), &at(40));
    assert!(!project.journey.old);
    assert!(
        project.change_step.old,
        "the part not yet answered is still old"
    );
    let until = project.reading_again_until;

    project.apply_change_step(&read(2, change_step()), arrival(2), &at(42));
    assert!(!project.change_step.old);
    assert_eq!(
        project.reading_again_until, until,
        "it starts once per loss"
    );
}

#[test]
fn an_answer_from_an_older_generation_changes_nothing() {
    let mut project = project();
    project.apply_journey(&read(2, journey()), arrival(2), &at(10));
    let before = project.clone();
    project.apply_journey(&read(1, journey()), arrival(2), &at(20));
    project.apply_journey(&unusable(1), arrival(2), &at(21));
    assert_eq!(project, before);
}

#[test]
fn an_answer_for_a_changed_open_serial_changes_nothing() {
    let mut project = project();
    project.apply_walk_states(&read(1, WalkStates { walks: vec![] }), arrival(1), &at(10));
    let before = project.clone();
    let stale = Arrival {
        open_serial: 2,
        core_generation: Generation(1),
    };
    project.apply_walk_states(&lost(), stale.clone(), &at(20));
    project.apply_journey(&read(1, journey()), stale, &at(21));
    assert_eq!(project, before);
}

#[test]
fn reading_again_ends_once_its_time_has_passed() {
    let mut project = project();
    project.apply_journey(&lost(), arrival(1), &at(5));
    project.apply_journey(&read(2, journey()), arrival(2), &at(10));
    let end = 10 + READING_AGAIN_FOR.as_secs();

    assert!(project.is_reading_again());
    assert!(!project.end_reading_again(&at(end - 1)));
    assert!(project.is_reading_again(), "before its time it holds");
    assert!(project.end_reading_again(&at(end)));
    assert!(!project.is_reading_again(), "at its time it ends");
    assert!(!project.end_reading_again(&at(end + 1)));
}
