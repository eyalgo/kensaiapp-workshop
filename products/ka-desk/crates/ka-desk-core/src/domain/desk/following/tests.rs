use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, mpsc};
use std::time::Duration;

use super::super::Desk;
use super::super::tests::{Mocks, loaded, settled};
use super::FOLLOW_INTERVAL;
use crate::domain::{
    Answer, Body, ChangeStatus, ChangeStep, Command, CopyTarget, Failure, Generation, Journey,
    JourneyChange, LastOpen, LossCause, Offered, Offers, OpenProject, Outcome, PartKey, Presence,
    Reading, Reply, SeedState, Setting, WalkStates, words,
};
use crate::ports::{Moment, SettingRead};

const CORE: &str = "/core";

fn moment(seconds: u64) -> Moment {
    Moment {
        since_start: Duration::from_secs(seconds),
        clock_time: format!("t{seconds}"),
    }
}

/// The clock moves one second at each look.
fn counting_clock(mocks: &mut Mocks) {
    let seconds = AtomicU64::new(0);
    mocks
        .clock
        .expect_now()
        .returning(move || moment(seconds.fetch_add(1, Ordering::SeqCst) + 1));
}

fn connected(generation: u64, journey: bool, change_step: bool, walk_states: bool) -> Offered {
    Offered::Connected {
        generation: Generation(generation),
        offers: Offers {
            journey,
            change_step,
            walk_states,
        },
    }
}

fn all_offered(generation: u64) -> Offered {
    connected(generation, true, true, true)
}

fn journey() -> Journey {
    Journey {
        seed: SeedState::NotPicked,
        trail_entries: 3,
        open_stations: vec![],
    }
}

fn change_step() -> ChangeStep {
    ChangeStep {
        state_file: "/work/state.json".into(),
        status: ChangeStatus::NothingPending,
        change: None,
        steps: vec![],
    }
}

fn walk_states() -> WalkStates {
    WalkStates { walks: vec![] }
}

fn read<T>(generation: u64, value: T) -> Answer<T> {
    Answer::Read {
        generation: Generation(generation),
        value,
    }
}

fn last_open(instance: &str, project: &str) -> LastOpen {
    LastOpen {
        instance: PathBuf::from(instance),
        project: project.into(),
    }
}

/// A desk whose first look ended with each folder present and its core found.
fn looked(mocks: Mocks, read: SettingRead) -> Desk {
    let desk = settled(mocks, read);
    desk.update(|session| {
        for listed in session.instances_mut() {
            listed.found_core = Some(PathBuf::from(CORE));
        }
    });
    desk
}

/// A desk with the project open on `/a`, as a press would leave it.
fn with_open_project(mocks: Mocks, folders: &[&str]) -> Desk {
    let desk = looked(mocks, loaded(folders));
    desk.update(|session| {
        session.project = Some(OpenProject::new(1, PathBuf::from("/a"), "tracker18".into()));
    });
    desk
}

fn reopening(mocks: Mocks, folders: &[&str], last: Option<LastOpen>) -> Desk {
    let read = SettingRead::Loaded(Setting {
        instances: folders
            .iter()
            .map(|f| super::super::tests::entry(f, None))
            .collect(),
        last_open: last,
    });
    looked(mocks, read)
}

fn project_of(desk: &Desk) -> Option<OpenProject> {
    desk.lock().session.project.clone()
}

fn at(call: &crate::domain::ReadingAt, instance: &str, project: &str) -> bool {
    call.instance == Path::new(instance) && call.project == project && call.core == Path::new(CORE)
}

#[test]
fn the_tick_does_nothing_until_the_first_look_has_ended() {
    let desk = Mocks::new().reading(loaded(&["/a"])).open();
    desk.follow_once();
    assert!(project_of(&desk).is_none());
}

