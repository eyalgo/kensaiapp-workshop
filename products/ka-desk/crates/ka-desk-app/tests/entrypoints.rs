//! Layer 2: the Tauri command handlers' registered names against the core's command tags.

use std::collections::BTreeSet;
use std::path::PathBuf;

use ka_desk_app::entrypoints::commands::REGISTERED;
use ka_desk_core::{Command, CopyTarget, ViewAsk};

/// One of each command the core parses, with the fields it needs.
fn one_of_each_command() -> Vec<Command> {
    vec![
        Command::ReadView {
            after: Some(3),
            ask: Some(ViewAsk::CloseNotice),
        },
        Command::AddInstance {},
        Command::ChooseInstanceCore {
            instance: PathBuf::from("/work/kensai"),
        },
        Command::RemoveInstance {
            instance: PathBuf::from("/work/kensai"),
        },
        Command::CopyPath {
            target: CopyTarget::NoticePath,
        },
        Command::OpenKensaiappHelp {},
    ]
}

fn tag_of(command: &Command) -> String {
    let json = serde_json::to_value(command).expect("a command serializes");
    json["command"]
        .as_str()
        .expect("a command carries its tag")
        .to_owned()
}

#[test]
fn registered_commands_are_exactly_the_six_named() {
    let named: BTreeSet<&str> = [
        "read_view",
        "add_instance",
        "choose_instance_core",
        "remove_instance",
        "copy_path",
        "open_kensaiapp_help",
    ]
    .into();

    assert_eq!(REGISTERED.len(), 6);
    assert_eq!(REGISTERED.iter().copied().collect::<BTreeSet<_>>(), named);
}

#[test]
fn every_registered_name_is_a_command_tag_the_core_parses() {
    let tags: BTreeSet<String> = one_of_each_command().iter().map(tag_of).collect();
    assert_eq!(
        tags,
        REGISTERED.iter().map(|name| (*name).to_owned()).collect()
    );

    for command in one_of_each_command() {
        let json = serde_json::to_value(&command).expect("a command serializes");
        let parsed: Command = serde_json::from_value(json).expect("the tag parses back");
        assert_eq!(parsed, command);
    }
    let unknown = serde_json::json!({ "command": "open_anything" });
    assert!(serde_json::from_value::<Command>(unknown).is_err());
}
