use serde_json::{Value, json};

use super::{
    Body, Controls, InstanceRef, Line, LineState, LineStateKind, Mark, Notice, OpenNow, Part,
    PartKey, ProjectField, Removal, Row, Scene, SceneKind, SceneObject, StateKind, ToolEntry, View,
};

fn removal() -> Removal {
    Removal {
        label: "Remove from the list".into(),
        label_name: None,
        confirmation: "Remove it?".into(),
        keep: "Keep it".into(),
        remove: "Remove it".into(),
        removed_announcement: "Removed".into(),
    }
}

fn controls() -> Controls {
    Controls {
        copy_path: "Copy path".into(),
        copied: "Copied".into(),
        copy_address: "Copy address".into(),
        close_notice: "Close notice".into(),
        path_copied: "Path copied".into(),
        address_copied: "Address copied".into(),
        pause_motion: "Pause motion".into(),
        motion_paused: "Motion paused".into(),
        motion_reduced: "Motion reduced by macOS".into(),
    }
}

fn row(missing: Option<&str>) -> Row {
    Row {
        id: "/work/inst".into(),
        name: "inst".into(),
        path: "/work/inst".into(),
        missing: missing.map(str::to_string),
        projects_line: "Projects can't be shown yet.".into(),
        no_core: None,
        copy_path_name: None,
        field: None,
        open_now: None,
        removal: removal(),
    }
}

fn view_with(body: Body) -> View {
    View {
        revision: 3,
        title: "Project list".into(),
        header: "KensaiApp".into(),
        notice: None,
        list_status: None,
        body,
        controls: controls(),
        kensaiapp_address: "https://example.test/kensaiapp".into(),
        reduced_motion: false,
    }
}

fn json_of(view: &View) -> Value {
    serde_json::to_value(view).expect("a view serializes")
}

fn every_body() -> Vec<(Body, &'static str)> {
    vec![
        (
            Body::CheckingTools {
                message: "Checking".into(),
            },
            "checking_tools",
        ),
        (
            Body::MissingTools {
                message: "Missing".into(),
                tools: vec![ToolEntry {
                    name: "uv".into(),
                    how_to_get: "Start there".into(),
                }],
                check_again: "Check again".into(),
                looking: None,
            },
            "missing_tools",
        ),
        (
            Body::FirstUse {
                heading: "Add".into(),
                explanation: "An instance".into(),
                choose: "Choose".into(),
                no_kensaiapp: "Get it".into(),
            },
            "first_use",
        ),
        (
            Body::LookingForCore {
                instance_name: "inst".into(),
                message: "Looking".into(),
            },
            "looking_for_core",
        ),
        (
            Body::CoreChoosing {
                instance: InstanceRef {
                    id: "/work/inst".into(),
                    name: "inst".into(),
                },
                message: "Can't find".into(),
                kept_unusable: None,
                refusal: None,
                checking: None,
                choose: "Choose".into(),
                removal: Box::new(removal()),
            },
            "core_choosing",
        ),
        (
            Body::ProjectList {
                instances: vec![row(None)],
            },
            "project_list",
        ),
        (project_view(), "project_view"),
    ]
}

fn line(key: &str, text: &str) -> Line {
    Line {
        key: key.into(),
        text: text.into(),
        path: None,
        old: None,
        state: None,
        lines: vec![],
        marks_change: false,
        unseen: false,
        mark: None,
    }
}

fn parts() -> Vec<Part> {
    [
        (PartKey::Waits, "Waits"),
        (PartKey::Stands, "Stands"),
        (PartKey::Next, "Next"),
        (PartKey::Walked, "Walked"),
    ]
    .into_iter()
    .map(|(key, heading)| Part {
        key,
        heading: heading.into(),
        lines: vec![line("a", "A line")],
    })
    .collect()
}

fn project_view() -> Body {
    Body::ProjectView {
        open_serial: 1,
        instance: InstanceRef {
            id: "/work/inst".into(),
            name: "inst".into(),
        },
        project: "demo".into(),
        state: "Read just now".into(),
        state_kind: StateKind::Other,
        state_mark: None,
        old: None,
        lost: None,
        reading_again: None,
        parts: parts(),
        list: vec![row(None)],
        scene: scene(),
    }
}

