//! The tests of the follow interval, a server that cannot be asked, and a reading the server withdraws and lists again.

use super::*;
use crate::domain::StateKind;
use crate::ports::{Walk, WalkCase, WalkKind};

#[test]
fn follow_pauses_for_the_interval_after_each_tick() {
    assert_eq!(FOLLOW_INTERVAL, Duration::from_millis(500));
    let mut mocks = Mocks::new();
    counting_clock(&mut mocks);
    let pauses = Arc::new(AtomicU64::new(0));
    let counted = Arc::clone(&pauses);
    mocks.clock.expect_pause().returning(move |length| {
        assert_eq!(length, FOLLOW_INTERVAL, "each pause is the interval");
        // `follow` never returns, so the second pause is the way out: it unwinds.
        assert!(
            counted.fetch_add(1, Ordering::SeqCst) < 1,
            "a second pause ends the test"
        );
    });
    let desk = looked(mocks, loaded(&[]));
    let ended = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| desk.follow()));
    assert!(
        ended.is_err(),
        "follow ends only by the second pause unwinding"
    );
    assert_eq!(
        pauses.load(Ordering::SeqCst),
        2,
        "one tick, then a pause, twice"
    );
}

#[test]
fn a_server_that_cannot_be_asked_marks_the_open_project_lost_and_the_next_answer_recovers_it() {
    let mut mocks = Mocks::new();
    counting_clock(&mut mocks);
    mocks
        .journey
        .expect_offers()
        .times(1)
        .returning(|_, _| all_offered(1));
    mocks
        .journey
        .expect_offers()
        .times(1)
        .returning(|_, _| Offered::Unreachable {
            cause: LossCause::NoAnswer,
        });
    mocks
        .journey
        .expect_offers()
        .times(1)
        .returning(|_, _| all_offered(2));
    mocks
        .journey
        .expect_read_journey()
        .times(1)
        .returning(|_| read(1, journey()));
    mocks
        .journey
        .expect_read_journey()
        .times(1)
        .returning(|_| read(2, journey()));
    mocks
        .journey
        .expect_read_change_step()
        .times(2)
        .returning(|_| read(1, change_step()));
    mocks
        .journey
        .expect_read_walk_states()
        .times(2)
        .returning(|_| read(1, walk_states()));
    mocks.logs(Failure::JourneyServerLost {
        core: PathBuf::from(CORE),
        instance: None,
        project: None,
        reading: None,
        cause: LossCause::NoAnswer,
    });
    let desk = with_open_project(mocks, &["/a"]);
    desk.follow_once();
    desk.follow_once();
    let lost = project_of(&desk).expect("open");
    assert!(lost.lost_since.is_some());
    assert!(lost.journey.old);

    desk.follow_once();
    let back = project_of(&desk).expect("open");
    assert!(back.lost_since.is_none() && back.is_reading_again());
}

#[test]
fn a_tick_whose_offers_drop_read_journey_sends_no_read_journey_call_and_marks_the_project_withdrawn()
 {
    let mut mocks = Mocks::new();
    counting_clock(&mut mocks);
    mocks
        .journey
        .expect_offers()
        .times(1)
        .returning(|_, _| all_offered(1));
    mocks
        .journey
        .expect_offers()
        .times(1)
        .returning(|_, _| connected(1, false, true, true));
    answer_every_reading(&mut mocks, 1, 2);
    let desk = with_open_project(mocks, &["/a"]);
    desk.follow_once();
    desk.follow_once();
    let project = project_of(&desk).expect("the project stays open");
    assert!(!project.journey_offered);
    let Some(JourneyChange::Withdrawn(moment)) = project.journey_change else {
        panic!("the project is marked withdrawn");
    };
    // The first tick looks at the clock four times (the offers, then each reading), so the
    // second tick's offers are asked at the fifth moment.
    assert_eq!(moment, self::moment(5), "at that tick's moment");
}

#[test]
fn a_later_tick_that_lists_read_journey_again_reads_it_in_the_same_tick_and_marks_the_project_back()
{
    let mut mocks = Mocks::new();
    counting_clock(&mut mocks);
    for journey in [true, false, true] {
        mocks
            .journey
            .expect_offers()
            .times(1)
            .returning(move |_, _| connected(1, journey, true, true));
    }
    answer_every_reading(&mut mocks, 2, 3);
    let desk = with_open_project(mocks, &["/a"]);
    for _ in 0..3 {
        desk.follow_once();
    }
    let project = project_of(&desk).expect("the project stays open");
    assert!(project.journey_offered && !project.journey_returning);
    assert!(matches!(
        project.journey_change,
        Some(JourneyChange::Back(_))
    ));
    assert_eq!(project.journey.value, Some(journey()));
}

