use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock, Weak, mpsc};
use std::time::Duration;

use super::super::Desk;
use super::super::tests::{Mocks, entry, loaded, save_failure, settled};
use crate::domain::SaveMode;
use crate::domain::{Body, Outcome, Presence, words};
use crate::ports::{
    Answer, Failure, Generation, Journey, LastOpen, LossCause, Moment, Offered, Offers, Reading,
    SearchPath, SeedState, SettingRead, UnusableKind,
};

const CORE: &str = "/core";

fn moment() -> Moment {
    Moment {
        since_start: Duration::from_secs(1),
        clock_time: "14:05".into(),
    }
}

fn journey() -> Journey {
    Journey {
        seed: SeedState::NotPicked,
        trail_entries: 0,
        open_stations: vec![],
    }
}

fn read_ok() -> Answer<Journey> {
    Answer::Read {
        generation: Generation(1),
        value: journey(),
    }
}

fn offering(journey: bool) -> Offered {
    Offered::Connected {
        generation: Generation(1),
        offers: Offers {
            journey,
            change_step: true,
            walk_states: true,
        },
    }
}

fn last_open(instance: &str, project: &str) -> LastOpen {
    LastOpen {
        instance: PathBuf::from(instance),
        project: project.into(),
    }
}

/// A desk whose first look ended with each folder present, its core found and connected.
fn ready(mut mocks: Mocks, folders: &[&str]) -> Desk {
    mocks.clock.expect_now().returning(moment);
    let desk = settled(mocks, loaded(folders));
    connect(&desk);
    desk
}

fn connect(desk: &Desk) {
    desk.update(|session| {
        for listed in session.instances_mut() {
            listed.found_core = Some(PathBuf::from(CORE));
        }
        session.connections.record(Path::new(CORE), &offering(true));
    });
}

/// Where a test's reading expectation finds the desk it calls into while the read runs. The desk
/// is held weakly, so dropping the test's desk drops the mock and checks its expectations.
type DeskSlot = Arc<OnceLock<Weak<Desk>>>;

fn desk_slot() -> DeskSlot {
    Arc::new(OnceLock::new())
}

fn desk_in(slot: &DeskSlot) -> Arc<Desk> {
    slot.get()
        .and_then(Weak::upgrade)
        .expect("the desk is set and alive")
}