#[test]
fn the_tick_reads_the_open_projects_three_offered_readings_and_no_other_project() {
    let mut mocks = Mocks::new();
    counting_clock(&mut mocks);
    mocks
        .journey
        .expect_offers()
        .times(1)
        .returning(|_, _| all_offered(1));
    let mut sequence = mockall::Sequence::new();
    mocks
        .journey
        .expect_read_journey()
        .times(1)
        .in_sequence(&mut sequence)
        .withf(|call| at(call, "/a", "tracker18"))
        .returning(|_| read(1, journey()));
    mocks
        .journey
        .expect_read_change_step()
        .times(1)
        .in_sequence(&mut sequence)
        .withf(|call| at(call, "/a", "tracker18"))
        .returning(|_| read(1, change_step()));
    mocks
        .journey
        .expect_read_walk_states()
        .times(1)
        .in_sequence(&mut sequence)
        .withf(|call| at(call, "/a", "tracker18"))
        .returning(|_| read(1, walk_states()));
    let desk = with_open_project(mocks, &["/a", "/b"]);
    desk.follow_once();
    let project = project_of(&desk).expect("the project stays open");
    assert_eq!(project.journey.value, Some(journey()));
    assert_eq!(project.change_step.value, Some(change_step()));
    assert_eq!(project.walk_states.value, Some(walk_states()));
}

#[test]
fn a_reading_not_offered_is_not_called() {
    let mut mocks = Mocks::new();
    counting_clock(&mut mocks);
    mocks
        .journey
        .expect_offers()
        .times(1)
        .returning(|_, _| connected(1, true, true, false));
    mocks
        .journey
        .expect_read_journey()
        .times(1)
        .returning(|_| read(1, journey()));
    mocks
        .journey
        .expect_read_change_step()
        .times(1)
        .returning(|_| read(1, change_step()));
    mocks.journey.expect_read_walk_states().never();
    let desk = with_open_project(mocks, &["/a"]);
    desk.follow_once();
    assert!(project_of(&desk).expect("open").walk_states.value.is_none());
}

#[test]
fn a_loss_marks_every_part_old_and_the_next_tick_starts_again() {
    let mut mocks = Mocks::new();
    counting_clock(&mut mocks);
    for generation in [1, 1, 2] {
        mocks
            .journey
            .expect_offers()
            .times(1)
            .returning(move |_, _| all_offered(generation));
    }
    mocks
        .journey
        .expect_read_journey()
        .times(1)
        .returning(|_| read(1, journey()));
    mocks
        .journey
        .expect_read_journey()
        .times(1)
        .returning(|_| Answer::Lost {
            cause: LossCause::Exited,
        });
    mocks
        .journey
        .expect_read_journey()
        .times(1)
        .returning(|_| read(2, journey()));
    mocks
        .journey
        .expect_read_change_step()
        .times(1)
        .returning(|_| read(1, change_step()));
    mocks
        .journey
        .expect_read_change_step()
        .times(1)
        .returning(|_| read(2, change_step()));
    mocks
        .journey
        .expect_read_walk_states()
        .times(1)
        .returning(|_| read(1, walk_states()));
    mocks
        .journey
        .expect_read_walk_states()
        .times(1)
        .returning(|_| read(2, walk_states()));
    mocks.logs(Failure::JourneyServerLost {
        core: PathBuf::from(CORE),
        instance: Some(PathBuf::from("/a")),
        project: Some("tracker18".into()),
        reading: Some(Reading::Journey),
        cause: LossCause::Exited,
    });
    let desk = with_open_project(mocks, &["/a"]);
    desk.follow_once();
    desk.follow_once();
    let lost = project_of(&desk).expect("open");
    assert!(lost.journey.old && lost.change_step.old && lost.walk_states.old);
    assert!(lost.lost_since.is_some());
    let Body::ProjectView { lost: line, .. } = desk.wait_for_view(None).body else {
        panic!("the project view stays");
    };
    assert!(line.is_some(), "the lost line shows");

    desk.follow_once();
    let back = project_of(&desk).expect("open");
    assert!(back.lost_since.is_none());
    assert!(back.is_reading_again());
    assert!(!back.journey.old && !back.change_step.old && !back.walk_states.old);
}

