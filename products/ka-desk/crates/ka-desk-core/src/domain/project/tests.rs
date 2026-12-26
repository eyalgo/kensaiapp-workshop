use std::path::PathBuf;
use std::time::Duration;

use super::{Arrival, JourneyChange, KeptSteps, OpenProject, READING_AGAIN_FOR, ReadingChanges};
use crate::ports::{
    Answer, ChangeStatus, ChangeStep, Generation, Journey, LossCause, Moment, Offers, Reading,
    SeedState, StepRun, UnusableKind, WalkStates,
};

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

fn withdrawn_at(seconds: u64) -> OpenProject {
    let mut project = project();
    project.see_offers(false, &at(seconds));
    project
}

fn returning_since(withdrawn: u64, offered_again: u64) -> OpenProject {
    let mut project = withdrawn_at(withdrawn);
    project.see_offers(true, &at(offered_again));
    project
}

#[test]
fn a_new_project_has_the_journey_offered_and_no_change_and_nothing_seen() {
    let project = project();
    assert!(project.journey_offered);
    assert!(!project.journey_returning);
    assert_eq!(project.journey_change, None);
    assert_eq!(project.seen_at, None);
}

#[test]
fn a_listed_journey_changes_nothing_while_offered() {
    for returning in [false, true] {
        let mut project = project();
        project.journey_returning = returning;
        project.see_offers(true, &at(5));
        assert!(project.journey_offered);
        assert_eq!(project.journey_returning, returning);
        assert_eq!(project.journey_change, None);
    }
}

#[test]
fn a_withdrawal_marks_withdrawn_at_that_moment() {
    let project = withdrawn_at(10);
    assert!(!project.journey_offered);
    assert!(!project.journey_returning);
    assert_eq!(
        project.journey_change,
        Some(JourneyChange::Withdrawn(at(10)))
    );
}

#[test]
fn a_withdrawal_while_returning_ends_the_return_and_keeps_the_earlier_change() {
    let mut project = returning_since(10, 20);
    project.see_offers(false, &at(30));
    assert!(!project.journey_offered);
    assert!(!project.journey_returning);
    assert_eq!(
        project.journey_change,
        Some(JourneyChange::Withdrawn(at(10)))
    );
}

#[test]
fn an_offer_that_comes_back_is_offered_and_returning_and_keeps_the_change() {
    let project = returning_since(10, 20);
    assert!(project.journey_offered);
    assert!(project.journey_returning);
    assert_eq!(
        project.journey_change,
        Some(JourneyChange::Withdrawn(at(10)))
    );
}

#[test]
fn a_second_withdrawal_before_any_answer_keeps_the_first_moment() {
    let mut project = withdrawn_at(10);
    project.see_offers(false, &at(20));
    assert!(!project.journey_offered);
    assert_eq!(
        project.journey_change,
        Some(JourneyChange::Withdrawn(at(10)))
    );
}

#[test]
fn a_valid_answer_ends_a_return_and_marks_back_at_its_moment() {
    let mut project = returning_since(10, 20);
    project.apply_journey(&read(1, journey()), arrival(1), &at(30));
    assert!(!project.journey_returning);
    assert!(project.journey_offered);
    assert_eq!(project.journey_change, Some(JourneyChange::Back(at(30))));
}

#[test]
fn a_kept_return_stands_with_its_moment_through_a_valid_answer() {
    let mut project = project();

    project.keep_journey_change(Some(&JourneyChange::Back(at(10))));
    assert_eq!(project.journey_change, Some(JourneyChange::Back(at(10))));
    assert!(!project.journey_returning);

    project.apply_journey(&read(1, journey()), arrival(1), &at(30));
    assert_eq!(project.journey_change, Some(JourneyChange::Back(at(10))));
}

#[test]
fn a_kept_withdrawal_becomes_the_return_at_the_first_usable_answer() {
    let mut project = project();

    project.keep_journey_change(Some(&JourneyChange::Withdrawn(at(10))));
    assert_eq!(
        project.journey_change,
        Some(JourneyChange::Withdrawn(at(10)))
    );
    assert!(project.journey_returning);

    project.apply_journey(&read(1, journey()), arrival(1), &at(30));
    assert_eq!(project.journey_change, Some(JourneyChange::Back(at(30))));
    assert!(!project.journey_returning);
}

