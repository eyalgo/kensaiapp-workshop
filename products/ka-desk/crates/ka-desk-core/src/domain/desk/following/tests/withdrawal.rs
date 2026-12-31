//! The tests of a withdrawal: its age as the ticks pass, and a lost server found again after one.

use super::*;
use crate::domain::Line;
use std::sync::Mutex;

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

/// The server the tick asks: what it lists next, with `None` for no answer at all.
struct Server {
    listing: Mutex<Option<(bool, bool, bool)>>,
    generation: AtomicU64,
}

impl Server {
    fn serve(&self, listing: Option<(bool, bool, bool)>) {
        let mut held = self.listing.lock().unwrap();
        if held.is_none() && listing.is_some() {
            self.generation.fetch_add(1, Ordering::SeqCst);
        }
        *held = listing;
    }

    fn generation(&self) -> u64 {
        self.generation.load(Ordering::SeqCst)
    }
}

/// A server listing all three readings, and a clock the test sets. Every listed reading answers.
fn scripted(mocks: &mut Mocks) -> (Arc<AtomicU64>, Arc<Server>) {
    let clock = set_clock(mocks);
    let server = Arc::new(Server {
        listing: Mutex::new(Some((true, true, true))),
        generation: AtomicU64::new(1),
    });
    let listed = Arc::clone(&server);
    mocks
        .journey
        .expect_offers()
        .returning(move |_, _| match *listed.listing.lock().unwrap() {
            Some((journey, step, walks)) => connected(listed.generation(), journey, step, walks),
            None => Offered::Unreachable {
                cause: LossCause::NoAnswer,
            },
        });
    let one = Arc::clone(&server);
    mocks
        .journey
        .expect_read_journey()
        .returning(move |_| read(one.generation(), journey()));
    let two = Arc::clone(&server);
    mocks
        .journey
        .expect_read_change_step()
        .returning(move |_| read(two.generation(), change_step()));
    let three = Arc::clone(&server);
    mocks
        .journey
        .expect_read_walk_states()
        .returning(move |_| read(three.generation(), walk_states()));
    (clock, server)
}

fn the_server_is_lost(mocks: &mut Mocks) {
    mocks.logs(Failure::JourneyServerLost {
        core: PathBuf::from(CORE),
        instance: None,
        project: None,
        reading: None,
        cause: LossCause::NoAnswer,
    });
}

/// The lines of the part `key` in the published project view.
fn lines_of(desk: &Desk, key: PartKey) -> Vec<Line> {
    let Body::ProjectView { parts, .. } = desk.wait_for_view(None).body else {
        panic!("the project view stays the body");
    };
    parts
        .into_iter()
        .find(|part| part.key == key)
        .expect("every part is there")
        .lines
}

fn running_line(desk: &Desk, key: &str) -> Option<Line> {
    lines_of(desk, PartKey::Stands)
        .into_iter()
        .find(|line| line.key == key)
}

fn tick(desk: &Desk, clock: &AtomicU64, seconds: u64) {
    clock.store(seconds, Ordering::SeqCst);
    desk.follow_once();
}

#[test]
fn a_walk_states_listing_dropped_after_opening_draws_no_line_in_the_body() {
    let mut mocks = Mocks::new();
    let (clock, server) = scripted(&mut mocks);
    let desk = with_open_project(mocks, &["/a"]);

    tick(&desk, &clock, 10);
    server.serve(Some((true, true, false)));
    tick(&desk, &clock, 20);

    for part in [
        PartKey::Waits,
        PartKey::Stands,
        PartKey::Next,
        PartKey::Walked,
    ] {
        let lines = lines_of(&desk, part);
        assert!(
            lines
                .iter()
                .all(|line| line.key != "walks" && !line.key.starts_with("changed-walk-states")),
            "{lines:?}"
        );
    }
}

/// Every line of the published project view with its key, its mark and its words, nested lines
/// included, leaving out the lines of the two readings under test.
fn marks_standing(desk: &Desk) -> Vec<(String, Option<String>)> {
    fn collect(lines: &[Line], found: &mut Vec<(String, Option<String>)>) {
        for line in lines {
            if !line.key.starts_with("changed-walk-states") {
                let mark = line
                    .mark
                    .as_ref()
                    .map(|mark| format!("{}{}", mark.key, mark.text));
                found.push((line.key.clone(), mark));
            }
            collect(&line.lines, found);
        }
    }
    let Body::ProjectView { parts, .. } = desk.wait_for_view(None).body else {
        panic!("the project view stays the body");
    };
    let mut found = Vec::new();
    for part in &parts {
        collect(&part.lines, &mut found);
    }
    found
}

