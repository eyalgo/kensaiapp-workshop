//! What an opening of the same project keeps of the journey reading's change (CP-596, CP-597) and
//! of the steps its change-step answers gave (CP-676).

use super::*;
use crate::domain::PartKey;
use crate::domain::project::{Arrival, KeptSteps};
use crate::ports::{ChangeStatus, ChangeStep, Reading, SearchPath, StepRun};

fn at(seconds: u64) -> Moment {
    Moment {
        since_start: Duration::from_secs(seconds),
        clock_time: "14:05".into(),
    }
}

/// A desk over a clock the test moves, with each folder connected, over a server that reads.
fn ready_over(mut mocks: Mocks, folders: &[&str]) -> (Desk, Arc<AtomicU64>) {
    let seconds = Arc::new(AtomicU64::new(10));
    let read = Arc::clone(&seconds);
    mocks
        .clock
        .expect_now()
        .returning(move || at(read.load(Ordering::SeqCst)));
    mocks.settings.expect_save().returning(|_| Ok(()));
    mocks.journey.expect_read_journey().returning(|_| read_ok());
    let desk = settled(mocks, loaded(folders));
    connect(&desk);
    (desk, seconds)
}

/// What the tick does with a listing of `read_journey` while the project is open.
fn journey_listed(desk: &Desk, listed: bool, seconds: u64) {
    desk.update(|session| {
        let project = session.project.as_mut().expect("a project is open");
        project.see_offers(listed, &at(seconds));
    });
}

/// What the tick does with a `read_journey` answer while the project is open.
fn journey_answered(desk: &Desk, seconds: u64) {
    desk.update(|session| {
        let project = session.project.as_mut().expect("a project is open");
        let arrival = Arrival {
            open_serial: project.open_serial,
            core_generation: Generation(1),
        };
        project.apply_journey(&read_ok(), arrival, &at(seconds));
    });
}

/// A project opened, its journey reading withdrawn at 20 s and back, answered, at 40 s.
fn opened_with_a_return_standing(desk: &Desk) {
    assert_eq!(
        desk.open_project(Path::new("/a"), "tracker18"),
        Outcome::Done
    );
    journey_listed(desk, false, 20);
    journey_listed(desk, true, 30);
    journey_answered(desk, 40);
}

/// The key and words of each part's CP-439 line in the published view, in the part's order.
fn change_lines(desk: &Desk) -> Vec<(PartKey, String, String)> {
    published_change_lines(&desk.wait_for_view(None).body)
}

fn published_change_lines(body: &Body) -> Vec<(PartKey, String, String)> {
    let Body::ProjectView { parts, .. } = body else {
        panic!("the project view is the body");
    };
    parts
        .iter()
        .flat_map(|part| {
            part.lines
                .iter()
                .filter(|line| line.key.starts_with("changed-") && !line.key.contains("-step-"))
                .filter(|line| !line.key.starts_with("changed-walk-states"))
                .map(|line| (part.key, line.key.clone(), line.text.clone()))
        })
        .collect()
}

fn line_words(template: &str, age: &str) -> String {
    words::fill(template, &[(words::AGE, age)])
}

#[test]
fn a_kept_return_stands_through_the_same_project_opened_again() {
    let (desk, clock) = ready_over(Mocks::new(), &["/a"]);
    opened_with_a_return_standing(&desk);

    clock.store(160, Ordering::SeqCst);
    assert_eq!(
        desk.open_project(Path::new("/a"), "tracker18"),
        Outcome::Done
    );

    assert_eq!(
        change_lines(&desk),
        [
            (
                PartKey::Stands,
                "changed-back".to_string(),
                line_words(words::STANDS_BACK, "2 min ago")
            ),
            (
                PartKey::Walked,
                "changed-back".to_string(),
                line_words(words::WALKED_BACK, "2 min ago")
            ),
        ]
    );
}

#[test]
fn a_kept_withdrawal_stands_in_the_view_drawn_before_the_openings_answer_and_becomes_the_return_at_it()
 {
    let slot = desk_slot();
    let seconds = Arc::new(AtomicU64::new(10));
    let read = Arc::clone(&seconds);
    let mut mocks = Mocks::new();
    mocks
        .clock
        .expect_now()
        .returning(move || at(read.load(Ordering::SeqCst)));
    mocks.settings.expect_save().returning(|_| Ok(()));
    let in_flight = Arc::new(std::sync::Mutex::new(None));
    let seen = Arc::clone(&in_flight);
    let reads = Arc::new(AtomicU64::new(0));
    let in_the_slot = Arc::clone(&slot);
    mocks.journey.expect_read_journey().returning(move |_| {
        if reads.fetch_add(1, Ordering::SeqCst) == 1 {
            let view = desk_in(&in_the_slot).wait_for_view(None);
            *seen.lock().unwrap() = Some(view.body);
        }
        read_ok()
    });
    let desk = ready_with_clock_and_slot(mocks, &slot);
    assert_eq!(
        desk.open_project(Path::new("/a"), "tracker18"),
        Outcome::Done
    );
    journey_listed(&desk, false, 10);
    seconds.store(190, Ordering::SeqCst);
    journey_listed(&desk, true, 190);
    desk.update(|session| session.start_reading(Path::new("/a"), "tracker18", Reading::Journey));

    assert_eq!(
        desk.open_project(Path::new("/a"), "tracker18"),
        Outcome::Done
    );

    let before = in_flight.lock().unwrap().take().expect("a view was drawn");
    let withdrawn = |template| line_words(template, "3 min ago");
    assert_eq!(
        published_change_lines(&before),
        [
            (
                PartKey::Stands,
                "changed-withdrawn".to_string(),
                withdrawn(words::STANDS_WITHDRAWN)
            ),
            (
                PartKey::Walked,
                "changed-withdrawn".to_string(),
                withdrawn(words::WALKED_WITHDRAWN)
            ),
        ]
    );
    assert_eq!(
        change_lines(&desk),
        [
            (
                PartKey::Stands,
                "changed-back".to_string(),
                line_words(words::STANDS_BACK, "just now")
            ),
            (
                PartKey::Walked,
                "changed-back".to_string(),
                line_words(words::WALKED_BACK, "just now")
            ),
        ]
    );
}