#[test]
fn one_offers_call_serves_two_instances_whose_canonical_cores_are_equal() {
    let mut mocks = Mocks::new();
    counting_clock(&mut mocks);
    mocks
        .journey
        .expect_offers()
        .times(1)
        .withf(|core, _| core == Path::new(CORE))
        .returning(|_, _| all_offered(1));
    let desk = looked(mocks, loaded(&["/a", "/b"]));
    desk.follow_once();
    assert!(
        desk.lock()
            .session
            .connections
            .is_connected(Path::new(CORE))
    );
}

#[test]
fn an_unchanged_view_is_not_published_again() {
    let mut mocks = Mocks::new();
    counting_clock(&mut mocks);
    mocks
        .journey
        .expect_offers()
        .times(2)
        .returning(|_, _| all_offered(1));
    mocks
        .journey
        .expect_read_journey()
        .times(2)
        .returning(|_| read(1, journey()));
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
    let desk = with_open_project(mocks, &["/a"]);
    desk.follow_once();
    let revision = desk.lock().revision;
    desk.follow_once();
    assert_eq!(
        desk.lock().revision,
        revision,
        "nothing changed, nothing published"
    );
}

#[test]
fn a_reading_again_ends_after_its_time_on_a_later_tick() {
    let mut mocks = Mocks::new();
    // Each tick asks the clock twice: once for the offers, once for the reading again.
    let times = [5u64, 5, 7, 7];
    let calls = AtomicU64::new(0);
    mocks.clock.expect_now().returning(move || {
        let index = calls.fetch_add(1, Ordering::SeqCst) as usize;
        moment(times[index.min(times.len() - 1)])
    });
    mocks
        .journey
        .expect_offers()
        .times(2)
        .returning(|_, _| connected(1, false, false, false));
    let desk = with_open_project(mocks, &["/a"]);
    desk.update(|session| {
        if let Some(project) = session.project.as_mut() {
            project.reading_again_until = Some(Duration::from_secs(6));
        }
    });
    desk.follow_once();
    assert!(project_of(&desk).expect("open").is_reading_again());
    desk.follow_once();
    assert!(!project_of(&desk).expect("open").is_reading_again());
}

#[test]
fn a_reopening_opens_the_last_project_with_no_press() {
    let mut mocks = Mocks::new();
    counting_clock(&mut mocks);
    mocks
        .journey
        .expect_offers()
        .times(1)
        .returning(|_, _| all_offered(1));
    mocks
        .journey
        .expect_read_journey()
        .times(1)
        .withf(|call| at(call, "/a", "tracker18"))
        .returning(|_| read(1, journey()));
    let desk = reopening(mocks, &["/a"], Some(last_open("/a", "tracker18")));
    desk.follow_once();
    let project = project_of(&desk).expect("the last project opened");
    assert_eq!(project.name, "tracker18");
    assert_eq!(
        desk.lock().session.setting().last_open,
        Some(last_open("/a", "tracker18"))
    );
}

#[test]
fn a_reopening_refused_keeps_the_list_with_an_empty_field_and_the_setting_unchanged() {
    let mut mocks = Mocks::new();
    counting_clock(&mut mocks);
    mocks
        .journey
        .expect_offers()
        .times(2)
        .returning(|_, _| all_offered(1));
    mocks
        .journey
        .expect_read_journey()
        .times(1)
        .returning(|_| Answer::Refused {
            generation: Generation(1),
            text: "No such project".into(),
        });
    mocks.logs(Failure::ProjectRefused {
        instance: PathBuf::from("/a"),
        project: "gone".into(),
    });
    let desk = reopening(mocks, &["/a"], Some(last_open("/a", "gone")));
    desk.follow_once();
    desk.follow_once();
    let Body::ProjectList { instances } = desk.wait_for_view(None).body else {
        panic!("the list stays the body");
    };
    let field = instances[0].field.clone().expect("the field");
    assert!(
        field.refusal.is_some(),
        "the refusal shows under the instance"
    );
    assert_eq!(
        desk.lock().session.setting().last_open,
        Some(last_open("/a", "gone")),
        "a refusal does not clear the selection"
    );
}

