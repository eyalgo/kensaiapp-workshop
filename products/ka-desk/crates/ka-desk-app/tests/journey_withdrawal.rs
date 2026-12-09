//! Layer 2: the real desk over the real journey adapter, whose server is a script whose listed
//! tools change. While `read_journey` is not listed no call for it is sent and the two parts it
//! feeds say they cannot be shown yet; once it is listed again both draw its answer, and the
//! desk is not reopened (CP-119).

mod common;

use std::path::Path;
use std::sync::{Arc, Mutex};

use ka_desk_app::adapters::journey_server::Deadlines;
use ka_desk_app::adapters::journey_server::fakes::{McpHandle, Reply, ScriptedMcp};
use ka_desk_core::{Body, Line, Outcome, PartKey, View, words};

use common::composed::{Composed, compose, settings_with, valid};

const INSTANCE: &str = "/work/inst-a";
const CORE: &str = "/work/core-a";
const JOURNEY: &str = "read_journey";
const CHANGE_STEP: &str = "read_change_step";
const WALK_STATES: &str = "read_walk_states";
const READINGS: [&str; 3] = [JOURNEY, CHANGE_STEP, WALK_STATES];

/// The desk with "tracker18" open on a server that lists the three readings, and the hold the
/// test keeps on that server.
fn with_project_open() -> (Composed, McpHandle) {
    let handles = Arc::new(Mutex::new(Vec::new()));
    let shared = Arc::clone(&handles);
    let composed = compose(
        &[(INSTANCE, CORE)],
        settings_with(&[INSTANCE]),
        move |_| {
            let mcp = READINGS
                .iter()
                .fold(ScriptedMcp::new(&READINGS), |mcp, tool| {
                    mcp.answering(tool, Reply::Structured(valid(tool)))
                });
            shared.lock().expect("handles").push(mcp.handle());
            mcp.script()
        },
        Deadlines::default(),
    );
    composed.desk.follow_once();
    assert_eq!(
        composed.desk.open_project(Path::new(INSTANCE), "tracker18"),
        Outcome::Done
    );
    composed.desk.follow_once();
    let handle = handles.lock().expect("handles")[0].clone();
    (composed, handle)
}

fn part(view: &View, key: PartKey) -> Vec<Line> {
    let Body::ProjectView { parts, .. } = &view.body else {
        panic!("the project view stays the body, found {:?}", view.body);
    };
    parts
        .iter()
        .find(|part| part.key == key)
        .expect("every part is there")
        .lines
        .clone()
}

fn keys(lines: &[Line]) -> Vec<&str> {
    lines.iter().map(|line| line.key.as_str()).collect()
}

fn journey_calls(handle: &McpHandle) -> usize {
    handle
        .calls()
        .iter()
        .filter(|call| call["name"] == JOURNEY)
        .count()
}

#[test]
fn a_journey_reading_the_server_stops_listing_is_not_called_and_is_used_again_once_listed() {
    let (composed, handle) = with_project_open();
    let starts = composed.launcher.starts().len();
    let opened = composed.desk.wait_for_view(None);
    assert!(keys(&part(&opened, PartKey::Stands)).contains(&"open-0"));
    assert_eq!(keys(&part(&opened, PartKey::Walked))[0], "count");
    let calls_before = journey_calls(&handle);
    assert!(
        calls_before > 0,
        "the project opened on a read_journey answer"
    );

    // Withdrawn: no call is sent, and neither part draws a line from the earlier answer.
    handle.set_tools(&[CHANGE_STEP, WALK_STATES]);
    composed.desk.follow_once();
    assert_eq!(journey_calls(&handle), calls_before, "no read_journey call");
    let withdrawn = composed.desk.wait_for_view(None);
    let stands = part(&withdrawn, PartKey::Stands);
    assert_eq!(stands[0].key, "journey-unavailable");
    assert_eq!(stands[0].text, words::STANDS_CANNOT_BE_SHOWN);
    assert!(!keys(&stands).contains(&"open-0") && !keys(&stands).contains(&"seed"));
    let walked = part(&withdrawn, PartKey::Walked);
    assert_eq!(walked[0].key, "count-unavailable");
    assert_eq!(walked[0].text, words::WALKED_COUNT_CANNOT_BE_SHOWN);
    assert!(!keys(&walked).contains(&"count"));

    // Listed again: the reading is called in that tick and both parts draw its answer.
    handle.set_tools(&READINGS);
    composed.desk.follow_once();
    assert_eq!(
        journey_calls(&handle),
        calls_before + 1,
        "read_journey is read"
    );
    let back = composed.desk.wait_for_view(None);
    let stands = part(&back, PartKey::Stands);
    assert!(keys(&stands).contains(&"open-0"));
    assert!(!keys(&stands).contains(&"journey-unavailable"));
    let walked = part(&back, PartKey::Walked);
    assert_eq!(walked[0].key, "count");
    assert_eq!(walked[0].text, "1 station");
    assert_eq!(
        composed.launcher.starts().len(),
        starts,
        "the desk was not reopened"
    );
}