/// A desk over the mocks' ports whose expectations may call it through `slot`, on the mocks' own
/// clock, connected.
fn ready_with_clock_and_slot(mocks: Mocks, slot: &DeskSlot) -> Arc<Desk> {
    let ports = mocks.reading(loaded(&["/a"])).ports();
    let desk = Arc::new(Desk::open(ports, SearchPath::default()));
    desk.update(|session| {
        session.first_look_ended = true;
        for listed in session.instances_mut() {
            listed.presence = Presence::Present;
        }
    });
    connect(&desk);
    slot.set(Arc::downgrade(&desk)).ok();
    desk
}

#[test]
fn a_kept_line_ends_on_a_switch() {
    let (desk, _) = ready_over(Mocks::new(), &["/a", "/b"]);
    opened_with_a_return_standing(&desk);
    assert!(!change_lines(&desk).is_empty());

    assert_eq!(desk.open_project(Path::new("/a"), "ledger"), Outcome::Done);
    assert_eq!(change_lines(&desk), []);
    assert_eq!(
        desk.open_project(Path::new("/a"), "tracker18"),
        Outcome::Done
    );
    assert_eq!(change_lines(&desk), []);

    journey_listed(&desk, false, 50);
    journey_listed(&desk, true, 60);
    journey_answered(&desk, 70);
    assert!(!change_lines(&desk).is_empty());
    assert_eq!(
        desk.open_project(Path::new("/b"), "tracker18"),
        Outcome::Done
    );
    assert_eq!(change_lines(&desk), []);
}

#[test]
fn a_kept_line_stands_beside_what_the_server_does_not_give() {
    let (desk, _) = ready_over(Mocks::new(), &["/a"]);
    opened_with_a_return_standing(&desk);

    assert_eq!(
        desk.open_project(Path::new("/a"), "tracker18"),
        Outcome::Done
    );

    let Body::ProjectView { parts, .. } = desk.wait_for_view(None).body else {
        panic!("the project view is the body");
    };
    let stands = parts
        .iter()
        .find(|part| part.key == PartKey::Stands)
        .expect("the part is drawn");
    let texts: Vec<&str> = stands.lines.iter().map(|line| line.text.as_str()).collect();
    assert!(
        texts.contains(&words::FINISH_LINE_CANNOT_BE_SHOWN),
        "{texts:?}"
    );
    assert!(
        stands
            .lines
            .iter()
            .any(|line| line.key == "changed-back" && line.marks_change),
        "{texts:?}"
    );
    assert!(texts.len() > 2, "the part keeps its other lines: {texts:?}");
}

/// What the tick does with a change-step answer, for a running change `x` on the steps named.
fn change_step_answered(desk: &Desk, steps: &[&str], seconds: u64) {
    let value = ChangeStep {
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
    };
    desk.update(|session| {
        let project = session.project.as_mut().expect("a project is open");
        let arrival = Arrival {
            open_serial: project.open_serial,
            core_generation: Generation(1),
        };
        let answer = Answer::Read {
            generation: Generation(1),
            value,
        };
        project.apply_change_step(&answer, arrival, &at(seconds));
    });
}

/// The steps the open project keeps.
fn kept_steps(desk: &Desk) -> KeptSteps {
    desk.update(|session| {
        session
            .project
            .as_ref()
            .expect("a project is open")
            .kept_steps
            .clone()
    })
}

#[test]
fn the_same_project_opened_again_keeps_its_kept_steps() {
    let (desk, _) = ready_over(Mocks::new(), &["/a"]);
    assert_eq!(
        desk.open_project(Path::new("/a"), "tracker18"),
        Outcome::Done
    );
    change_step_answered(&desk, &["plan"], 20);
    change_step_answered(&desk, &["review"], 30);
    let before = kept_steps(&desk);
    assert_ne!(before, KeptSteps::default());

    assert_eq!(
        desk.open_project(Path::new("/a"), "tracker18"),
        Outcome::Done
    );

    assert_eq!(kept_steps(&desk), before);
}

#[test]
fn another_project_opened_then_this_one_again_starts_with_no_kept_steps() {
    let (desk, _) = ready_over(Mocks::new(), &["/a"]);
    assert_eq!(
        desk.open_project(Path::new("/a"), "tracker18"),
        Outcome::Done
    );
    change_step_answered(&desk, &["plan"], 20);
    change_step_answered(&desk, &["review"], 30);
    assert_ne!(kept_steps(&desk), KeptSteps::default());

    assert_eq!(desk.open_project(Path::new("/a"), "ledger"), Outcome::Done);
    assert_eq!(kept_steps(&desk), KeptSteps::default());
    assert_eq!(
        desk.open_project(Path::new("/a"), "tracker18"),
        Outcome::Done
    );
    assert_eq!(kept_steps(&desk), KeptSteps::default());
}