#[test]
fn a_walk_states_withdrawal_gives_the_header_the_withdrawal_mark_and_keeps_every_standing_mark() {
    let mut mocks = Mocks::new();
    let (clock, server) = scripted(&mut mocks);
    let desk = with_open_project(mocks, &["/a"]);
    tick(&desk, &clock, 10);
    let before = marks_standing(&desk);

    server.serve(Some((true, true, false)));
    tick(&desk, &clock, 20);

    let view = desk.wait_for_view(None);
    let Body::ProjectView {
        state, state_mark, ..
    } = &view.body
    else {
        panic!("the project view stays the body");
    };
    assert_eq!(state, "State cannot be shown yet");
    let withdrawal_mark =
        crate::domain::words::HEADER_MARK_WITHDRAWN.replace(crate::domain::words::AGE, "just now");
    assert_eq!(
        state_mark.as_ref().map(|mark| mark.text.as_str()),
        Some(withdrawal_mark.as_str())
    );
    assert_eq!(view.title, "tracker18 — State cannot be shown yet");
    let after = marks_standing(&desk);
    for (key, mark) in &before {
        // The walks' own lines and "Nothing is running." go with the reading, as they did before.
        if !matches!(key.as_str(), "walks" | "walk-0" | "nothing") {
            assert!(after.contains(&(key.clone(), mark.clone())), "{key}");
        }
    }
}

#[test]
fn a_reading_withdrawn_while_lost_draws_no_line_until_the_first_listing_after() {
    let mut mocks = Mocks::new();
    let (clock, server) = scripted(&mut mocks);
    the_server_is_lost(&mut mocks);
    let desk = with_open_project(mocks, &["/a"]);
    tick(&desk, &clock, 10);

    server.serve(None);
    tick(&desk, &clock, 20);
    assert!(project_of(&desk).expect("open").lost_since.is_some());
    assert_eq!(running_line(&desk, "changed-change-step-withdrawn"), None);

    server.serve(Some((true, false, true)));
    tick(&desk, &clock, 30);
    let line = running_line(&desk, "changed-change-step-withdrawn").expect("drawn after");
    assert!(line.text.ends_with(" · just now"));
}

#[test]
fn a_standing_line_stays_drawn_while_lost_and_its_age_moves_on() {
    let mut mocks = Mocks::new();
    let (clock, server) = scripted(&mut mocks);
    the_server_is_lost(&mut mocks);
    let desk = with_open_project(mocks, &["/a"]);
    let age_of_line = |ending: &str| {
        let line = running_line(&desk, "changed-change-step-withdrawn").expect("drawn");
        assert!(line.text.ends_with(ending), "{}", line.text);
    };
    tick(&desk, &clock, 10);
    server.serve(Some((true, false, true)));
    tick(&desk, &clock, 20);
    tick(&desk, &clock, 140);
    age_of_line(" · 2 min ago");

    server.serve(None);
    tick(&desk, &clock, 200);
    age_of_line(" · 3 min ago");
    tick(&desk, &clock, 320);
    age_of_line(" · 5 min ago");

    server.serve(Some((true, false, true)));
    tick(&desk, &clock, 330);
    assert!(project_of(&desk).expect("open").lost_since.is_none());
    age_of_line(" · 5 min ago");
}

#[test]
fn the_journey_reading_withdrawn_and_back_draws_no_change_step_line() {
    let mut mocks = Mocks::new();
    let (clock, server) = scripted(&mut mocks);
    let desk = with_open_project(mocks, &["/a"]);
    tick(&desk, &clock, 10);
    for (seconds, listing) in [(20, (false, true, true)), (30, (true, true, true))] {
        server.serve(Some(listing));
        tick(&desk, &clock, seconds);
        let place = lines_of(&desk, PartKey::Stands);
        assert!(
            !place
                .iter()
                .any(|line| line.key.starts_with("changed-change-step")),
            "{place:?}"
        );
    }
    assert!(
        stands_change_words(&desk).is_some(),
        "CP-439's own line is drawn"
    );
}