#[test]
fn a_lost_answer_leaves_a_kept_withdrawal_standing() {
    let mut project = project();
    project.keep_journey_change(Some(&JourneyChange::Withdrawn(at(10))));

    project.apply_journey(&lost(), arrival(1), &at(30));

    assert_eq!(
        project.journey_change,
        Some(JourneyChange::Withdrawn(at(10)))
    );
    assert!(project.journey_returning);
}

#[test]
fn keeping_nothing_changes_nothing() {
    let mut project = project();

    project.keep_journey_change(None);
    assert_eq!(project.journey_change, None);
    assert!(!project.journey_returning);

    project.apply_journey(&read(1, journey()), arrival(1), &at(30));
    assert_eq!(project.journey_change, None);
}

#[test]
fn a_refused_or_unusable_answer_from_the_current_process_ends_a_return_the_same_way() {
    let refused: Answer<Journey> = Answer::Refused {
        generation: Generation(1),
        text: "no".into(),
    };
    for answer in [unusable(1), refused] {
        let mut project = project();
        project.apply_journey(&read(1, journey()), arrival(1), &at(5));
        project.see_offers(false, &at(10));
        project.see_offers(true, &at(20));
        project.apply_journey(&answer, arrival(1), &at(30));
        assert!(!project.journey_returning);
        assert_eq!(project.journey_change, Some(JourneyChange::Back(at(30))));
        assert_eq!(project.journey.value, Some(journey()));
        assert!(project.journey.old);
    }
}

#[test]
fn an_answer_that_does_not_take_the_slot_leaves_a_return_standing() {
    let older: Answer<Journey> = read(1, journey());
    let others: Vec<(Answer<Journey>, Arrival)> = vec![
        (Answer::NotOffered, arrival(1)),
        (lost(), arrival(1)),
        (older, arrival(2)),
    ];
    for (answer, arrival) in others {
        let mut project = returning_since(10, 20);
        project.apply_journey(&answer, arrival, &at(30));
        assert!(project.journey_returning);
        assert_eq!(
            project.journey_change,
            Some(JourneyChange::Withdrawn(at(10)))
        );
    }
}

#[test]
fn an_answer_for_another_opening_changes_nothing() {
    let mut project = returning_since(10, 20);
    let before = project.clone();
    let other = Arrival {
        open_serial: 2,
        core_generation: Generation(1),
    };
    project.apply_journey(&read(1, journey()), other, &at(30));
    assert_eq!(project, before);
    assert_eq!(project.seen_at, Some(at(20)));
}

#[test]
fn a_valid_answer_with_no_return_pending_marks_no_change() {
    let mut project = project();
    project.apply_journey(&read(1, journey()), arrival(1), &at(10));
    assert_eq!(project.journey_change, None);
    project.journey_change = Some(JourneyChange::Back(at(5)));
    project.apply_journey(&read(1, journey()), arrival(1), &at(20));
    assert_eq!(project.journey_change, Some(JourneyChange::Back(at(5))));
}

#[test]
fn an_answer_the_slot_ignores_does_not_move_seen_at() {
    let mut project = project();
    project.apply_journey(&read(2, journey()), arrival(2), &at(10));
    project.apply_journey(&read(1, journey()), arrival(2), &at(20));
    project.apply_journey(&Answer::NotOffered, arrival(2), &at(30));
    assert_eq!(project.seen_at, Some(at(10)));
}

#[test]
fn a_loss_leaves_the_offer_state_and_the_change_as_they_were() {
    let mut withdrawn = withdrawn_at(10);
    withdrawn.lose(&at(20));
    assert!(!withdrawn.journey_offered);
    assert!(!withdrawn.journey_returning);
    assert_eq!(
        withdrawn.journey_change,
        Some(JourneyChange::Withdrawn(at(10)))
    );

    let mut back = returning_since(10, 20);
    back.apply_journey(&read(1, journey()), arrival(1), &at(30));
    back.lose(&at(40));
    assert!(back.journey_offered);
    assert!(!back.journey_returning);
    assert_eq!(back.journey_change, Some(JourneyChange::Back(at(30))));
}