fn scene() -> Scene {
    let object = |key: &str, kind, name: &str| SceneObject {
        key: key.into(),
        kind,
        name: name.into(),
        running: false,
        done: false,
        moves: None,
        words: None,
    };
    Scene {
        path: true,
        objects: vec![
            object("stone-0", SceneKind::Stone, "plan"),
            object("gate-0", SceneKind::Gate, "Walk it"),
            object("post-0", SceneKind::Post, "Harbour gate"),
        ],
    }
}

#[test]
fn a_project_view_body_serializes_its_scene_with_the_contract_names() {
    let value = json_of(&view_with(project_view()));
    assert_eq!(
        value["body"]["scene"],
        json!({"path": true, "objects": [
            {"key": "stone-0", "kind": "stone", "name": "plan"},
            {"key": "gate-0", "kind": "gate", "name": "Walk it"},
            {"key": "post-0", "kind": "post", "name": "Harbour gate"}
        ]})
    );

    let mut empty = project_view();
    if let Body::ProjectView { scene, .. } = &mut empty {
        *scene = Scene {
            path: false,
            objects: vec![],
        };
    }
    assert_eq!(
        json_of(&view_with(empty))["body"]["scene"],
        json!({"path": false, "objects": []})
    );
}

#[test]
fn a_view_serializes_to_the_contract_field_names() {
    let mut view = view_with(Body::ProjectList {
        instances: vec![row(Some("Missing"))],
    });
    view.notice = Some(Notice {
        message: "Moved aside".into(),
        path: "/s/old.json".into(),
    });
    view.list_status = Some("Not saved".into());
    let expected = json!({
        "revision": 3,
        "title": "Project list",
        "header": "KensaiApp",
        "notice": {"message": "Moved aside", "path": "/s/old.json"},
        "list_status": "Not saved",
        "body": {
            "screen": "project_list",
            "instances": [{
                "id": "/work/inst",
                "name": "inst",
                "path": "/work/inst",
                "missing": "Missing",
                "projects_line": "Projects can't be shown yet.",
                "removal": {
                    "label": "Remove from the list",
                    "confirmation": "Remove it?",
                    "keep": "Keep it",
                    "remove": "Remove it",
                    "removed_announcement": "Removed"
                }
            }]
        },
        "controls": {
            "copy_path": "Copy path",
            "copied": "Copied",
            "copy_address": "Copy address",
            "close_notice": "Close notice",
            "path_copied": "Path copied",
            "address_copied": "Address copied",
            "pause_motion": "Pause motion",
            "motion_paused": "Motion paused",
            "motion_reduced": "Motion reduced by macOS"
        },
        "kensaiapp_address": "https://example.test/kensaiapp",
        "reduced_motion": false
    });
    assert_eq!(json_of(&view), expected);
}

#[test]
fn each_body_carries_its_screen_tag() {
    let bodies = every_body();
    assert_eq!(bodies.len(), 7);
    for (body, tag) in bodies {
        let value = json_of(&view_with(body));
        assert_eq!(value["body"]["screen"], tag);
    }
}

#[test]
fn optional_fields_are_absent_not_null_when_unset() {
    let value = json_of(&view_with(Body::ProjectList {
        instances: vec![row(None)],
    }));
    assert!(value.get("notice").is_none());
    assert!(value.get("list_status").is_none());
    let first = &value["body"]["instances"][0];
    for key in ["missing", "no_core", "copy_path_name"] {
        assert!(first.get(key).is_none(), "{key} must be absent");
    }
    assert!(first["removal"].get("label_name").is_none());
}

#[test]
fn every_view_round_trips_through_json() {
    for (body, _) in every_body() {
        let view = view_with(body);
        let text = serde_json::to_string(&view).expect("a view serializes");
        let back: View = serde_json::from_str(&text).expect("a view parses");
        assert_eq!(back, view);
    }
}