#[test]
fn a_server_that_cannot_be_asked_and_then_lists_read_journey_marks_no_change() {
    let mut mocks = Mocks::new();
    counting_clock(&mut mocks);
    mocks
        .journey
        .expect_offers()
        .times(1)
        .returning(|_, _| all_offered(1));
    mocks
        .journey
        .expect_offers()
        .times(1)
        .returning(|_, _| Offered::Unreachable {
            cause: LossCause::NoAnswer,
        });
    mocks
        .journey
        .expect_offers()
        .times(1)
        .returning(|_, _| all_offered(2));
    answer_every_reading(&mut mocks, 2, 2);
    mocks.logs(Failure::JourneyServerLost {
        core: PathBuf::from(CORE),
        instance: None,
        project: None,
        reading: None,
        cause: LossCause::NoAnswer,
    });
    let desk = with_open_project(mocks, &["/a"]);
    for _ in 0..3 {
        desk.follow_once();
    }
    let project = project_of(&desk).expect("the project stays open");
    assert_eq!(project.journey_change, None);
    assert!(project.journey_offered && !project.journey_returning);
}

#[test]
fn a_tick_with_no_project_open_makes_no_clock_call_for_the_offers() {
    let mut mocks = Mocks::new();
    mocks
        .journey
        .expect_offers()
        .times(1)
        .returning(|_, _| all_offered(1));
    let desk = looked(mocks, loaded(&["/a"]));
    desk.follow_once();
    assert!(project_of(&desk).is_none());
}

#[test]
fn an_offers_answer_from_another_core_leaves_the_open_project_untouched() {
    let mut mocks = Mocks::new();
    counting_clock(&mut mocks);
    mocks
        .journey
        .expect_offers()
        .times(1)
        .withf(|core, _| core == Path::new("/other"))
        .returning(|_, _| connected(1, false, true, true));
    let desk = with_open_project(mocks, &["/a", "/b"]);
    desk.update(|session| {
        for listed in session.instances_mut() {
            let core = (listed.entry.folder == Path::new("/b")).then(|| PathBuf::from("/other"));
            listed.found_core = core;
        }
    });
    desk.follow_once();
    let project = project_of(&desk).expect("the project stays open");
    assert!(project.journey_offered);
    assert_eq!(project.journey_change, None);
    assert_eq!(project.seen_at, None);
}

fn running_walks() -> WalkStates {
    WalkStates {
        walks: vec![Walk {
            kind: WalkKind::Walk,
            state_file: "/work/state.json".into(),
            case: WalkCase::Running,
            steps: vec![],
        }],
    }
}

/// Every reading answers `times` times as the newest server process, with a walk running.
fn answer_with_a_walk_running(mocks: &mut Mocks, journey: usize, change_step: usize, walks: usize) {
    mocks
        .journey
        .expect_read_journey()
        .times(journey)
        .returning(|_| read(2, self::journey()));
    mocks
        .journey
        .expect_read_change_step()
        .times(change_step)
        .returning(|_| read(2, self::change_step()));
    mocks
        .journey
        .expect_read_walk_states()
        .times(walks)
        .returning(|_| read(2, running_walks()));
}

fn offers_in_turn(mocks: &mut Mocks, offered: Vec<fn() -> Offered>) {
    for offer in offered {
        mocks
            .journey
            .expect_offers()
            .times(1)
            .returning(move |_, _| offer());
    }
}

fn walk_listing_withdrawn() -> Offered {
    connected(1, true, true, false)
}

fn walk_listing_withdrawn_again() -> Offered {
    connected(2, true, true, false)
}

fn unreachable() -> Offered {
    Offered::Unreachable {
        cause: LossCause::NoAnswer,
    }
}

fn server_lost() -> Failure {
    Failure::JourneyServerLost {
        core: PathBuf::from(CORE),
        instance: None,
        project: None,
        reading: None,
        cause: LossCause::NoAnswer,
    }
}

/// The published header: the window title, the state words and the old mark.
fn header_of(desk: &Desk) -> (String, String, Option<String>) {
    let view = desk.wait_for_view(None);
    let Body::ProjectView { state, old, .. } = view.body else {
        panic!("the project view stays the body");
    };
    (view.title, state, old)
}

fn cannot_be_shown_old() -> (String, String, Option<String>) {
    (
        words::fill(
            words::TITLE_PROJECT_CANNOT_BE_SHOWN_OLD,
            &[(words::PROJECT_NAME, "tracker18")],
        ),
        words::STATE_CANNOT_BE_SHOWN.to_string(),
        Some(words::OLD.to_string()),
    )
}

