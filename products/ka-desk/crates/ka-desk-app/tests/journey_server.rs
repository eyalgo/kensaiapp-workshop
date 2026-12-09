//! Layer 2: the journey server adapter over scripted MCP servers. No test starts the real core's
//! server (NFDR § 9); each server is a script the recording launcher runs in-process.

mod common;

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use ka_desk_app::adapters::journey_server::fakes::{RecordingLauncher, Reply, ScriptedMcp};
use ka_desk_app::adapters::journey_server::launcher::{StartSpec, start_line};
use ka_desk_app::adapters::journey_server::{Deadlines, JourneyServers};
use ka_desk_core::{
    Answer, Generation, JourneyServer, LossCause, Offered, Offers, ReadingAt, SearchPath,
    UnusableKind,
};
use serde_json::{Value, json};

use common::RecordingLog;
use common::composed::valid;

const JOURNEY: &str = "read_journey";
const CHANGE_STEP: &str = "read_change_step";
const WALK_STATES: &str = "read_walk_states";
const READINGS: [&str; 3] = [JOURNEY, CHANGE_STEP, WALK_STATES];
const GIVEN_PATH: &str = "/usr/bin:/bin";

/// How an answer came out, whatever its value.
#[derive(Debug, PartialEq, Eq)]
enum Outcome {
    Read(Generation),
    Refused(Generation, String),
    Unusable(Generation, UnusableKind),
    NotOffered,
    Lost(LossCause),
}

fn outcome<T>(answer: Answer<T>) -> Outcome {
    match answer {
        Answer::Read { generation, .. } => Outcome::Read(generation),
        Answer::Refused { generation, text } => Outcome::Refused(generation, text),
        Answer::Unusable { generation, kind } => Outcome::Unusable(generation, kind),
        Answer::NotOffered => Outcome::NotOffered,
        Answer::Lost { cause } => Outcome::Lost(cause),
    }
}

/// Reads the tool's reading and reduces the answer to its outcome.
fn read(servers: &JourneyServers, tool: &str, at: &ReadingAt) -> Outcome {
    match tool {
        JOURNEY => outcome(servers.read_journey(at)),
        CHANGE_STEP => outcome(servers.read_change_step(at)),
        WALK_STATES => outcome(servers.read_walk_states(at)),
        other => panic!("{other} is not a reading"),
    }
}

/// The key each reading's answer must hold, and a value of the wrong type for it.
fn required_key(tool: &str) -> (&'static str, Value) {
    match tool {
        JOURNEY => ("seed_picked", json!("yes")),
        CHANGE_STEP => ("status", json!(5)),
        WALK_STATES => ("walks", json!("none")),
        other => panic!("{other} is not a reading"),
    }
}

fn core() -> PathBuf {
    PathBuf::from("/work/core-a")
}

fn at(core: &Path) -> ReadingAt {
    ReadingAt {
        core: core.to_path_buf(),
        instance: PathBuf::from("/work/kensai"),
        project: "tracker18".into(),
    }
}

fn search_path() -> SearchPath {
    SearchPath::from_path_value(GIVEN_PATH)
}

/// A launcher whose every server is the scripted one `make` builds.
fn launcher_of(make: impl Fn() -> ScriptedMcp + Send + Sync + 'static) -> Arc<RecordingLauncher> {
    Arc::new(RecordingLauncher::new(move |_| make().script()))
}

fn servers_over(launcher: &Arc<RecordingLauncher>) -> JourneyServers {
    servers_with(launcher, Deadlines::default())
}

fn servers_with(launcher: &Arc<RecordingLauncher>, deadlines: Deadlines) -> JourneyServers {
    JourneyServers::new(
        Box::new(Arc::clone(launcher)),
        Arc::new(RecordingLog::default()),
        deadlines,
    )
}

/// A server offering every reading, answering `tool` with `reply`.
fn answering(tool: &'static str, reply: Reply) -> impl Fn() -> ScriptedMcp + Send + Sync {
    move || ScriptedMcp::new(&READINGS).answering(tool, reply.clone())
}

/// Connects to the core and reads the tool once.
fn connect_and_read(servers: &JourneyServers, tool: &str) -> Outcome {
    let core = core();
    assert!(matches!(
        servers.offers(&core, &search_path()),
        Offered::Connected { .. }
    ));
    read(servers, tool, &at(&core))
}

fn without(mut value: Value, key: &str) -> Value {
    value.as_object_mut().expect("an object").remove(key);
    value
}

fn with(mut value: Value, key: &str, replacement: Value) -> Value {
    value[key] = replacement;
    value
}