#[test]
fn seen_at_keeps_the_latest_moment_across_every_method_that_takes_one() {
    type Method = fn(&mut OpenProject, &Moment);
    let methods: [Method; 6] = [
        |project, now| project.apply_journey(&read(1, journey()), arrival(1), now),
        |project, now| project.apply_change_step(&read(1, change_step()), arrival(1), now),
        |project, now| {
            project.apply_walk_states(&read(1, WalkStates { walks: vec![] }), arrival(1), now);
        },
        |project, now| project.lose(now),
        |project, now| {
            project.end_reading_again(now);
        },
        |project, now| project.see_offers(true, now),
    ];
    for method in methods {
        let mut project = project();
        project.seen_at = Some(at(100));
        method(&mut project, &at(50));
        assert_eq!(project.seen_at, Some(at(100)), "an earlier moment");
        method(&mut project, &at(200));
        assert_eq!(project.seen_at, Some(at(200)), "a later moment");
    }
}

#[test]
fn a_new_open_project_draws_no_line_for_any_listing_that_names_a_reading() {
    let mut project = project();
    assert_eq!(project.reading_changes, ReadingChanges::default());
    project.reading_changes.take(Offers {
        journey: true,
        change_step: true,
        walk_states: true,
    });
    assert_eq!(project.reading_changes.line(Reading::ChangeStep), None);
    assert_eq!(project.reading_changes.line(Reading::WalkStates), None);
}

fn listed(walk_states: bool) -> Offers {
    Offers {
        journey: true,
        change_step: true,
        walk_states,
    }
}

#[test]
fn the_projects_listing_is_its_journey_flag_with_the_two_readings_listing() {
    let mut withdrawn = withdrawn_at(10);
    withdrawn.reading_changes = ReadingChanges::baseline(listed(true), None);
    assert_eq!(
        withdrawn.listing(),
        Offers {
            journey: false,
            change_step: true,
            walk_states: true,
        }
    );
    withdrawn.reading_changes.take(listed(false));
    assert!(!withdrawn.listing().walk_states);
    assert!(project().listing().journey);
}

#[test]
fn a_new_project_has_not_copied_the_walks_reading_at_a_loss() {
    assert!(!project().walks_listed_at_loss);
}

#[test]
fn a_loss_copies_the_walks_reading_as_listed_when_it_began() {
    let mut project = project();
    project.reading_changes = ReadingChanges::baseline(listed(true), None);
    project.lose(&at(10));
    assert!(project.walks_listed_at_loss);
}

#[test]
fn a_loss_copies_the_walks_reading_as_withdrawn_when_it_began() {
    let mut project = project();
    project.reading_changes = ReadingChanges::baseline(listed(true), None);
    project.reading_changes.take(listed(false));
    project.lose(&at(10));
    assert!(!project.walks_listed_at_loss);
}

#[test]
fn a_listing_taken_during_the_loss_leaves_the_copy_as_it_was() {
    let mut listed_first = project();
    listed_first.reading_changes = ReadingChanges::baseline(listed(true), None);
    listed_first.lose(&at(10));
    listed_first.reading_changes.take(listed(false));
    listed_first.lose(&at(20));
    assert!(
        listed_first.walks_listed_at_loss,
        "the copy of the first moment"
    );
    assert_eq!(listed_first.lost_since, Some(at(10)));

    let mut withdrawn_first = project();
    withdrawn_first.reading_changes = ReadingChanges::baseline(listed(false), None);
    withdrawn_first.lose(&at(10));
    withdrawn_first.reading_changes.take(listed(true));
    withdrawn_first.lose(&at(20));
    assert!(!withdrawn_first.walks_listed_at_loss);
}

