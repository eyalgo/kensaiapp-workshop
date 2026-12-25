//! The tests of the header's words and the title through a loss: they are the words the header
//! read just before it, marked old, and they never move during it (CP-612 to CP-615, CP-619).

use super::*;
use crate::domain::{ReadingChanges, StateKind};

const LOST_AT: &str = "14:09";

fn withdrawn_walks() -> Offers {
    Offers {
        walk_states: false,
        ..everything_offered()
    }
}

/// `project` as a loss leaves it when it began with `listing` in force.
fn lost_with(mut project: OpenProject, listing: Offers) -> OpenProject {
    project.reading_changes = ReadingChanges::baseline(listing, None);
    project.lose(&at(30, LOST_AT));
    project
}

/// A walk is running, the reading is withdrawn while connected, and then the server is lost.
fn withdrawn_then_lost() -> OpenProject {
    let mut project = running_walk();
    project.reading_changes = ReadingChanges::baseline(everything_offered(), None);
    project.reading_changes.take(withdrawn_walks());
    project.lose(&at(30, LOST_AT));
    project
}

fn title_with(template: &str) -> String {
    words::fill(template, &[(words::PROJECT_NAME, "tracker18")])
}

fn lost_screen(project: &OpenProject) -> ProjectScreen {
    project_screen(project, Offers::default())
}

fn held_answer_with_no_walk_running() -> OpenProject {
    let mut project = project();
    project.walk_states = held(
        walks(vec![walk(WalkKind::Change, WalkCase::Ended)]),
        10,
        "14:05",
    );
    project
}

/// Every lost project the header's rule tells apart, with the words it must keep.
fn every_case() -> Vec<(&'static str, OpenProject)> {
    vec![
        ("withdrawn, then lost", withdrawn_then_lost()),
        (
            "still listed at the loss",
            lost_with(running_walk(), everything_offered()),
        ),
        (
            "listed, no answer",
            lost_with(project(), everything_offered()),
        ),
        (
            "listed, no walk running",
            lost_with(held_answer_with_no_walk_running(), everything_offered()),
        ),
        (
            "opened while not listed",
            lost_with(running_walk(), withdrawn_walks()),
        ),
    ]
}

#[test]
fn a_walk_held_as_running_then_withdrawn_then_lost_keeps_state_cannot_be_shown_yet_old() {
    let screen = lost_screen(&withdrawn_then_lost());
    assert_eq!(screen.state, words::STATE_CANNOT_BE_SHOWN);
    assert_eq!(screen.old.as_deref(), Some(words::OLD));
    assert_eq!(
        screen.title,
        title_with(words::TITLE_PROJECT_CANNOT_BE_SHOWN_OLD)
    );
}

#[test]
fn a_walk_held_as_running_and_still_listed_at_the_loss_keeps_walk_running_old() {
    let screen = lost_screen(&lost_with(running_walk(), everything_offered()));
    assert_eq!(screen.state, words::STATE_WALK_RUNNING);
    assert_eq!(screen.old.as_deref(), Some(words::OLD));
    assert_eq!(
        screen.title,
        title_with(words::TITLE_PROJECT_WALK_RUNNING_OLD)
    );
}

#[test]
fn a_walks_reading_listed_with_no_answer_at_the_loss_keeps_state_cannot_be_shown_yet_old() {
    let screen = lost_screen(&lost_with(project(), everything_offered()));
    assert_eq!(screen.state, words::STATE_CANNOT_BE_SHOWN);
    assert_eq!(screen.old.as_deref(), Some(words::OLD));
}

#[test]
fn a_walks_answer_reading_no_walk_running_at_the_loss_keeps_state_cannot_be_shown_yet_old() {
    let lost = lost_with(held_answer_with_no_walk_running(), everything_offered());
    let screen = lost_screen(&lost);
    assert_eq!(screen.state, words::STATE_CANNOT_BE_SHOWN);
    assert_eq!(screen.old.as_deref(), Some(words::OLD));
}

#[test]
fn a_project_opened_while_the_reading_was_not_listed_then_lost_keeps_state_cannot_be_shown_yet_old()
{
    let lost = lost_with(running_walk(), withdrawn_walks());
    let screen = lost_screen(&lost);
    assert_eq!(screen.state, words::STATE_CANNOT_BE_SHOWN);
    assert_eq!(screen.old.as_deref(), Some(words::OLD));
}

#[test]
fn while_lost_the_state_kind_keeps_the_kind_of_the_words_it_keeps() {
    let still_listed = lost_screen(&lost_with(running_walk(), everything_offered()));
    assert_eq!(still_listed.state, words::STATE_WALK_RUNNING);
    assert_eq!(still_listed.state_kind, StateKind::WalkRunning);

    for (name, project) in every_case() {
        let screen = lost_screen(&project);
        assert_eq!(
            screen.state_kind == StateKind::WalkRunning,
            screen.state == words::STATE_WALK_RUNNING,
            "{name}: {}",
            screen.state
        );
    }
    let no_walks = lost_screen(&lost_with(project(), everything_offered()));
    assert_eq!(no_walks.state_kind, StateKind::Other);
}

#[test]
fn the_words_stay_whatever_the_core_lists_while_the_project_is_lost() {
    for (case, lost) in every_case() {
        let base = lost_screen(&lost);
        for offers in [everything_offered(), withdrawn_walks(), Offers::default()] {
            let screen = project_screen(&lost, offers);
            assert_eq!(screen.state, base.state, "{case}: {offers:?}");
            assert_eq!(screen.title, base.title, "{case}: {offers:?}");
            assert_eq!(screen.old, base.old, "{case}: {offers:?}");
        }
    }
}

#[test]
fn the_header_and_the_title_never_read_resting_or_not_read_yet_while_lost() {
    for (case, lost) in every_case() {
        let screen = lost_screen(&lost);
        for text in [&screen.state, &screen.title] {
            assert!(
                !text.contains("Resting") && !text.contains("Not read yet"),
                "{case}: {text}"
            );
        }
    }
}

#[test]
fn a_walks_reading_not_listed_at_the_loss_gives_no_answer_and_no_unread_state() {
    let screen = lost_screen(&withdrawn_then_lost());
    assert!(!screen.state_from_answer);
    assert!(!screen.state_unread);
    let never_answered = lost_screen(&lost_with(project(), withdrawn_walks()));
    assert!(!never_answered.state_from_answer);
    assert!(!never_answered.state_unread);
}

#[test]
fn running_now_still_holds_the_walk_marked_old_beside_a_header_that_cannot_be_shown_yet() {
    let screen = lost_screen(&withdrawn_then_lost());
    assert_eq!(screen.state, words::STATE_CANNOT_BE_SHOWN);
    let held_walk = |screen: &ProjectScreen| {
        part_lines(screen, PartKey::Running)
            .into_iter()
            .find(|line| line.key == "walk-0")
            .expect("the held walk is still drawn")
    };
    let kept = held_walk(&screen);
    assert!(kept.old.is_some(), "the held walk is marked old: {kept:?}");
    let listed = lost_screen(&lost_with(running_walk(), everything_offered()));
    assert_eq!(kept, held_walk(&listed), "as where the header kept it");
}