#[test]
fn a_reopening_for_an_unlisted_or_missing_instance_makes_no_reading() {
    let mut mocks = Mocks::new();
    counting_clock(&mut mocks);
    mocks
        .journey
        .expect_offers()
        .returning(|_, _| all_offered(1));
    let unlisted = reopening(mocks, &["/a"], Some(last_open("/gone", "tracker18")));
    unlisted.follow_once();
    assert!(project_of(&unlisted).is_none());

    let mut mocks = Mocks::new();
    counting_clock(&mut mocks);
    mocks
        .journey
        .expect_offers()
        .returning(|_, _| all_offered(1));
    let missing = reopening(mocks, &["/a", "/b"], Some(last_open("/b", "tracker18")));
    missing.update(|session| session.instances_mut()[1].presence = Presence::Missing);
    missing.follow_once();
    assert!(project_of(&missing).is_none());
}

#[test]
fn a_reopening_waits_while_tools_are_missing_and_reads_once_the_list_would_show() {
    // CP-71: "once the body would be the project list by CP-59, ka-desk reads that project".
    // While a tool is missing the body is the missing-tools screen (CP-59), so nothing is read.
    let mut mocks = Mocks::new();
    counting_clock(&mut mocks);
    mocks
        .journey
        .expect_offers()
        .returning(|_, _| all_offered(1));
    mocks
        .journey
        .expect_read_journey()
        .times(1)
        .withf(|call| at(call, "/a", "tracker18"))
        .returning(|_| read(1, journey()));
    let desk = reopening(mocks, &["/a"], Some(last_open("/a", "tracker18")));
    desk.update(|session| session.missing_tools = vec![crate::domain::Tool::Uv]);

    desk.follow_once();
    assert!(
        project_of(&desk).is_none(),
        "nothing is read behind the tools screen"
    );
    assert_eq!(desk.lock().session.pending_reopening(), None);

    desk.update(|session| session.missing_tools.clear());
    desk.follow_once();
    assert_eq!(
        project_of(&desk).map(|project| project.name),
        Some("tracker18".to_string())
    );
}

#[test]
fn a_reopening_while_the_server_cannot_be_reached_retries_each_tick_then_opens() {
    let mut mocks = Mocks::new();
    counting_clock(&mut mocks);
    for cause in [LossCause::DidNotStart, LossCause::NoAnswer] {
        mocks
            .journey
            .expect_offers()
            .times(1)
            .returning(move |_, _| Offered::Unreachable { cause });
    }
    mocks
        .journey
        .expect_offers()
        .times(1)
        .returning(|_, _| all_offered(1));
    mocks
        .journey
        .expect_read_journey()
        .times(1)
        .returning(|_| read(1, journey()));
    mocks.logs(Failure::JourneyServerDidNotStart {
        core: PathBuf::from(CORE),
        cause: LossCause::DidNotStart,
    });
    let desk = reopening(mocks, &["/a"], Some(last_open("/a", "tracker18")));
    desk.follow_once();
    desk.follow_once();
    assert!(project_of(&desk).is_none(), "still waiting for the server");
    desk.follow_once();
    assert!(
        project_of(&desk).is_some(),
        "it opens once the server answers"
    );
}

#[test]
fn removing_the_instance_of_a_pending_reopening_drops_it() {
    let mut mocks = Mocks::new();
    counting_clock(&mut mocks);
    mocks
        .journey
        .expect_offers()
        .times(1)
        .returning(|_, _| all_offered(1));
    mocks.journey.expect_read_journey().never();
    mocks.settings.expect_save().returning(|_| Ok(()));
    let desk = reopening(mocks, &["/a", "/b"], Some(last_open("/a", "tracker18")));
    desk.update(|session| session.start_reopening(PathBuf::from("/a")));
    assert_eq!(desk.remove_instance(Path::new("/a")), Outcome::Done);
    desk.follow_once();
    assert!(project_of(&desk).is_none());
}

