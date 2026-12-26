//! The tests of the project state, its old mark, the title, and the five parts in order.

use super::*;
use crate::domain::StateKind;
use crate::domain::{Answered, Source};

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
fn the_state_kind_is_walk_running_exactly_when_the_state_reads_walk_running() {
    let mut lost = running_walk();
    lost.walk_states.old = true;
    let cases = [
        (screen_of(&running_walk()), StateKind::WalkRunning),
        (screen_of(&lost), StateKind::WalkRunning),
        (screen_of(&project()), StateKind::Other),
        (
            project_screen(&running_walk(), Offers::default()),
            StateKind::Other,
        ),
        (
            project_screen(&project(), Offers::default()),
            StateKind::Other,
        ),
        (screen_of(&walked_no_one()), StateKind::Other),
    ];
    for (screen, kind) in cases {
        assert_eq!(screen.state_kind, kind, "{}", screen.state);
        assert_eq!(
            screen.state == words::STATE_WALK_RUNNING,
            kind == StateKind::WalkRunning,
            "{}",
            screen.state
        );
    }
}

fn walked_no_one() -> OpenProject {
    let mut none_running = project();
    none_running.walk_states = held(
        walks(vec![walk(WalkKind::Walk, WalkCase::Ended)]),
        10,
        "14:05",
    );
    none_running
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

/// The project as the same project opened again leaves it: its journey was read, and no
/// walk-states answer is held.
fn opened_again() -> OpenProject {
    let mut project = project();
    project.journey = held(journey_of(3), 10, "14:05");
    project
}

fn without_walk_states() -> Offers {
    Offers {
        walk_states: false,
        ..everything_offered()
    }
}

#[test]
fn a_lost_server_marks_the_header_and_the_title_old_with_no_walks_reading_held() {
    // CP-595: "While the journey server is lost, ... the header keeps its words marked old".
    // CP-90: the title takes the header's words, "the old mark included".
    let mut lost = opened_again();
    lost.lose(&at(30, "14:09"));
    for offers in [
        everything_offered(),
        without_walk_states(),
        Offers::default(),
    ] {
        let screen = project_screen(&lost, offers);
        assert_eq!(screen.state, words::STATE_CANNOT_BE_SHOWN);
        assert_eq!(screen.old.as_deref(), Some(words::OLD), "{offers:?}");
        assert_eq!(
            screen.title,
            words::fill(
                words::TITLE_PROJECT_CANNOT_BE_SHOWN_OLD,
                &[(words::PROJECT_NAME, "tracker18")]
            ),
            "{offers:?}"
        );
    }
}

#[test]
fn a_server_not_lost_marks_nothing_old_while_the_walks_reading_is_unread_or_withdrawn() {
    let mut held_before_the_withdrawal = opened_again();
    held_before_the_withdrawal.walk_states = held(walks(vec![]), 10, "14:05");
    held_before_the_withdrawal.walk_states.old = true;
    for (project, offers) in [
        (opened_again(), everything_offered()),
        (opened_again(), without_walk_states()),
        (held_before_the_withdrawal, without_walk_states()),
    ] {
        let screen = project_screen(&project, offers);
        assert_eq!(screen.state, words::STATE_CANNOT_BE_SHOWN);
        assert_eq!(screen.old, None, "{offers:?}");
        assert_eq!(
            screen.title,
            words::fill(
                words::TITLE_PROJECT_CANNOT_BE_SHOWN,
                &[(words::PROJECT_NAME, "tracker18")]
            ),
            "{offers:?}"
        );
    }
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
fn a_lost_server_names_the_instance_and_the_last_read_time() {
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
    assert_eq!(
        screen_of(&project).lost.as_deref(),
        Some(
            "ka-desk can't reach KensaiApp's journey server for \"inst\". This screen was last read at 14:07."
        )
    );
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
    assert_eq!(
        screen.reading_again.as_deref(),
        Some("Reading again. KensaiApp's journey server for \"inst\" is connected.")
    );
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

fn group(part: PartKey, source: Source, keys: &[&str]) -> Answered {
    Answered {
        part,
        source,
        keys: keys.iter().map(|key| key.to_string()).collect(),
        held_back: Vec::new(),
    }
}

/// Every reading answered: no change in flight, the given walks and a journey with one open
/// station.
fn all_read(list: Vec<Walk>) -> OpenProject {
    let mut project = project();
    project.change_step = held(change(ChangeStatus::NothingPending, None, &[]), 10, "14:05");
    project.walk_states = held(walks(list), 10, "14:05");
    let mut journey = journey_of(3);
    journey.open_stations = vec![OpenStation {
        name: "Walk it".into(),
        path: "/work/inst/walk-it.md".into(),
        reached_when: None,
    }];
    project.journey = held(journey, 10, "14:05");
    project
}

fn groups_of_a_walking_project() -> Vec<Answered> {
    vec![
        group(PartKey::Running, Source::ChangeStep, &["change"]),
        group(PartKey::Running, Source::WalkStates, &["walk-0"]),
        group(PartKey::Running, Source::Running, &[]),
        group(PartKey::Stands, Source::Journey, &["open-0", "seed"]),
        group(PartKey::Walked, Source::Journey, &["count"]),
    ]
}

fn walking_with_a_change() -> OpenProject {
    let mut project = all_read(vec![walk(WalkKind::Walk, WalkCase::Running)]);
    project.change_step = held(
        change(ChangeStatus::Running, Some("first"), &[("plan", "a")]),
        10,
        "14:05",
    );
    project
}

#[test]
fn each_answer_names_the_lines_it_drew_in_each_part() {
    assert_eq!(
        screen_of(&walking_with_a_change()).answered,
        groups_of_a_walking_project()
    );
}

#[test]
fn a_reading_that_answered_with_no_line_still_has_its_group() {
    let walking = screen_of(&all_read(vec![walk(WalkKind::Walk, WalkCase::Running)]));
    assert_eq!(
        walking.answered[..3],
        [
            group(PartKey::Running, Source::ChangeStep, &[]),
            group(PartKey::Running, Source::WalkStates, &["walk-0"]),
            group(PartKey::Running, Source::Running, &[]),
        ]
    );
}

#[test]
fn the_nothing_is_running_line_belongs_to_the_running_group() {
    let resting = screen_of(&all_read(vec![]));
    assert_eq!(
        resting.answered[..3],
        [
            group(PartKey::Running, Source::ChangeStep, &[]),
            group(PartKey::Running, Source::WalkStates, &[]),
            group(PartKey::Running, Source::Running, &["nothing"]),
        ]
    );
}

#[test]
fn a_reading_not_shown_unread_or_unreachable_has_no_group() {
    assert_eq!(screen_of(&project()).answered, vec![]);
    assert_eq!(
        project_screen(&walking_with_a_change(), Offers::default()).answered,
        vec![]
    );

    let mut never_reached = project();
    never_reached.lost_since = Some(at(30, "14:09"));
    assert_eq!(screen_of(&never_reached).answered, vec![]);

    let mut returning = walking_with_a_change();
    returning.journey_returning = true;
    assert_eq!(
        screen_of(&returning).answered,
        groups_of_a_walking_project()[..3]
    );
}

#[test]
fn a_lost_server_with_held_answers_still_names_its_groups() {
    let mut lost = walking_with_a_change();
    lost.lost_since = Some(at(30, "14:09"));
    lost.walks_listed_at_loss = true;
    let screen = project_screen(&lost, Offers::default());
    assert_eq!(screen.answered, groups_of_a_walking_project());
    assert!(screen.state_from_answer);
}

#[test]
fn the_state_words_come_from_an_answer_only_while_walk_states_has_one() {
    assert!(screen_of(&running_walk()).state_from_answer);
    assert!(screen_of(&all_read(vec![])).state_from_answer);
    assert!(!project_screen(&running_walk(), Offers::default()).state_from_answer);
    assert!(!screen_of(&project()).state_from_answer);
}

#[test]
fn the_state_is_unread_while_the_walk_states_reading_is_offered_and_has_not_answered() {
    let screen = screen_of(&project());
    assert!(screen.state_unread);
    assert!(!screen.state_from_answer);
}

#[test]
fn the_state_is_not_unread_once_the_reading_is_answered() {
    let screen = screen_of(&running_walk());
    assert!(!screen.state_unread);
    assert!(screen.state_from_answer);
}

#[test]
fn the_state_is_not_unread_when_the_reading_is_not_offered() {
    assert!(!project_screen(&project(), Offers::default()).state_unread);
    assert!(!project_screen(&running_walk(), Offers::default()).state_unread);
}

#[test]
fn the_state_is_not_unread_when_the_reading_is_unusable_with_nothing_held() {
    let mut unusable = project();
    unusable.walk_states.unusable = true;
    let screen = screen_of(&unusable);
    assert!(!screen.state_unread);
    assert!(!screen.state_from_answer);
    assert_eq!(screen.state, words::STATE_CANNOT_BE_SHOWN);
}
