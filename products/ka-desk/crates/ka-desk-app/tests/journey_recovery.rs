//! Layer 2: the real desk over the real journey adapter, whose servers are scripts. A server that
//! exits leaves the open project's readings in place, marked old; the next tick starts a new
//! process and the project is read again; a server on another core is not touched.

mod common;

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use ka_desk_app::adapters::journey_server::Deadlines;
use ka_desk_app::adapters::journey_server::fakes::{Action, Script};
use ka_desk_app::adapters::journey_server::launcher::StartSpec;
use ka_desk_core::{Body, Failure, LossCause, Outcome, PartKey, Reading, View};

use common::composed::{Composed, compose, healthy_server, settings_with};

const INSTANCE: &str = "/work/inst-a";
const OTHER_INSTANCE: &str = "/work/inst-b";
const CORE_A: &str = "/work/core-a";
const CORE_B: &str = "/work/core-b";

/// A server that answers like a healthy one until its second `read_change_step`, and then exits.
fn exiting_on_the_second_change_step() -> Script {
    let mut inner = healthy_server();
    let mut asked = 0;
    Box::new(move |line| {
        if line.contains("tools/call") && line.contains("read_change_step") {
            asked += 1;
            if asked >= 2 {
                return vec![Action::Exit];
            }
        }
        inner(line)
    })
}

/// The first server started on `core_a` exits on its second change-step reading; every server
/// after it, and every server on another core, is healthy.
fn script_for_core_a_dying_once() -> impl Fn(&StartSpec) -> Script + Send + Sync + 'static {
    let started_on_a = Arc::new(AtomicUsize::new(0));
    move |spec| {
        let on_a = spec.program.starts_with(CORE_A);
        if on_a && started_on_a.fetch_add(1, Ordering::SeqCst) == 0 {
            exiting_on_the_second_change_step()
        } else {
            healthy_server()
        }
    }
}

/// The project open on `INSTANCE`, its core connected and read once.
fn with_project_open(placements: &[(&str, &str)]) -> Composed {
    let instances: Vec<&str> = placements.iter().map(|(instance, _)| *instance).collect();
    let composed = compose(
        placements,
        settings_with(&instances),
        script_for_core_a_dying_once(),
        Deadlines::default(),
    );
    composed.desk.follow_once();
    assert_eq!(
        composed.desk.open_project(Path::new(INSTANCE), "tracker18"),
        Outcome::Done
    );
    composed.desk.follow_once();
    composed
}

fn project_view(composed: &Composed) -> View {
    let view = composed.desk.wait_for_view(None);
    assert!(
        matches!(view.body, Body::ProjectView { .. }),
        "the project view stays the body"
    );
    view
}

fn old_lines_of(view: &View, key: PartKey) -> usize {
    let Body::ProjectView { parts, .. } = &view.body else {
        panic!("the project view");
    };
    parts
        .iter()
        .find(|part| part.key == key)
        .expect("every part is there")
        .lines
        .iter()
        .filter(|line| line.old.is_some())
        .count()
}

#[test]
fn an_open_projects_readings_are_kept_and_marked_old_when_its_server_exits() {
    let composed = with_project_open(&[(INSTANCE, CORE_A)]);
    let fresh = project_view(&composed);
    let Body::ProjectView { lost, old, .. } = &fresh.body else {
        panic!("the project view");
    };
    assert_eq!((lost, old), (&None, &None), "the reading was fresh");

    composed.desk.follow_once();
    let view = project_view(&composed);
    let Body::ProjectView { lost, .. } = &view.body else {
        panic!("the project view");
    };
    assert!(lost.is_some(), "the lost line shows");
    for key in [PartKey::Running, PartKey::Stands, PartKey::Walked] {
        assert!(
            old_lines_of(&view, key) > 0,
            "{key:?} keeps its reading, marked old"
        );
    }
    let lost_lines: Vec<_> = composed
        .failures
        .all()
        .into_iter()
        .filter(|failure| matches!(failure, Failure::JourneyServerLost { .. }))
        .collect();
    assert_eq!(lost_lines.len(), 1, "one line for the loss");
    assert!(matches!(
        lost_lines[0],
        Failure::JourneyServerLost {
            reading: Some(Reading::ChangeStep),
            cause: LossCause::Exited,
            ..
        }
    ));
}

#[test]
fn a_new_process_answers_at_the_next_tick_and_reading_again_shows() {
    let composed = with_project_open(&[(INSTANCE, CORE_A)]);
    composed.desk.follow_once();
    assert_eq!(composed.launcher.starts().len(), 1);

    composed.desk.follow_once();
    assert_eq!(composed.launcher.starts().len(), 2, "a new process started");
    let view = project_view(&composed);
    let Body::ProjectView {
        lost,
        reading_again,
        ..
    } = &view.body
    else {
        panic!("the project view");
    };
    assert_eq!(lost, &None, "the lost line is gone");
    assert!(reading_again.is_some(), "\"Reading again\" shows");
    for key in [PartKey::Running, PartKey::Stands, PartKey::Walked] {
        assert_eq!(old_lines_of(&view, key), 0, "{key:?} is fresh again");
    }
}

#[test]
fn an_instance_on_another_core_keeps_its_connected_state() {
    let composed = with_project_open(&[(INSTANCE, CORE_A), (OTHER_INSTANCE, CORE_B)]);
    composed.desk.follow_once();
    let view = project_view(&composed);
    let Body::ProjectView { list, lost, .. } = &view.body else {
        panic!("the project view");
    };
    assert!(lost.is_some(), "the core that lost its server shows it");
    let field_a = list[0].field.as_ref().expect("the first instance's field");
    let field_b = list[1].field.as_ref().expect("the other instance's field");
    assert!(!field_a.offered && field_a.withdrawn.is_some());
    assert!(field_b.offered && field_b.withdrawn.is_none());
    let programs: Vec<_> = composed
        .launcher
        .starts()
        .iter()
        .map(|start| start.program.clone())
        .collect();
    assert_eq!(programs.len(), 2, "one server a core, and none restarted");
}
