//! The tests of a withdrawal: its age as the ticks pass, and a lost server found again after one.

use super::*;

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