/// A desk over the mocks' own reading port, whose expectations may call the desk through
/// `slot` while a read runs (each expectation is its own, so a call into another one is served).
fn ready_with_slot(mut mocks: Mocks, folders: &[&str], slot: &DeskSlot) -> Arc<Desk> {
    mocks.clock.expect_now().returning(moment);
    let ports = mocks
        .reading(SettingRead::Loaded(crate::ports::Setting {
            instances: folders.iter().map(|folder| entry(folder, None)).collect(),
            last_open: None,
        }))
        .ports();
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

fn shown_field(desk: &Desk, index: usize) -> crate::domain::ProjectField {
    match desk.wait_for_view(None).body {
        Body::ProjectList { instances } => instances[index]
            .field
            .clone()
            .expect("the instance shows the field"),
        other => panic!("expected the project list, found {other:?}"),
    }
}

#[test]
fn a_name_of_spaces_is_refused_with_no_port_call() {
    let desk = ready(Mocks::new(), &["/a"]);
    assert_eq!(desk.open_project(Path::new("/a"), "   "), Outcome::Refused);
    assert_eq!(desk.open_project(Path::new("/a"), ""), Outcome::Refused);
}

#[test]
fn an_instance_that_is_unlisted_missing_or_without_a_core_is_refused_with_no_reading() {
    let desk = ready(Mocks::new(), &["/a", "/b", "/c"]);
    desk.update(|session| {
        session.instances_mut()[1].presence = Presence::Missing;
        session.instances_mut()[2].found_core = None;
    });
    for instance in ["/unlisted", "/b", "/c"] {
        assert_eq!(
            desk.open_project(Path::new(instance), "tracker18"),
            Outcome::Refused,
            "{instance}"
        );
    }
}

#[test]
fn an_unreachable_or_not_offering_core_refuses_the_opening_with_no_reading() {
    let desk = ready(Mocks::new(), &["/a"]);
    desk.update(|session| {
        session.connections.record(
            Path::new(CORE),
            &Offered::Unreachable {
                cause: LossCause::Exited,
            },
        );
    });
    assert_eq!(
        desk.open_project(Path::new("/a"), "tracker18"),
        Outcome::Refused
    );
    desk.update(|session| {
        session
            .connections
            .record(Path::new(CORE), &offering(false));
    });
    assert_eq!(
        desk.open_project(Path::new("/a"), "tracker18"),
        Outcome::Refused
    );
}

#[test]
fn enter_on_tracker18_shows_the_being_read_line_then_the_project_view_with_last_open_set_and_saved_once()
 {
    let (entered_tx, entered_rx) = mpsc::channel();
    let (go_tx, go_rx) = mpsc::channel::<()>();
    let mut mocks = Mocks::new();
    mocks
        .journey
        .expect_read_journey()
        .times(1)
        .return_once(move |at| {
            assert_eq!(at.project, "tracker18", "the name goes as typed");
            assert_eq!(at.core, Path::new(CORE));
            assert_eq!(at.instance, Path::new("/a"));
            entered_tx.send(()).ok();
            go_rx.recv().ok();
            read_ok()
        });
    mocks
        .settings
        .expect_save()
        .times(1)
        .withf(|setting| setting.last_open == Some(last_open("/a", "tracker18")))
        .returning(|_| Ok(()));
    let desk = ready(mocks, &["/a"]);
    std::thread::scope(|scope| {
        let opening = scope.spawn(|| desk.open_project(Path::new("/a"), "tracker18"));
        entered_rx.recv().expect("the read started");
        let field = shown_field(&desk, 0);
        assert_eq!(
            field.reading,
            Some(words::fill(
                words::READING_PROJECT,
                &[(words::PROJECT_NAME, "tracker18")]
            ))
        );
        go_tx.send(()).expect("the read is waiting");
        assert_eq!(opening.join().expect("the opening ended"), Outcome::Done);
    });
    let view = desk.wait_for_view(None);
    let Body::ProjectView { project, .. } = view.body else {
        panic!("the project view opens");
    };
    assert_eq!(project, "tracker18");
    assert_eq!(
        desk.lock().session.setting().last_open,
        Some(last_open("/a", "tracker18"))
    );
}

#[test]
fn a_refusal_shows_the_servers_words_marks_no_instance_missing_saves_nothing_and_logs_one_refusal_with_no_text()
 {
    let mut mocks = Mocks::new();
    mocks
        .journey
        .expect_read_journey()
        .times(1)
        .returning(|_| Answer::Refused {
            generation: Generation(1),
            text: "No journey folder for project 'trakcer18'".into(),
        });
    mocks.logs(Failure::ProjectRefused {
        instance: PathBuf::from("/a"),
        project: "trakcer18".into(),
    });
    let desk = ready(mocks, &["/a"]);
    assert_eq!(
        desk.open_project(Path::new("/a"), "trakcer18"),
        Outcome::Done
    );
    let view = desk.wait_for_view(None);
    let Body::ProjectList { instances } = view.body else {
        panic!("the list stays the body");
    };
    let refusal = instances[0]
        .field
        .as_ref()
        .and_then(|field| field.refusal.clone())
        .expect("the refusal shows");
    assert!(refusal.ends_with("No journey folder for project 'trakcer18'"));
    assert_eq!(instances[0].missing, None);
    assert_eq!(desk.lock().session.setting().last_open, None);
}

#[test]
fn opening_alpha_then_beta_opens_only_beta_and_never_shows_alphas_answer_or_refusal() {
    let mut mocks = Mocks::new();
    mocks
        .settings
        .expect_save()
        .times(1)
        .withf(|setting| setting.last_open == Some(last_open("/a", "beta")))
        .returning(|_| Ok(()));
    let slot = desk_slot();
    let inner = Arc::clone(&slot);
    mocks
        .journey
        .expect_read_journey()
        .times(1)
        .withf(|at| at.project == "alpha")
        .returning(move |_| {
            let desk = desk_in(&inner);
            assert_eq!(desk.open_project(Path::new("/a"), "beta"), Outcome::Done);
            Answer::Refused {
                generation: Generation(1),
                text: "alpha was refused".into(),
            }
        });
    mocks
        .journey
        .expect_read_journey()
        .times(1)
        .withf(|at| at.project == "beta")
        .returning(|_| read_ok());
    let desk = ready_with_slot(mocks, &["/a"], &slot);
    assert_eq!(desk.open_project(Path::new("/a"), "alpha"), Outcome::Done);
    let state = desk.lock();
    assert_eq!(
        state
            .session
            .project
            .as_ref()
            .map(|open| open.name.as_str()),
        Some("beta")
    );
    assert_eq!(state.session.refusal_of(Path::new("/a")), None);
    assert!(matches!(state.view.body, Body::ProjectView { .. }));
}

#[test]
fn removing_the_instance_inside_the_read_opens_nothing_and_shows_no_refusal() {
    let mut mocks = Mocks::new();
    mocks.settings.expect_save().times(1).returning(|_| Ok(()));
    let slot = desk_slot();
    let inner = Arc::clone(&slot);
    mocks
        .journey
        .expect_read_journey()
        .times(1)
        .returning(move |_| {
            let desk = desk_in(&inner);
            assert_eq!(desk.remove_instance(Path::new("/a")), Outcome::Done);
            Answer::Refused {
                generation: Generation(1),
                text: "late".into(),
            }
        });
    let desk = ready_with_slot(mocks, &["/a"], &slot);
    assert_eq!(
        desk.open_project(Path::new("/a"), "tracker18"),
        Outcome::Done
    );
    let state = desk.lock();
    assert!(state.session.project.is_none());
    assert_eq!(state.session.refusal_of(Path::new("/a")), None);
    assert!(matches!(state.view.body, Body::FirstUse { .. }));
}

#[test]
fn a_project_that_opens_clears_every_instances_refusal_as_the_list_closes() {
    // CP-68: a refusal "shows until the next opening under that instance, or until the list
    // closes", and CP-67: when a project opens, "the list closes".
    let mut mocks = Mocks::new();
    mocks
        .journey
        .expect_read_journey()
        .times(1)
        .withf(|at| at.instance == Path::new("/b"))
        .returning(|_| Answer::Refused {
            generation: Generation(1),
            text: "No journey folder for project 'nope'".into(),
        });
    mocks
        .journey
        .expect_read_journey()
        .times(1)
        .withf(|at| at.instance == Path::new("/a"))
        .returning(|_| read_ok());
    mocks.log.expect_failure().times(1).return_const(());
    mocks.settings.expect_save().times(1).returning(|_| Ok(()));
    let desk = ready(mocks, &["/a", "/b"]);

    desk.open_project(Path::new("/b"), "nope");
    assert!(desk.lock().session.refusal_of(Path::new("/b")).is_some());
    desk.open_project(Path::new("/a"), "tracker18");

    let Body::ProjectView { list, .. } = desk.wait_for_view(None).body else {
        panic!("the project opened");
    };
    let refusals: Vec<Option<String>> = list
        .iter()
        .map(|row| row.field.as_ref().and_then(|field| field.refusal.clone()))
        .collect();
    assert_eq!(
        refusals,
        [None, None],
        "the list the layer reopens is clean"
    );
}

#[test]
fn a_refused_name_reads_nothing_else_for_it() {
    let mut mocks = Mocks::new();
    mocks
        .journey
        .expect_read_journey()
        .times(1)
        .returning(|_| Answer::Refused {
            generation: Generation(1),
            text: "No such project".into(),
        });
    mocks.journey.expect_read_change_step().times(0);
    mocks.journey.expect_read_walk_states().times(0);
    mocks.log.expect_failure().return_const(());
    let desk = ready(mocks, &["/a"]);
    desk.open_project(Path::new("/a"), "nope");
}

#[test]
fn an_unusable_opening_answer_opens_nothing_and_shows_the_could_not_use_line_and_logs_one_line() {
    let mut mocks = Mocks::new();
    mocks
        .journey
        .expect_read_journey()
        .times(1)
        .returning(|_| Answer::Unusable {
            generation: Generation(1),
            kind: UnusableKind::MissingField,
        });
    mocks.logs(Failure::AnswerUnusable {
        instance: PathBuf::from("/a"),
        project: "odd".into(),
        reading: Reading::Journey,
        kind: UnusableKind::MissingField,
    });
    let desk = ready(mocks, &["/a"]);
    desk.open_project(Path::new("/a"), "odd");
    let field = shown_field(&desk, 0);
    assert_eq!(
        field.unusable,
        Some(words::fill(
            words::UNUSABLE,
            &[(words::PROJECT_NAME, "odd")]
        ))
    );
    assert!(desk.lock().session.project.is_none());
}

#[test]
fn a_lost_opening_answer_opens_nothing_and_shows_the_unreachable_line() {
    let mut mocks = Mocks::new();
    mocks
        .journey
        .expect_read_journey()
        .times(1)
        .returning(|_| Answer::Lost {
            cause: LossCause::Exited,
        });
    mocks.logs(Failure::JourneyServerLost {
        core: PathBuf::from(CORE),
        instance: Some(PathBuf::from("/a")),
        project: Some("tracker18".into()),
        reading: Some(Reading::Journey),
        cause: LossCause::Exited,
    });
    let desk = ready(mocks, &["/a"]);
    desk.open_project(Path::new("/a"), "tracker18");
    let field = shown_field(&desk, 0);
    assert_eq!(
        field.withdrawn.as_deref(),
        Some(words::WITHDRAWN_UNREACHABLE)
    );
    assert!(!field.offered);
    assert!(desk.lock().session.project.is_none());
}

#[test]
fn removing_the_open_projects_instance_closes_the_project_and_keeps_the_last_open_selection() {
    let mut mocks = Mocks::new();
    mocks
        .settings
        .expect_save()
        .times(1)
        .withf(|setting| {
            setting.instances.is_empty() && setting.last_open == Some(last_open("/a", "tracker18"))
        })
        .returning(|_| Ok(()));
    let desk = ready(mocks, &["/a"]);
    desk.update(|session| {
        session.project = Some(crate::domain::OpenProject::new(
            1,
            PathBuf::from("/a"),
            "tracker18".into(),
        ));
        session.set_last_open(Path::new("/a"), "tracker18");
    });
    assert_eq!(desk.remove_instance(Path::new("/a")), Outcome::Done);
    let state = desk.lock();
    assert!(state.session.project.is_none());
    assert_eq!(
        state.session.setting().last_open,
        Some(last_open("/a", "tracker18"))
    );
}

#[test]
fn the_settings_save_failing_after_an_opening_shows_the_save_failed_line() {
    let mut mocks = Mocks::new();
    mocks
        .journey
        .expect_read_journey()
        .times(1)
        .returning(|_| read_ok());
    mocks
        .settings
        .expect_save()
        .times(1)
        .returning(|_| Err(save_failure()));
    mocks.logs(Failure::SaveFailed {
        path: PathBuf::from("/support/settings.json"),
        failure: std::io::ErrorKind::StorageFull,
    });
    let desk = ready(mocks, &["/a"]);
    assert_eq!(
        desk.open_project(Path::new("/a"), "tracker18"),
        Outcome::Done
    );
    let view = desk.wait_for_view(None);
    assert_eq!(view.list_status.as_deref(), Some(words::SAVE_FAILED));
    assert!(matches!(view.body, Body::ProjectView { .. }));
    assert_eq!(desk.lock().session.save_mode(), SaveMode::Normal);
}

/// A desk whose clock the test moves, connected and ready, over a server that reads and saves.
fn ready_on_a_clock(mut mocks: Mocks) -> (Desk, Arc<AtomicU64>) {
    let seconds = Arc::new(AtomicU64::new(10));
    let read = Arc::clone(&seconds);
    mocks.clock.expect_now().returning(move || Moment {
        since_start: Duration::from_secs(read.load(Ordering::SeqCst)),
        clock_time: "14:05".into(),
    });
    mocks.settings.expect_save().returning(|_| Ok(()));
    mocks.journey.expect_read_journey().returning(|_| read_ok());
    let desk = settled(mocks, loaded(&["/a"]));
    connect(&desk);
    (desk, seconds)
}

fn listing(change_step: bool) -> Offers {
    Offers {
        journey: true,
        change_step,
        walk_states: true,
    }
}

/// What the tick does with a listing while a project is open: the connections keep it and the
/// project takes it.
fn list(desk: &Desk, change_step: bool) {
    desk.update(|session| {
        let offers = listing(change_step);
        let offered = Offered::Connected {
            generation: Generation(1),
            offers,
        };
        session.connections.record(Path::new(CORE), &offered);
        session
            .project
            .as_mut()
            .expect("a project is open")
            .reading_changes
            .take(offers);
    });
}

/// The change-step reading's line in the published *Running now*, when one is drawn.
fn change_step_line(desk: &Desk) -> Option<(String, String)> {
    let Body::ProjectView { parts, .. } = desk.wait_for_view(None).body else {
        panic!("the project view is the body");
    };
    parts
        .into_iter()
        .flat_map(|part| part.lines)
        .find(|line| line.key.starts_with("changed-change-step"))
        .map(|line| (line.key, line.text))
}

#[test]
fn a_reading_not_listed_at_opening_and_listed_later_draws_no_line() {
    let (desk, _) = ready_on_a_clock(Mocks::new());
    desk.update(|session| {
        let offered = Offered::Connected {
            generation: Generation(1),
            offers: listing(false),
        };
        session.connections.record(Path::new(CORE), &offered);
    });
    assert_eq!(
        desk.open_project(Path::new("/a"), "tracker18"),
        Outcome::Done
    );

    list(&desk, true);

    assert_eq!(change_step_line(&desk), None);
}

#[test]
fn a_withdrawal_kept_through_the_same_project_opened_again_gives_way_to_the_return_line() {
    let (desk, _) = ready_on_a_clock(Mocks::new());
    assert_eq!(
        desk.open_project(Path::new("/a"), "tracker18"),
        Outcome::Done
    );
    list(&desk, false);
    let (key, _) = change_step_line(&desk).expect("the withdrawal line is drawn");
    assert_eq!(key, "changed-change-step-withdrawn");

    assert_eq!(
        desk.open_project(Path::new("/a"), "tracker18"),
        Outcome::Done
    );
    list(&desk, true);

    let (key, text) = change_step_line(&desk).expect("the return line is drawn");
    assert_eq!(key, "changed-change-step-back");
    assert!(text.ends_with(" · just now"), "{text}");
}

#[test]
fn a_standing_line_is_drawn_again_with_its_age_counted_from_when_it_was_first_shown() {
    let (desk, clock) = ready_on_a_clock(Mocks::new());
    assert_eq!(
        desk.open_project(Path::new("/a"), "tracker18"),
        Outcome::Done
    );
    list(&desk, false);
    assert!(change_step_line(&desk).is_some());

    clock.store(190, Ordering::SeqCst);
    assert_eq!(
        desk.open_project(Path::new("/a"), "tracker18"),
        Outcome::Done
    );

    let (key, text) = change_step_line(&desk).expect("the standing line is drawn again");
    assert_eq!(key, "changed-change-step-withdrawn");
    assert!(text.ends_with(" · 3 min ago"), "{text}");
}

#[test]
fn a_standing_line_is_shown_in_neither_view_after_another_project_opens_and_the_first_opens_again()
{
    let (desk, _) = ready_on_a_clock(Mocks::new());
    assert_eq!(
        desk.open_project(Path::new("/a"), "tracker18"),
        Outcome::Done
    );
    list(&desk, false);
    assert!(change_step_line(&desk).is_some());

    assert_eq!(desk.open_project(Path::new("/a"), "beta"), Outcome::Done);
    assert_eq!(change_step_line(&desk), None);
    assert_eq!(
        desk.open_project(Path::new("/a"), "tracker18"),
        Outcome::Done
    );
    assert_eq!(change_step_line(&desk), None);
}

mod kept_changes;

mod lost_opening;