#[test]
fn the_tick_reads_nothing_of_a_project_whose_same_reading_is_in_flight() {
    let (entered_tx, entered_rx) = mpsc::channel();
    let (go_tx, go_rx) = mpsc::channel::<()>();
    let mut mocks = Mocks::new();
    counting_clock(&mut mocks);
    mocks
        .journey
        .expect_offers()
        .times(1)
        .returning(|_, _| all_offered(1));
    mocks
        .journey
        .expect_read_journey()
        .times(1)
        .return_once(move |_| {
            entered_tx.send(()).ok();
            go_rx.recv().ok();
            read(1, journey())
        });
    mocks
        .journey
        .expect_read_change_step()
        .times(1)
        .returning(|_| read(1, change_step()));
    mocks
        .journey
        .expect_read_walk_states()
        .times(1)
        .returning(|_| read(1, walk_states()));
    mocks.settings.expect_save().returning(|_| Ok(()));
    let desk = with_open_project(mocks, &["/a"]);
    desk.update(|session| {
        session.connections.record(Path::new(CORE), &all_offered(1));
    });
    std::thread::scope(|scope| {
        let opening = scope.spawn(|| desk.open_project(Path::new("/a"), "tracker18"));
        entered_rx.recv().expect("the opening's read started");
        desk.follow_once();
        go_tx.send(()).expect("the read is waiting");
        opening.join().expect("the opening ended");
    });
}

#[test]
fn a_read_journey_expectation_that_blocks_until_a_second_threads_copy_path_returns_done() {
    let (entered_tx, entered_rx) = mpsc::channel();
    let (go_tx, go_rx) = mpsc::channel::<()>();
    let mut mocks = Mocks::new();
    counting_clock(&mut mocks);
    mocks
        .journey
        .expect_read_journey()
        .times(1)
        .return_once(move |_| {
            entered_tx.send(()).ok();
            go_rx.recv().ok();
            read(1, journey())
        });
    mocks
        .clipboard
        .expect_copy_text()
        .times(1)
        .returning(|_| Ok(()));
    mocks.settings.expect_save().returning(|_| Ok(()));
    let desk = looked(mocks, loaded(&["/a"]));
    desk.update(|session| {
        session.connections.record(Path::new(CORE), &all_offered(1));
    });
    std::thread::scope(|scope| {
        let opening = scope.spawn(|| desk.open_project(Path::new("/a"), "tracker18"));
        entered_rx.recv().expect("the opening's read started");
        let reply = desk.handle(Command::CopyPath {
            target: CopyTarget::KensaiappAddress,
        });
        assert_eq!(reply, Reply::Outcome(Outcome::Done));
        go_tx.send(()).expect("the read is waiting");
        opening.join().expect("the opening ended");
    });
}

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