#[test]
fn a_project_view_body_serializes_with_its_wire_names() {
    let value = json_of(&view_with(project_view()));
    let body = &value["body"];
    assert_eq!(body["screen"], "project_view");
    assert_eq!(
        body["instance"],
        json!({"id": "/work/inst", "name": "inst"})
    );
    assert_eq!(body["project"], "demo");
    assert_eq!(body["state"], "Read just now");
    let keys: Vec<&str> = body["parts"]
        .as_array()
        .expect("parts is a list")
        .iter()
        .map(|part| part["key"].as_str().expect("a key"))
        .collect();
    assert_eq!(keys, ["waits", "stands", "next", "walked"]);
    assert_eq!(body["parts"][0]["heading"], "Waits");
    assert_eq!(
        body["parts"][0]["lines"][0],
        json!({"key": "a", "text": "A line"})
    );
    assert_eq!(body["list"][0]["id"], "/work/inst");
}

#[test]
fn an_unset_field_of_the_project_view_is_absent() {
    let value = json_of(&view_with(project_view()));
    let body = &value["body"];
    for key in ["old", "lost", "reading_again"] {
        assert!(body.get(key).is_none(), "{key} must be absent");
    }
    let first = &body["parts"][0]["lines"][0];
    for key in ["path", "old", "lines"] {
        assert!(first.get(key).is_none(), "{key} must be absent");
    }
}

#[test]
fn a_project_view_always_serializes_its_state_kind() {
    for (kind, written) in [
        (StateKind::WaitingCount, "waiting_count"),
        (StateKind::WalkRunning, "walk_running"),
        (StateKind::Other, "other"),
    ] {
        assert_eq!(serde_json::to_value(kind).unwrap(), written);
        let back: StateKind = serde_json::from_value(json!(written)).unwrap();
        assert_eq!(back, kind);

        let mut body = project_view();
        if let Body::ProjectView { state_kind, .. } = &mut body {
            *state_kind = kind;
        }
        assert_eq!(json_of(&view_with(body))["body"]["state_kind"], written);
    }
    assert_eq!(
        json_of(&view_with(project_view()))["body"]["state_kind"],
        "other"
    );
}

#[test]
fn a_project_view_with_every_field_set_carries_each_one() {
    let mut body = project_view();
    if let Body::ProjectView {
        old,
        lost,
        reading_again,
        parts,
        ..
    } = &mut body
    {
        *old = Some("Old since 10:02".into());
        *lost = Some("Lost".into());
        *reading_again = Some("Reading again".into());
        parts[0].lines[0] = Line {
            key: "a".into(),
            text: "A line".into(),
            path: Some("/work/inst/x".into()),
            old: Some("Old".into()),
            state: None,
            lines: vec![line("b", "Nested")],
            marks_change: false,
            unseen: false,
            mark: None,
        };
    }
    let value = json_of(&view_with(body));
    let body = &value["body"];
    assert_eq!(body["old"], "Old since 10:02");
    assert_eq!(body["lost"], "Lost");
    assert_eq!(body["reading_again"], "Reading again");
    let first = &body["parts"][0]["lines"][0];
    assert_eq!(first["path"], "/work/inst/x");
    assert_eq!(first["old"], "Old");
    assert_eq!(first["lines"][0], json!({"key": "b", "text": "Nested"}));
}

#[test]
fn a_row_with_a_field_and_an_open_now_line_serializes_them_and_a_row_without_them_does_not() {
    let plain = serde_json::to_value(row(None)).expect("a row serializes");
    assert!(plain.get("field").is_none());
    assert!(plain.get("open_now").is_none());

    let mut full = row(None);
    full.field = Some(ProjectField {
        label: "Project name".into(),
        label_name: Some("Project name for inst".into()),
        open: "Open".into(),
        open_name: Some("Open for inst".into()),
        offered: true,
        withdrawn: Some("Not offered".into()),
        reading: Some("Reading".into()),
        refusal: Some("No such project".into()),
        unusable: Some("Could not use".into()),
    });
    full.open_now = Some(OpenNow {
        project: "demo".into(),
        text: "Open now".into(),
    });
    let value = serde_json::to_value(&full).expect("a row serializes");
    assert_eq!(
        value["field"],
        json!({
            "label": "Project name",
            "label_name": "Project name for inst",
            "open": "Open",
            "open_name": "Open for inst",
            "offered": true,
            "withdrawn": "Not offered",
            "reading": "Reading",
            "refusal": "No such project",
            "unusable": "Could not use"
        })
    );
    assert_eq!(
        value["open_now"],
        json!({"project": "demo", "text": "Open now"})
    );

    let mut bare = row(None);
    bare.field = Some(ProjectField {
        label: "Project name".into(),
        label_name: None,
        open: "Open".into(),
        open_name: None,
        offered: false,
        withdrawn: None,
        reading: None,
        refusal: None,
        unusable: None,
    });
    let value = serde_json::to_value(&bare).expect("a row serializes");
    assert_eq!(
        value["field"],
        json!({"label": "Project name", "open": "Open", "offered": false})
    );
}

