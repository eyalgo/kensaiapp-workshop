//! What an opening's lost `read_journey` does to the project already open on the same core
//! (CP-616 to CP-618, CP-629, CP-630).

use super::super::{Asked, land};
use super::*;
use crate::domain::connections::Connections;
use crate::domain::{Held, OpenProject, Part, PartKey, ReadingChanges, project_screen};
use crate::ports::{ChangeStatus, ChangeStep, ReadingAt, Walk, WalkCase, WalkKind, WalkStates};

const OTHER_CORE: &str = "/other";

fn all_offered() -> Offers {
    Offers {
        journey: true,
        change_step: true,
        walk_states: true,
    }
}

fn held<T>(value: T) -> Held<T> {
    Held {
        value: Some(value),
        read_at: Some(moment()),
        old: false,
        generation: Some(Generation(1)),
        unusable: false,
    }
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

/// tracker18 of "/a" is open, with a walk read as running and every reading listed.
fn open_tracker18(desk: &Desk) {
    desk.update(|session| {
        let mut project = OpenProject::new(1, PathBuf::from("/a"), "tracker18".into());
        project.journey = held(journey());
        project.walk_states = held(running_walks());
        project.reading_changes = ReadingChanges::baseline(all_offered(), None);
        session.project = Some(project);
    });
}

/// What a tick does when it lists the core again without `read_walk_states`.
fn withdraw_the_walks_reading(desk: &Desk) {
    desk.update(|session| {
        let project = session.project.as_mut().expect("a project is open");
        project.reading_changes.take(Offers {
            walk_states: false,
            ..all_offered()
        });
    });
}

fn lost_mocks(core: &str, instance: &str, project: &str) -> Mocks {
    let mut mocks = Mocks::new();
    mocks
        .journey
        .expect_read_journey()
        .times(1)
        .returning(|_| Answer::Lost {
            cause: LossCause::Exited,
        });
    mocks.logs(Failure::JourneyServerLost {
        core: PathBuf::from(core),
        instance: Some(PathBuf::from(instance)),
        project: Some(project.into()),
        reading: Some(Reading::Journey),
        cause: LossCause::Exited,
    });
    mocks
}

/// The window title and the project view's state, old mark, lost line, reading-again line and
/// parts.
type Shown = (
    String,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
    Vec<Part>,
);

fn shown(desk: &Desk) -> Shown {
    let view = desk.wait_for_view(None);
    let Body::ProjectView {
        state,
        old,
        lost,
        reading_again,
        parts,
        ..
    } = view.body
    else {
        panic!("the project view stays the body");
    };
    (view.title, state, old, lost, reading_again, parts)
}

fn open_project_now(desk: &Desk) -> OpenProject {
    desk.lock()
        .session
        .project
        .clone()
        .expect("a project is open")
}

/// The view shows `before` exactly as a loss the follow loop finds at the opening's moment shows
/// it: the lost line naming its instance and the time read, every held reading marked old in its
/// part, and the header and the title (CP-616, CP-91).
fn assert_shown_as_a_loss_the_follow_loop_finds(desk: &Desk, before: &OpenProject) {
    let mut lost = before.clone();
    lost.lose(&moment());
    let expected = project_screen(&lost, Offers::default());
    let (window_title, state, old, lost_line, _, parts) = shown(desk);
    assert_eq!(lost_line, expected.lost, "the lost line");
    assert!(lost_line.is_some());
    assert_eq!(old, expected.old);
    assert_eq!(state, expected.state);
    assert_eq!(window_title, expected.title);
    assert_eq!(parts, expected.parts, "every part as the loss draws it");
    assert!(
        parts
            .iter()
            .all(|part| part.lines.iter().all(|line| !line.key.starts_with("walk-"))),
        "no walk draws a line of its own"
    );
    let change = parts
        .iter()
        .find(|part| part.key == PartKey::Stands)
        .and_then(|part| part.lines.iter().find(|line| line.key == "change"));
    if let Some(change) = change {
        assert!(change.old.is_some(), "the held change is marked old");
    }
}

fn title(template: &str) -> String {
    words::fill(template, &[(words::PROJECT_NAME, "tracker18")])
}

/// The row of the instance the opening named, with nothing opened and its control withdrawn.
fn assert_the_opening_ended_as_today(desk: &Desk, row: usize) {
    let Body::ProjectView { list, .. } = desk.wait_for_view(None).body else {
        panic!("the project view stays the body");
    };
    let field = list[row]
        .field
        .clone()
        .expect("the instance shows the field");
    assert_eq!(
        field.withdrawn.as_deref(),
        Some(words::WITHDRAWN_UNREACHABLE)
    );
    assert!(!field.offered);
    let project = desk.lock().session.project.clone().expect("still open");
    assert_eq!(project.name, "tracker18");
    assert_eq!(project.open_serial, 1);
}

#[test]
fn a_lost_opening_of_another_project_on_the_same_core_marks_the_open_project_lost_at_once() {
    let desk = ready(lost_mocks(CORE, "/a", "ledger"), &["/a"]);
    open_tracker18(&desk);
    let before = open_project_now(&desk);
    desk.open_project(Path::new("/a"), "ledger");
    assert_shown_as_a_loss_the_follow_loop_finds(&desk, &before);
    let (window_title, state, old, lost, _, _) = shown(&desk);
    assert!(lost.is_some(), "the lost line shows with no tick");
    assert_eq!(old.as_deref(), Some(words::OLD));
    assert_eq!(state, words::STATE_WALK_RUNNING);
    assert_eq!(window_title, title(words::TITLE_PROJECT_WALK_RUNNING_OLD));
    assert_the_opening_ended_as_today(&desk, 0);
}

#[test]
fn after_a_withdrawal_a_lost_opening_keeps_state_cannot_be_shown_yet_old() {
    let desk = ready(lost_mocks(CORE, "/a", "ledger"), &["/a"]);
    open_tracker18(&desk);
    withdraw_the_walks_reading(&desk);
    let before = open_project_now(&desk);
    desk.open_project(Path::new("/a"), "ledger");
    assert_shown_as_a_loss_the_follow_loop_finds(&desk, &before);
    let (window_title, state, old, lost, _, _) = shown(&desk);
    assert!(lost.is_some());
    assert_eq!(old.as_deref(), Some(words::OLD));
    assert_eq!(state, words::STATE_CANNOT_BE_SHOWN);
    assert_eq!(
        window_title,
        title(words::TITLE_PROJECT_CANNOT_BE_SHOWN_OLD)
    );
}

#[test]
fn a_lost_opening_of_a_project_of_another_instance_on_the_same_core_marks_the_open_project_lost() {
    let desk = ready(lost_mocks(CORE, "/sat", "ledger"), &["/a", "/sat"]);
    open_tracker18(&desk);
    let before = open_project_now(&desk);
    desk.open_project(Path::new("/sat"), "ledger");
    assert_shown_as_a_loss_the_follow_loop_finds(&desk, &before);
    let (_, _, old, lost, _, _) = shown(&desk);
    assert!(lost.is_some());
    assert_eq!(old.as_deref(), Some(words::OLD));
    assert_the_opening_ended_as_today(&desk, 1);
}

#[test]
fn a_lost_opening_of_the_open_project_itself_marks_it_lost_and_keeps_it_open() {
    let desk = ready(lost_mocks(CORE, "/a", "tracker18"), &["/a"]);
    open_tracker18(&desk);
    let before = open_project_now(&desk);
    desk.open_project(Path::new("/a"), "tracker18");
    assert_shown_as_a_loss_the_follow_loop_finds(&desk, &before);
    let (_, _, old, lost, _, _) = shown(&desk);
    assert!(lost.is_some());
    assert_eq!(old.as_deref(), Some(words::OLD));
    assert_the_opening_ended_as_today(&desk, 0);
}

#[test]
fn a_lost_opening_on_another_core_leaves_the_open_project_untouched() {
    let desk = ready(lost_mocks(OTHER_CORE, "/b", "ledger"), &["/a", "/b"]);
    desk.update(|session| {
        for listed in session.instances_mut() {
            if listed.entry.folder == Path::new("/b") {
                listed.found_core = Some(PathBuf::from(OTHER_CORE));
            }
        }
        session
            .connections
            .record(Path::new(OTHER_CORE), &offering(true));
    });
    open_tracker18(&desk);
    let before = shown(&desk);
    desk.open_project(Path::new("/b"), "ledger");
    let after = shown(&desk);
    assert_eq!(after, before, "no old mark, no lost line, the same words");
    assert!(after.2.is_none() && after.3.is_none());
    assert_the_opening_ended_as_today(&desk, 1);
}

#[test]
fn the_next_answer_after_an_openings_loss_shows_reading_again_and_clears_the_marks() {
    let mut mocks = lost_mocks(CORE, "/a", "ledger");
    mocks
        .journey
        .expect_offers()
        .times(1)
        .returning(|_, _| Offered::Connected {
            generation: Generation(2),
            offers: all_offered(),
        });
    mocks
        .journey
        .expect_read_journey()
        .times(1)
        .returning(|_| Answer::Read {
            generation: Generation(2),
            value: journey(),
        });
    mocks
        .journey
        .expect_read_change_step()
        .returning(|_| Answer::Read {
            generation: Generation(2),
            value: ChangeStep {
                state_file: "/work/state.json".into(),
                status: ChangeStatus::NothingPending,
                change: None,
                steps: vec![],
            },
        });
    mocks
        .journey
        .expect_read_walk_states()
        .returning(|_| Answer::Read {
            generation: Generation(2),
            value: running_walks(),
        });
    let desk = ready(mocks, &["/a"]);
    open_tracker18(&desk);
    desk.open_project(Path::new("/a"), "ledger");
    assert!(shown(&desk).3.is_some());
    desk.follow_once();
    let (_, _, old, lost, reading_again, _) = shown(&desk);
    assert!(reading_again.is_some(), "Reading again shows");
    assert!(old.is_none() && lost.is_none());
}

/// Lands a lost answer to an opening of ledger that asked while the core stood at `noted`, the
/// way `ask_and_apply` does once the answer arrives.
fn land_a_lost_answer(desk: &Desk, noted: Option<Generation>) {
    desk.update(|session| {
        let token = session.begin_opening(PathBuf::from("/a"), "ledger".into());
        let at = ReadingAt {
            core: PathBuf::from(CORE),
            instance: PathBuf::from("/a"),
            project: "ledger".into(),
        };
        let asked = Asked {
            token,
            generation: noted,
        };
        let answer = Answer::Lost {
            cause: LossCause::Exited,
        };
        land(session, asked, &at, answer, &moment());
    });
}

/// The core's server answered a listing of generation `generation` since the opening asked.
fn core_lists_again(desk: &Desk, generation: u64) {
    desk.update(|session| {
        session.connections.record(
            Path::new(CORE),
            &Offered::Connected {
                generation: Generation(generation),
                offers: all_offered(),
            },
        );
    });
}

/// tracker18 stays not lost, and its header, title and parts stay what they were (CP-629); the
/// opening's field is withdrawn as today and nothing opened.
fn assert_the_late_answer_changed_nothing(desk: &Desk, before: &Shown) {
    let after = shown(desk);
    assert_eq!(
        &after, before,
        "state, title, old, lost, reading again and parts"
    );
    assert!(after.2.is_none() && after.3.is_none());
    assert_eq!(after.1, words::STATE_WALK_RUNNING);
    assert!(
        desk.lock()
            .session
            .project
            .as_ref()
            .is_some_and(|open| { open.lost_since.is_none() && open.name == "tracker18" })
    );
    let Body::ProjectView { list, .. } = desk.wait_for_view(None).body else {
        panic!("the project view stays the body");
    };
    let field = list[0].field.clone().expect("the instance shows the field");
    assert_eq!(
        field.withdrawn.as_deref(),
        Some(words::WITHDRAWN_UNREACHABLE)
    );
}

#[test]
fn a_lost_opening_answer_after_the_core_listed_again_marks_nothing_on_the_open_project() {
    let desk = ready(Mocks::new(), &["/a"]);
    open_tracker18(&desk);
    let before = shown(&desk);
    core_lists_again(&desk, 2);
    land_a_lost_answer(&desk, Some(Generation(1)));
    assert_the_late_answer_changed_nothing(&desk, &before);
}

#[test]
fn a_lost_opening_answer_after_the_core_answered_a_reading_marks_nothing_on_the_open_project() {
    let desk = ready(Mocks::new(), &["/a"]);
    open_tracker18(&desk);
    let before = shown(&desk);
    core_lists_again(&desk, 2);
    desk.update(|session| {
        let project = session.project.as_mut().expect("a project is open");
        project.walk_states.generation = Some(Generation(2));
    });
    land_a_lost_answer(&desk, Some(Generation(1)));
    assert_the_late_answer_changed_nothing(&desk, &before);
}

#[test]
fn a_listing_at_the_same_generation_taken_after_the_ask_still_marks_the_open_project_lost() {
    let desk = ready(Mocks::new(), &["/a"]);
    open_tracker18(&desk);
    core_lists_again(&desk, 1);
    land_a_lost_answer(&desk, Some(Generation(1)));
    let (_, _, old, lost, _, _) = shown(&desk);
    assert!(lost.is_some(), "the same server process: not late");
    assert_eq!(old.as_deref(), Some(words::OLD));
}

#[test]
fn a_core_with_no_connection_when_the_opening_asked_counts_as_older_than_any_generation() {
    let desk = ready(Mocks::new(), &["/a"]);
    desk.update(|session| session.connections = Connections::default());
    open_tracker18(&desk);
    core_lists_again(&desk, 1);
    land_a_lost_answer(&desk, None);
    let (_, _, old, lost, _, _) = shown(&desk);
    assert!(
        lost.is_none() && old.is_none(),
        "a connection came after the ask"
    );
    assert!(
        desk.lock()
            .session
            .project
            .as_ref()
            .is_some_and(|open| open.lost_since.is_none())
    );
}