/// The published state words and the kind beside them.
fn state_and_kind_of(desk: &Desk) -> (String, StateKind) {
    let view = desk.wait_for_view(None);
    let Body::ProjectView {
        state, state_kind, ..
    } = view.body
    else {
        panic!("the project view stays the body");
    };
    (state, state_kind)
}

#[test]
fn the_published_state_kind_is_walk_running_exactly_while_the_words_read_walk_running() {
    let mut mocks = Mocks::new();
    counting_clock(&mut mocks);
    let mut turns: Vec<fn() -> Offered> = vec![|| all_offered(1), walk_listing_withdrawn];
    turns.extend([unreachable as fn() -> Offered; 4]);
    offers_in_turn(&mut mocks, turns);
    answer_with_a_walk_running(&mut mocks, 2, 2, 1);
    mocks.logs(server_lost());
    let desk = with_open_project(mocks, &["/a"]);
    let running = (
        words::STATE_WALK_RUNNING.to_string(),
        StateKind::WalkRunning,
    );
    let other = (words::STATE_CANNOT_BE_SHOWN.to_string(), StateKind::Other);
    desk.follow_once();
    assert_eq!(state_and_kind_of(&desk), running, "a walk running");
    desk.follow_once();
    assert_eq!(state_and_kind_of(&desk), other, "the walks withdrawn");
    for tick in 1..=4 {
        desk.follow_once();
        assert_eq!(state_and_kind_of(&desk), other, "lost tick {tick}");
    }
}

#[test]
fn a_withdrawal_then_a_loss_over_ticks_reads_state_cannot_be_shown_yet_old_and_stays() {
    let mut mocks = Mocks::new();
    counting_clock(&mut mocks);
    let mut turns: Vec<fn() -> Offered> = vec![|| all_offered(1), walk_listing_withdrawn];
    turns.extend([unreachable as fn() -> Offered; 4]);
    offers_in_turn(&mut mocks, turns);
    answer_with_a_walk_running(&mut mocks, 2, 2, 1);
    mocks.logs(server_lost());
    let desk = with_open_project(mocks, &["/a"]);
    desk.follow_once();
    assert_eq!(header_of(&desk).1, words::STATE_WALK_RUNNING);
    desk.follow_once();
    assert_eq!(header_of(&desk).1, words::STATE_CANNOT_BE_SHOWN);
    desk.follow_once();
    assert_eq!(header_of(&desk), cannot_be_shown_old(), "at the loss");
    for tick in 1..=3 {
        desk.follow_once();
        assert_eq!(header_of(&desk), cannot_be_shown_old(), "lost tick {tick}");
    }
}

#[test]
fn a_server_that_answers_again_after_a_withdrawal_and_a_loss_follows_the_readings() {
    let mut mocks = Mocks::new();
    counting_clock(&mut mocks);
    let turns: Vec<fn() -> Offered> = vec![
        || all_offered(1),
        walk_listing_withdrawn,
        unreachable,
        || all_offered(2),
    ];
    offers_in_turn(&mut mocks, turns);
    answer_with_a_walk_running(&mut mocks, 3, 3, 2);
    mocks.logs(server_lost());
    let desk = with_open_project(mocks, &["/a"]);
    for _ in 0..3 {
        desk.follow_once();
    }
    assert_eq!(header_of(&desk), cannot_be_shown_old());
    desk.follow_once();
    let (title, state, old) = header_of(&desk);
    assert_eq!(state, words::STATE_WALK_RUNNING);
    assert_eq!(old, None, "the loss ended with the first usable answer");
    assert_eq!(
        title,
        words::fill(
            words::TITLE_PROJECT_WALK_RUNNING,
            &[(words::PROJECT_NAME, "tracker18")]
        )
    );
}

#[test]
fn a_withdrawal_made_while_connected_then_a_second_loss_keeps_state_cannot_be_shown_yet_old() {
    let mut mocks = Mocks::new();
    counting_clock(&mut mocks);
    let turns: Vec<fn() -> Offered> = vec![
        || all_offered(1),
        unreachable,
        || all_offered(2),
        walk_listing_withdrawn_again,
        unreachable,
    ];
    offers_in_turn(&mut mocks, turns);
    answer_with_a_walk_running(&mut mocks, 3, 3, 2);
    mocks.logs(server_lost());
    mocks.logs(server_lost());
    let desk = with_open_project(mocks, &["/a"]);
    desk.follow_once();
    desk.follow_once();
    assert_eq!(
        header_of(&desk).1,
        words::STATE_WALK_RUNNING,
        "the first loss, listed"
    );
    desk.follow_once();
    desk.follow_once();
    assert_eq!(header_of(&desk).1, words::STATE_CANNOT_BE_SHOWN);
    desk.follow_once();
    assert_eq!(header_of(&desk), cannot_be_shown_old(), "the second loss");
}