#[test]
fn a_reading_with_a_field_missing_is_unusable_of_that_kind() {
    for tool in READINGS {
        let (key, _) = required_key(tool);
        let broken = without(valid(tool), key);
        let servers = servers_over(&launcher_of(answering(tool, Reply::Structured(broken))));

        assert_eq!(
            connect_and_read(&servers, tool),
            Outcome::Unusable(Generation(1), UnusableKind::MissingField),
            "{tool}"
        );
    }
}

#[test]
fn a_reading_with_a_value_of_the_wrong_type_is_unusable_of_that_kind() {
    for tool in READINGS {
        let (key, wrong) = required_key(tool);
        let broken = with(valid(tool), key, wrong);
        let servers = servers_over(&launcher_of(answering(tool, Reply::Structured(broken))));

        assert_eq!(
            connect_and_read(&servers, tool),
            Outcome::Unusable(Generation(1), UnusableKind::WrongType),
            "{tool}"
        );
    }
}

/// `read_walk_states`' valid answer with its first walk's first step replaced.
fn walk_states_with_step(step: Value) -> Value {
    let mut answer = valid(WALK_STATES);
    answer["walks"][0]["steps"] = json!([step]);
    answer
}

#[test]
fn a_walk_step_with_null_where_the_server_declares_a_string_is_unusable_wrong_type() {
    // CP-77 checks the answer whole against the declared shape: a step's `step`, `run`, `row`
    // and `document` are strings, and only `move` may be null.
    for key in ["step", "run", "row", "document"] {
        let broken = walk_states_with_step(json!({ key: null }));
        let servers = servers_over(&launcher_of(answering(
            WALK_STATES,
            Reply::Structured(broken),
        )));
        assert_eq!(
            connect_and_read(&servers, WALK_STATES),
            Outcome::Unusable(Generation(1), UnusableKind::WrongType),
            "{key}"
        );
    }
    let moved = walk_states_with_step(json!({"row": "3", "move": null}));
    let servers = servers_over(&launcher_of(answering(
        WALK_STATES,
        Reply::Structured(moved),
    )));
    assert_eq!(
        connect_and_read(&servers, WALK_STATES),
        Outcome::Read(Generation(1))
    );
}

#[test]
fn a_latest_report_of_a_kind_outside_its_closed_set_is_unusable_wrong_type() {
    let report = |kind: &str| {
        with(
            valid(WALK_STATES),
            "latest_report",
            json!({"path": "/work/r.md", "kind": kind, "written_at": null, "readable": true}),
        )
    };
    let servers = servers_over(&launcher_of(answering(
        WALK_STATES,
        Reply::Structured(report("a-guess")),
    )));
    assert_eq!(
        connect_and_read(&servers, WALK_STATES),
        Outcome::Unusable(Generation(1), UnusableKind::WrongType)
    );
    for kind in ["shukuba-refine", "nemawashi-refine"] {
        let servers = servers_over(&launcher_of(answering(
            WALK_STATES,
            Reply::Structured(report(kind)),
        )));
        assert_eq!(
            connect_and_read(&servers, WALK_STATES),
            Outcome::Read(Generation(1)),
            "{kind}"
        );
    }
}

#[test]
fn a_line_that_is_not_json_is_unusable_not_json() {
    for tool in READINGS {
        let reply = Reply::Line("this is not json".into());
        let servers = servers_over(&launcher_of(answering(tool, reply)));

        assert_eq!(
            connect_and_read(&servers, tool),
            Outcome::Unusable(Generation(1), UnusableKind::NotJson),
            "{tool}"
        );
    }
}

#[test]
fn an_error_object_is_unusable_protocol_error() {
    for tool in READINGS {
        let servers = servers_over(&launcher_of(answering(tool, Reply::ProtocolError)));

        assert_eq!(
            connect_and_read(&servers, tool),
            Outcome::Unusable(Generation(1), UnusableKind::ProtocolError),
            "{tool}"
        );
    }
}

#[test]
fn is_error_true_is_refused_with_the_text_exactly() {
    let items = vec![
        json!({"type": "text", "text": "No journey folder for project 'trakcer18' "}),
        json!({"type": "image", "data": "aGk=", "mimeType": "image/png"}),
        json!({"type": "text", "text": "under '/work/kensai'"}),
    ];
    for tool in READINGS {
        let servers = servers_over(&launcher_of(answering(tool, Reply::Refused(items.clone()))));

        assert_eq!(
            connect_and_read(&servers, tool),
            Outcome::Refused(
                Generation(1),
                "No journey folder for project 'trakcer18' under '/work/kensai'".into()
            ),
            "{tool}"
        );
    }
}