/// The three readings answer as they always do, `times` times each, and `read_journey` only when
/// the test says how often it is called.
fn answer_every_reading(mocks: &mut Mocks, journey_times: usize, others_times: usize) {
    mocks
        .journey
        .expect_read_journey()
        .times(journey_times)
        .returning(|_| read(1, journey()));
    mocks
        .journey
        .expect_read_change_step()
        .times(others_times)
        .returning(|_| read(1, change_step()));
    mocks
        .journey
        .expect_read_walk_states()
        .times(others_times)
        .returning(|_| read(1, walk_states()));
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

/// A clock that reads whatever second the test last set, however often it is asked.
fn set_clock(mocks: &mut Mocks) -> Arc<AtomicU64> {
    let seconds = Arc::new(AtomicU64::new(0));
    let read = Arc::clone(&seconds);
    mocks
        .clock
        .expect_now()
        .returning(move || moment(read.load(Ordering::SeqCst)));
    seconds
}

/// The words of the published view's change line in *Where the project stands*.
fn stands_change_words(desk: &Desk) -> Option<String> {
    let Body::ProjectView { parts, .. } = desk.wait_for_view(None).body else {
        panic!("the project view stays the body");
    };
    parts
        .iter()
        .find(|part| part.key == PartKey::Stands)
        .and_then(|part| {
            part.lines
                .iter()
                .find(|line| matches!(line.key.as_str(), "changed-withdrawn" | "changed-back"))
        })
        .map(|line| line.text.clone())
}

// CP-439: "The time in them updates as a clock, and that update is not a change of state". The
// tick is what moves the time the change line is aged against, so the words move with it and are
// published, while the withdrawal keeps its own moment. The server offers no reading at all, so no
// answer lands to move that time: asking for the offers is what moves it (design § 3, Sub-job C).
#[test]
fn a_withdrawal_ages_as_the_ticks_pass_and_keeps_its_own_moment() {
    let mut mocks = Mocks::new();
    let clock = set_clock(&mut mocks);
    mocks
        .journey
        .expect_offers()
        .times(3)
        .returning(|_, _| connected(1, false, false, false));
    answer_every_reading(&mut mocks, 0, 0);
    let desk = with_open_project(mocks, &["/a"]);
    let aged = |seconds: u64, age: &str| {
        clock.store(seconds, Ordering::SeqCst);
        desk.follow_once();
        assert_eq!(
            stands_change_words(&desk),
            Some(words::fill(words::STANDS_WITHDRAWN, &[(words::AGE, age)])),
            "at {seconds} s"
        );
        assert_eq!(
            project_of(&desk).expect("open").journey_change,
            Some(JourneyChange::Withdrawn(moment(10))),
            "the change keeps the moment it happened"
        );
    };
    aged(10, words::AGE_JUST_NOW);
    aged(69, words::AGE_JUST_NOW);
    let revision = desk.lock().revision;
    aged(
        75,
        &words::fill(words::AGE_MINUTES, &[(words::AGE_COUNT, "1")]),
    );
    assert!(
        desk.lock().revision > revision,
        "the new words are published"
    );
}

// The design's Architect Review Notes: when the server is found again "the line comes back with
// its true age, or is replaced if the offer changed while the server was lost". A loss neither
// makes nor clears a mark (CP-439, Example 11), and a return is marked once its answer lands.
#[test]
fn a_server_lost_after_a_withdrawal_and_found_listing_read_journey_marks_the_return_once_answered()
{
    let mut mocks = Mocks::new();
    let clock = set_clock(&mut mocks);
    let generation = Arc::new(AtomicU64::new(1));
    mocks
        .journey
        .expect_offers()
        .times(1)
        .returning(|_, _| connected(1, false, true, true));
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
    let journey_generation = Arc::clone(&generation);
    mocks
        .journey
        .expect_read_journey()
        .times(1)
        .returning(move |_| read(journey_generation.load(Ordering::SeqCst), journey()));
    let step_generation = Arc::clone(&generation);
    mocks
        .journey
        .expect_read_change_step()
        .times(2)
        .returning(move |_| read(step_generation.load(Ordering::SeqCst), change_step()));
    let walks_generation = Arc::clone(&generation);
    mocks
        .journey
        .expect_read_walk_states()
        .times(2)
        .returning(move |_| read(walks_generation.load(Ordering::SeqCst), walk_states()));
    mocks.logs(Failure::JourneyServerLost {
        core: PathBuf::from(CORE),
        instance: None,
        project: None,
        reading: None,
        cause: LossCause::NoAnswer,
    });
    let desk = with_open_project(mocks, &["/a"]);

    clock.store(10, Ordering::SeqCst);
    desk.follow_once();
    clock.store(20, Ordering::SeqCst);
    desk.follow_once();
    let lost = project_of(&desk).expect("the project stays open");
    assert!(lost.lost_since.is_some());
    assert_eq!(
        lost.journey_change,
        Some(JourneyChange::Withdrawn(moment(10))),
        "a loss neither makes nor clears a mark"
    );

    generation.store(2, Ordering::SeqCst);
    clock.store(30, Ordering::SeqCst);
    desk.follow_once();
    let found = project_of(&desk).expect("the project stays open");
    assert!(found.lost_since.is_none());
    assert!(found.journey_offered && !found.journey_returning);
    assert_eq!(found.journey_change, Some(JourneyChange::Back(moment(30))));
    assert_eq!(found.journey.value, Some(journey()));
}
