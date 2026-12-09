use serde_json::{Value, json};

use super::{Body, Controls, InstanceRef, Notice, Removal, Row, ToolEntry, View};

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
    ]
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
            "address_copied": "Address copied"
        },
        "kensaiapp_address": "https://example.test/kensaiapp"
    });
    assert_eq!(json_of(&view), expected);
}

#[test]
fn each_body_carries_its_screen_tag() {
    let bodies = every_body();
    assert_eq!(bodies.len(), 6);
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
fn a_view_round_trips() {
    for (body, _) in every_body() {
        let view = view_with(body);
        let text = serde_json::to_string(&view).expect("a view serializes");
        let back: View = serde_json::from_str(&text).expect("a view parses");
        assert_eq!(back, view);
    }
}