#[test]
fn a_valid_answer_is_read_with_its_generation() {
    for tool in READINGS {
        let servers = servers_over(&launcher_of(answering(
            tool,
            Reply::Structured(valid(tool)),
        )));

        assert_eq!(
            connect_and_read(&servers, tool),
            Outcome::Read(Generation(1)),
            "{tool}"
        );
    }
    // And the value is typed: the journey's trail is counted and its stations are kept.
    let servers = servers_over(&launcher_of(answering(
        JOURNEY,
        Reply::Structured(valid(JOURNEY)),
    )));
    let core = core();
    servers.offers(&core, &search_path());
    let Answer::Read { value, .. } = servers.read_journey(&at(&core)) else {
        panic!("the journey is read");
    };
    assert_eq!(value.trail_entries, 1);
    assert_eq!(value.open_stations.len(), 1);
}

#[test]
fn a_notification_with_no_id_is_skipped_while_waiting_for_the_reply() {
    let tool = JOURNEY;
    let launcher = launcher_of(move || {
        ScriptedMcp::new(&READINGS)
            .answering(tool, Reply::Structured(valid(tool)))
            .with_a_notification_before_each_reply()
    });
    let servers = servers_over(&launcher);

    assert_eq!(
        connect_and_read(&servers, tool),
        Outcome::Read(Generation(1))
    );
}

#[test]
fn the_start_is_the_locked_python_pair_under_the_core_with_path_only() {
    let launcher = launcher_of(|| ScriptedMcp::new(&READINGS));
    let servers = servers_over(&launcher);
    let core = core();

    servers.offers(&core, &search_path());

    let (program, args) = start_line(&core);
    assert_eq!(
        launcher.starts(),
        vec![StartSpec {
            program,
            args,
            path: OsString::from(GIVEN_PATH),
        }]
    );
    assert!(
        launcher.starts()[0]
            .args
            .iter()
            .all(|argument| argument != "--role")
    );
}

#[test]
fn two_instances_of_one_core_share_one_start_and_two_cores_start_two() {
    let launcher = launcher_of(|| ScriptedMcp::new(&READINGS));
    let servers = servers_over(&launcher);
    let (core_a, core_b) = (core(), PathBuf::from("/work/core-b"));
    let other_instance = ReadingAt {
        instance: PathBuf::from("/work/other"),
        ..at(&core_a)
    };

    servers.offers(&core_a, &search_path());
    servers.offers(&other_instance.core, &search_path());
    assert_eq!(launcher.starts().len(), 1);

    servers.offers(&core_b, &search_path());
    assert_eq!(launcher.starts().len(), 2);
}

#[test]
fn every_call_names_instance_root_and_project() {
    let handles = Arc::new(std::sync::Mutex::new(Vec::new()));
    let shared = Arc::clone(&handles);
    let launcher = launcher_of(move || {
        let mcp = ScriptedMcp::new(&READINGS)
            .answering(JOURNEY, Reply::Structured(valid(JOURNEY)))
            .answering(CHANGE_STEP, Reply::Structured(valid(CHANGE_STEP)))
            .answering(WALK_STATES, Reply::Structured(valid(WALK_STATES)));
        shared.lock().expect("handles").push(mcp.handle());
        mcp
    });
    let servers = servers_over(&launcher);
    let core = core();
    servers.offers(&core, &search_path());

    for tool in READINGS {
        read(&servers, tool, &at(&core));
    }

    let made = handles.lock().expect("handles")[0].calls();
    assert_eq!(made.len(), 3);
    for (call, tool) in made.iter().zip(READINGS) {
        assert_eq!(call["name"], tool);
        assert_eq!(call["arguments"]["instance_root"], "/work/kensai");
        assert_eq!(call["arguments"]["project"], "tracker18");
    }
}

#[test]
fn a_reading_absent_and_then_listed_is_used_only_once_listed() {
    let handles = Arc::new(std::sync::Mutex::new(Vec::new()));
    let shared = Arc::clone(&handles);
    let launcher = launcher_of(move || {
        let mcp = ScriptedMcp::new(&[JOURNEY])
            .answering(CHANGE_STEP, Reply::Structured(valid(CHANGE_STEP)));
        shared.lock().expect("handles").push(mcp.handle());
        mcp
    });
    let servers = servers_over(&launcher);
    let core = core();
    let Offered::Connected { offers, .. } = servers.offers(&core, &search_path()) else {
        panic!("the server connects");
    };
    assert_eq!(
        offers,
        Offers {
            journey: true,
            change_step: false,
            walk_states: false
        }
    );

    // Before: not offered, and no call is sent.
    assert_eq!(read(&servers, CHANGE_STEP, &at(&core)), Outcome::NotOffered);
    let handle = handles.lock().expect("handles")[0].clone();
    assert!(handle.calls().is_empty());

    // After the next `offers`: the tool is listed and the reading is read.
    handle.set_tools(&[JOURNEY, CHANGE_STEP]);
    servers.offers(&core, &search_path());
    assert_eq!(
        read(&servers, CHANGE_STEP, &at(&core)),
        Outcome::Read(Generation(1))
    );
    assert_eq!(handle.calls().len(), 1);
}