#[test]
fn a_later_loss_after_a_valid_answer_copies_the_listing_again() {
    let mut project = project();
    project.reading_changes = ReadingChanges::baseline(listed(true), None);
    project.lose(&at(10));
    assert!(project.walks_listed_at_loss);

    project.apply_journey(&read(1, journey()), arrival(1), &at(20));
    assert_eq!(project.lost_since, None);
    project.reading_changes.take(listed(false));
    project.lose(&at(30));
    assert!(!project.walks_listed_at_loss);
}

/// A running answer for change `x`, one run for each step named.
fn running_with(steps: &[&str]) -> ChangeStep {
    ChangeStep {
        state_file: "state.json".into(),
        status: ChangeStatus::Running,
        change: Some("x".into()),
        steps: steps
            .iter()
            .map(|step| StepRun {
                step: (*step).into(),
                run: format!("run-{step}"),
            })
            .collect(),
    }
}

/// What the project's record draws for the answer it holds: each step's name and whether it is done.
fn drawn(project: &OpenProject) -> Vec<(String, bool)> {
    let held = project.change_step.value.as_ref().expect("a held answer");
    project
        .kept_steps
        .shown(held)
        .iter()
        .map(|step| (step.name.to_owned(), step.done))
        .collect()
}

#[test]
fn a_new_project_keeps_no_steps() {
    assert_eq!(project().kept_steps, KeptSteps::default());
}

#[test]
fn a_valid_change_step_answer_reaches_the_record() {
    let mut project = project();
    project.apply_change_step(&read(1, running_with(&["plan"])), arrival(1), &at(10));
    project.apply_change_step(&read(1, running_with(&["review"])), arrival(1), &at(20));
    assert_eq!(
        drawn(&project),
        vec![("plan".to_owned(), true), ("review".to_owned(), false)]
    );
}

#[test]
fn a_refused_unusable_lost_older_or_other_opening_answer_never_reaches_the_record() {
    let mut project = project();
    project.apply_change_step(&read(2, running_with(&["plan"])), arrival(2), &at(10));
    let before = project.kept_steps.clone();
    let next = running_with(&["review"]);
    let refused = Answer::Refused {
        generation: Generation(2),
        text: "no".into(),
    };
    let other_opening = Arrival {
        open_serial: 2,
        core_generation: Generation(2),
    };
    project.apply_change_step(&refused, arrival(2), &at(20));
    project.apply_change_step(&unusable(2), arrival(2), &at(21));
    project.apply_change_step(&lost(), arrival(2), &at(22));
    project.apply_change_step(&read(1, next.clone()), arrival(2), &at(23));
    project.apply_change_step(&read(2, next), other_opening, &at(24));
    assert_eq!(project.kept_steps, before);
}

#[test]
fn while_lost_no_step_turns_done_and_the_first_valid_answer_after_counts() {
    let mut project = project();
    project.apply_change_step(&read(1, running_with(&["plan"])), arrival(1), &at(10));
    project.apply_change_step(&lost(), arrival(1), &at(20));
    project.apply_change_step(&lost(), arrival(1), &at(25));
    assert_eq!(drawn(&project), vec![("plan".to_owned(), false)]);
    project.apply_change_step(&read(2, running_with(&["review"])), arrival(2), &at(30));
    assert_eq!(
        drawn(&project),
        vec![("plan".to_owned(), true), ("review".to_owned(), false)]
    );
}

#[test]
fn keep_steps_carries_the_record_and_none_leaves_it_empty() {
    let mut opened_before = project();
    opened_before.apply_change_step(&read(1, running_with(&["plan"])), arrival(1), &at(10));
    opened_before.apply_change_step(&read(1, running_with(&["review"])), arrival(1), &at(20));
    let mut opened_again = project();
    opened_again.keep_steps(Some(&opened_before.kept_steps));
    assert_eq!(opened_again.kept_steps, opened_before.kept_steps);
    assert_ne!(opened_again.kept_steps, KeptSteps::default());
    let mut nothing_kept = project();
    nothing_kept.keep_steps(None);
    assert_eq!(nothing_kept.kept_steps, KeptSteps::default());
}