#[test]
fn reduced_motion_is_always_written() {
    let mut view = view_with(project_view());

    for reduced in [false, true] {
        view.reduced_motion = reduced;

        assert_eq!(json_of(&view)["reduced_motion"], json!(reduced));
    }
}

#[test]
fn running_and_marks_change_are_absent_when_false() {
    let mut body = project_view();
    let unset = json_of(&view_with(body.clone()));
    assert_eq!(
        unset["body"]["parts"][0]["lines"][0].get("marks_change"),
        None
    );
    assert_eq!(unset["body"]["scene"]["objects"][0].get("running"), None);

    if let Body::ProjectView { parts, scene, .. } = &mut body {
        parts[0].lines[0].marks_change = true;
        scene.objects[0].running = true;
    }
    let set = json_of(&view_with(body));

    assert_eq!(set["body"]["parts"][0]["lines"][0]["marks_change"], true);
    assert_eq!(set["body"]["scene"]["objects"][0]["running"], true);
}

#[test]
fn a_line_without_a_mark_and_a_view_without_a_state_mark_serialize_as_before() {
    let value = json_of(&view_with(project_view()));

    assert_eq!(value["body"].get("state_mark"), None);
    assert_eq!(value["body"]["parts"][0]["lines"][0].get("mark"), None);
    let read: Line = serde_json::from_value(json!({"key": "a", "text": "A line"}))
        .expect("a line with no mark reads");
    assert_eq!(read.mark, None);
}

#[test]
fn a_marked_line_serializes_its_key_and_text() {
    let mut marked = line("a", "A line");
    marked.mark = Some(Mark {
        key: "mark-1".into(),
        text: "New · just now".into(),
    });

    let value = serde_json::to_value(&marked).expect("a line serializes");

    assert_eq!(
        value["mark"],
        json!({"key": "mark-1", "text": "New · just now"})
    );
}

#[test]
fn a_project_view_with_a_state_mark_serializes_it() {
    let mut body = project_view();
    if let Body::ProjectView { state_mark, .. } = &mut body {
        *state_mark = Some(Mark {
            key: "mark-2".into(),
            text: "Updated · just now".into(),
        });
    }

    let value = json_of(&view_with(body));

    assert_eq!(
        value["body"]["state_mark"],
        json!({"key": "mark-2", "text": "Updated · just now"})
    );
}

#[test]
fn a_project_view_always_serializes_its_successful_opening_as_a_number() {
    for serial in [0, 42, u64::MAX] {
        let mut body = project_view();
        if let Body::ProjectView { open_serial, .. } = &mut body {
            *open_serial = serial;
        }
        let mut value = serde_json::to_value(body).unwrap();
        assert_eq!(value["open_serial"].as_u64(), Some(serial));
        value.as_object_mut().unwrap().remove("open_serial");
        assert!(
            serde_json::from_value::<Body>(value).is_err(),
            "the opening serial is required"
        );
    }
    for (body, name) in every_body() {
        if name != "project_view" {
            assert!(
                serde_json::to_value(body)
                    .unwrap()
                    .get("open_serial")
                    .is_none()
            );
        }
    }
}

