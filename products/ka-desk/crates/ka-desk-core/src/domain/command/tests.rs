use std::path::PathBuf;

use super::{Command, CopyTarget, Outcome, Reply, ViewAsk};

fn parse(json: &str) -> Result<Command, serde_json::Error> {
    serde_json::from_str(json)
}

#[test]
fn each_command_json_parses_to_its_variant() {
    let cases = [
        (
            r#"{"command":"read_view","after":4,"ask":"check_tools_again"}"#,
            Command::ReadView {
                after: Some(4),
                ask: Some(ViewAsk::CheckToolsAgain),
            },
        ),
        (
            r#"{"command":"read_view","after":null,"ask":"close_notice"}"#,
            Command::ReadView {
                after: None,
                ask: Some(ViewAsk::CloseNotice),
            },
        ),
        (r#"{"command":"add_instance"}"#, Command::AddInstance {}),
        (
            r#"{"command":"choose_instance_core","instance":"/work/inst"}"#,
            Command::ChooseInstanceCore {
                instance: PathBuf::from("/work/inst"),
            },
        ),
        (
            r#"{"command":"remove_instance","instance":"/work/inst"}"#,
            Command::RemoveInstance {
                instance: PathBuf::from("/work/inst"),
            },
        ),
        (
            r#"{"command":"copy_path","target":"notice_path"}"#,
            Command::CopyPath {
                target: CopyTarget::NoticePath,
            },
        ),
        (
            r#"{"command":"copy_path","target":"kensaiapp_address"}"#,
            Command::CopyPath {
                target: CopyTarget::KensaiappAddress,
            },
        ),
        (
            r#"{"command":"copy_path","target":{"instance_path":"/work/inst"}}"#,
            Command::CopyPath {
                target: CopyTarget::InstancePath(PathBuf::from("/work/inst")),
            },
        ),
        (
            r#"{"command":"open_kensaiapp_help"}"#,
            Command::OpenKensaiappHelp {},
        ),
    ];
    for (json, expected) in cases {
        assert_eq!(parse(json).expect(json), expected, "{json}");
    }
}

#[test]
fn open_kensaiapp_help_with_an_address_field_is_refused() {
    let json = r#"{"command":"open_kensaiapp_help","address":"https://example.test/"}"#;
    assert!(parse(json).is_err());
}

#[test]
fn copy_path_with_a_raw_path_is_refused() {
    assert!(parse(r#"{"command":"copy_path","target":"/etc/passwd"}"#).is_err());
    assert!(parse(r#"{"command":"copy_path","target":{"path":"/etc/passwd"}}"#).is_err());
    assert!(parse(r#"{"command":"copy_path","path":"/etc/passwd"}"#).is_err());
}

#[test]
fn an_unknown_command_or_field_is_refused() {
    assert!(parse(r#"{"command":"delete_everything"}"#).is_err());
    assert!(parse(r#"{"command":"add_instance","folder":"/x"}"#).is_err());
    assert!(parse(r#"{"command":"read_view","after":1,"ask":null,"extra":true}"#).is_err());
    assert!(parse(r#"{"command":"remove_instance","instance":"/x","force":true}"#).is_err());
}

#[test]
fn an_outcome_serializes_to_its_snake_case_word() {
    let words = [
        (Outcome::Done, r#""done""#),
        (Outcome::Cancelled, r#""cancelled""#),
        (Outcome::Refused, r#""refused""#),
        (Outcome::Busy, r#""busy""#),
    ];
    for (outcome, json) in words {
        assert_eq!(
            serde_json::to_string(&outcome).expect("an outcome serializes"),
            json
        );
    }
}

#[test]
fn a_reply_serializes_as_a_view_or_an_outcome() {
    let outcome = serde_json::to_string(&Reply::Outcome(Outcome::Busy)).expect("serializes");
    assert_eq!(outcome, r#"{"outcome":"busy"}"#);
}

#[test]
fn open_project_round_trips_on_the_wire_and_a_field_it_does_not_name_is_refused() {
    let command = Command::OpenProject {
        instance: PathBuf::from("/work/inst"),
        project: "tracker18".into(),
    };
    let json = r#"{"command":"open_project","instance":"/work/inst","project":"tracker18"}"#;
    assert_eq!(parse(json).expect("open_project parses"), command);
    let written = serde_json::to_string(&command).expect("a command serializes");
    assert_eq!(parse(&written).expect("it round-trips"), command);

    let extra = r#"{"command":"open_project","instance":"/work/inst","project":"x","path":"/etc"}"#;
    assert!(parse(extra).is_err(), "a field it does not name is refused");
    let missing = r#"{"command":"open_project","instance":"/work/inst"}"#;
    assert!(parse(missing).is_err());
}

#[test]
fn shown_path_and_close_list_round_trip_on_the_wire() {
    let copy = Command::CopyPath {
        target: CopyTarget::ShownPath("/p/specs.md".into()),
    };
    let json = r#"{"command":"copy_path","target":{"shown_path":"/p/specs.md"}}"#;
    assert_eq!(parse(json).expect("shown_path parses"), copy);
    let written = serde_json::to_string(&copy).expect("a command serializes");
    assert_eq!(parse(&written).expect("it round-trips"), copy);

    let close = Command::ReadView {
        after: None,
        ask: Some(ViewAsk::CloseList),
    };
    let json = r#"{"command":"read_view","after":null,"ask":"close_list"}"#;
    assert_eq!(parse(json).expect("close_list parses"), close);
    let written = serde_json::to_string(&close).expect("a command serializes");
    assert_eq!(parse(&written).expect("it round-trips"), close);
}