#[test]
fn a_listed_move_or_launcher_tool_is_never_called() {
    let handles = Arc::new(std::sync::Mutex::new(Vec::new()));
    let shared = Arc::clone(&handles);
    let launcher = launcher_of(move || {
        let mcp = ScriptedMcp::new(&[
            "ask_shukuba_retire",
            "start_walk",
            JOURNEY,
            CHANGE_STEP,
            WALK_STATES,
        ])
        .answering(JOURNEY, Reply::Structured(valid(JOURNEY)))
        .answering(CHANGE_STEP, Reply::Structured(valid(CHANGE_STEP)))
        .answering(WALK_STATES, Reply::Structured(valid(WALK_STATES)));
        shared.lock().expect("handles").push(mcp.handle());
        mcp
    });
    let servers = servers_over(&launcher);
    let core = core();
    servers.offers(&core, &search_path());

    for tool in READINGS {
        read(&servers, tool, &at(&core));
    }

    let names: Vec<Value> = handles.lock().expect("handles")[0]
        .calls()
        .iter()
        .map(|call| call["name"].clone())
        .collect();
    assert_eq!(
        names,
        [json!(JOURNEY), json!(CHANGE_STEP), json!(WALK_STATES)]
    );
}

#[test]
fn a_server_that_exits_mid_run_is_lost_and_the_next_offers_starts_a_new_process_with_a_higher_generation()
 {
    let (core_a, core_b) = (core(), PathBuf::from("/work/core-b"));
    let starts_of_a = Arc::new(AtomicUsize::new(0));
    let counting = Arc::clone(&starts_of_a);
    let a_folder = core_a.clone();
    let launcher = Arc::new(RecordingLauncher::new(move |spec| {
        let mut mcp =
            ScriptedMcp::new(&READINGS).answering(JOURNEY, Reply::Structured(valid(JOURNEY)));
        // The first server of core A exits when it is asked for the journey.
        if spec.program.starts_with(&a_folder) && counting.fetch_add(1, Ordering::SeqCst) == 0 {
            mcp = mcp.answering(JOURNEY, Reply::Exit);
        }
        mcp.script()
    }));
    let servers = servers_over(&launcher);

    let Offered::Connected {
        generation: first, ..
    } = servers.offers(&core_a, &search_path())
    else {
        panic!("core A connects");
    };
    servers.offers(&core_b, &search_path());
    assert_eq!(
        read(&servers, JOURNEY, &at(&core_a)),
        Outcome::Lost(LossCause::Exited)
    );

    // The other core's server answers as before.
    assert_eq!(
        read(&servers, JOURNEY, &at(&core_b)),
        Outcome::Read(Generation(1))
    );
    // The next `offers` starts a new process for core A, with a higher generation.
    let Offered::Connected {
        generation: second, ..
    } = servers.offers(&core_a, &search_path())
    else {
        panic!("core A connects again");
    };
    assert!(second > first, "{first:?} then {second:?}");
    assert_eq!(launcher.starts().len(), 3);
}

#[test]
fn a_server_that_never_answers_is_lost_with_no_answer_after_the_deadline() {
    let launcher = launcher_of(answering(JOURNEY, Reply::Silent));
    let servers = servers_with(
        &launcher,
        Deadlines {
            reading: Duration::from_millis(200),
            handshake: Duration::from_secs(5),
        },
    );

    assert_eq!(
        connect_and_read(&servers, JOURNEY),
        Outcome::Lost(LossCause::NoAnswer)
    );
}

#[test]
fn a_line_past_the_size_cap_is_lost() {
    let launcher = launcher_of(answering(JOURNEY, Reply::Oversized));
    let servers = servers_over(&launcher);

    assert_eq!(
        connect_and_read(&servers, JOURNEY),
        Outcome::Lost(LossCause::Unrecoverable)
    );
    // The process was ended, so the next `offers` starts a new one.
    servers.offers(&core(), &search_path());
    assert_eq!(launcher.starts().len(), 2);
}