#[test]
fn successful_opening_and_optional_marks_round_trip_independently() {
    for line_mark in [false, true] {
        for header_mark in [false, true] {
            let mut body = project_view();
            if let Body::ProjectView {
                open_serial,
                parts,
                state_mark,
                ..
            } = &mut body
            {
                *open_serial = 73;
                parts[0].lines[0].mark = line_mark.then(|| Mark {
                    key: "mark-1".into(),
                    text: "New · 2 min ago".into(),
                });
                *state_mark = header_mark.then(|| Mark {
                    key: "mark-2".into(),
                    text: "Updated · 5 min ago".into(),
                });
            }
            let value = serde_json::to_value(&body).unwrap();
            let back: Body = serde_json::from_value(value.clone()).unwrap();
            assert_eq!(back, body);
            let round_trip = serde_json::to_value(back).unwrap();
            assert_eq!(round_trip, value);
            assert_eq!(round_trip["open_serial"], 73);
            let line = &round_trip["parts"][0]["lines"][0];
            assert_eq!(
                line.get("mark").cloned(),
                line_mark.then(|| json!({"key": "mark-1", "text": "New · 2 min ago"}))
            );
            assert_eq!(
                round_trip.get("state_mark").cloned(),
                header_mark.then(|| json!({"key": "mark-2", "text": "Updated · 5 min ago"}))
            );
        }
    }
}

#[test]
fn a_scene_object_with_moves_serializes_it() {
    let object = SceneObject {
        key: "stone-0".into(),
        kind: SceneKind::Stone,
        name: "plan".into(),
        running: true,
        done: false,
        moves: Some("mark-3".into()),
        words: None,
    };
    assert_eq!(
        serde_json::to_value(&object).unwrap(),
        json!({"key": "stone-0", "kind": "stone", "name": "plan", "running": true, "moves": "mark-3"})
    );
}

#[test]
fn a_scene_object_without_moves_has_no_moves_key() {
    let object = SceneObject {
        key: "gate-0".into(),
        kind: SceneKind::Gate,
        name: "Walk it".into(),
        running: false,
        done: false,
        moves: None,
        words: None,
    };
    let value = serde_json::to_value(&object).unwrap();
    assert!(value.get("moves").is_none());
    assert_eq!(
        value,
        json!({"key": "gate-0", "kind": "gate", "name": "Walk it"})
    );
}

#[test]
fn a_line_with_a_done_state_serialises_its_kind_and_its_word() {
    let mut done = line("step-0", "Step: plan");
    done.state = Some(LineState {
        kind: LineStateKind::Done,
        text: "done".into(),
    });
    let value = serde_json::to_value(&done).unwrap();
    assert_eq!(value["state"], json!({"kind": "done", "text": "done"}));
}

#[test]
fn a_line_without_a_state_carries_no_state_key() {
    let value = serde_json::to_value(line("step-0", "Step: plan")).unwrap();
    assert!(value.get("state").is_none());
}

#[test]
fn a_done_stone_serialises_done_true_and_not_running() {
    let stone = SceneObject {
        key: "stone-0".into(),
        kind: SceneKind::Stone,
        name: "plan".into(),
        running: false,
        done: true,
        moves: None,
        words: None,
    };
    assert_eq!(
        serde_json::to_value(&stone).unwrap(),
        json!({"key": "stone-0", "kind": "stone", "name": "plan", "done": true})
    );
}

#[test]
fn a_stone_that_is_not_done_carries_no_done_key() {
    let stone = SceneObject {
        key: "stone-0".into(),
        kind: SceneKind::Stone,
        name: "plan".into(),
        running: true,
        done: false,
        moves: None,
        words: None,
    };
    let value = serde_json::to_value(&stone).unwrap();
    assert!(value.get("done").is_none());
}

#[test]
fn the_json_of_a_stone_carries_words_beside_name() {
    let stone = SceneObject {
        key: "stone-0".into(),
        kind: SceneKind::Stone,
        name: "code-integrity".into(),
        running: true,
        done: false,
        moves: None,
        words: Some("Code Integrity".into()),
    };
    assert_eq!(
        serde_json::to_value(&stone).unwrap(),
        json!({"key": "stone-0", "kind": "stone", "name": "code-integrity", "running": true, "words": "Code Integrity"})
    );
}

#[test]
fn the_json_of_a_gate_and_a_post_is_unchanged() {
    for (kind, key) in [(SceneKind::Gate, "gate-0"), (SceneKind::Post, "post-0")] {
        let object = SceneObject {
            key: key.into(),
            kind,
            name: "Walk it".into(),
            running: false,
            done: false,
            moves: None,
            words: None,
        };
        assert!(
            serde_json::to_value(&object)
                .unwrap()
                .get("words")
                .is_none(),
            "{key}"
        );
    }
}
