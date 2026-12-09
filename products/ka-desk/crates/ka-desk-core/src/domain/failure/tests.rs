use std::collections::HashSet;
use std::io::ErrorKind;
use std::path::PathBuf;

use super::Failure;
use crate::domain::{LossCause, Reading, UnusableKind};
use crate::ports::{CoreCheck, LoginFailure, NativeFailure, Unreadable};

const ALLOWED_KEYS: [&str; 8] = [
    "folder",
    "tool",
    "path",
    "set_aside_to",
    "category",
    "instance",
    "project",
    "reading",
];

fn every_variant() -> Vec<Failure> {
    vec![
        Failure::LoginShellFailed(LoginFailure::TimedOut),
        Failure::ToolMissing { tool: "uv".into() },
        Failure::CoreNotFound {
            instance: PathBuf::from("/work/inst"),
        },
        Failure::ChosenCoreRefused {
            instance: PathBuf::from("/work/inst"),
            check: CoreCheck::LacksEntries,
        },
        Failure::SettingUnreadable {
            set_aside_to: PathBuf::from("/s/settings.unreadable-1.json"),
            why: Unreadable::NotParseable,
        },
        Failure::SetAsideFailed {
            path: PathBuf::from("/s/settings.json"),
            why: Unreadable::UnknownKey,
            failure: ErrorKind::PermissionDenied,
        },
        Failure::SaveFailed {
            path: PathBuf::from("/s/settings.json"),
            failure: ErrorKind::StorageFull,
        },
        Failure::CopyFailed {
            failure: NativeFailure::Refused,
        },
        Failure::HelpHandoffFailed {
            failure: NativeFailure::Unavailable,
        },
        did_not_start(),
        lost_with_everything(),
        unusable(),
        refused(),
    ]
}

fn did_not_start() -> Failure {
    Failure::JourneyServerDidNotStart {
        core: PathBuf::from("/core"),
        cause: LossCause::DidNotStart,
    }
}

fn lost_with_everything() -> Failure {
    Failure::JourneyServerLost {
        core: PathBuf::from("/core"),
        instance: Some(PathBuf::from("/work/inst")),
        project: Some("tracker18".to_string()),
        reading: Some(Reading::WalkStates),
        cause: LossCause::NoAnswer,
    }
}

fn unusable() -> Failure {
    Failure::AnswerUnusable {
        instance: PathBuf::from("/work/inst"),
        project: "tracker18".to_string(),
        reading: Reading::Journey,
        kind: UnusableKind::MissingField,
    }
}

fn refused() -> Failure {
    Failure::ProjectRefused {
        instance: PathBuf::from("/work/inst"),
        project: "trakcer18".to_string(),
    }
}

fn value_of(failure: &Failure, key: &str) -> Option<String> {
    failure
        .fields()
        .into_iter()
        .find(|(name, _)| *name == key)
        .map(|(_, value)| value)
}

#[test]
fn every_failure_has_its_own_stable_name() {
    let names: HashSet<&str> = every_variant().iter().map(Failure::what).collect();
    assert_eq!(names.len(), 13);
}

#[test]
fn a_missing_tool_names_the_tool() {
    let failure = Failure::ToolMissing { tool: "uv".into() };
    assert_eq!(value_of(&failure, "tool").as_deref(), Some("uv"));
}

#[test]
fn a_set_aside_failure_names_the_file_and_the_error_category() {
    let failure = Failure::SetAsideFailed {
        path: PathBuf::from("/s/settings.json"),
        why: Unreadable::NotParseable,
        failure: ErrorKind::PermissionDenied,
    };
    let keys: Vec<&str> = failure.fields().iter().map(|(key, _)| *key).collect();
    assert_eq!(keys, vec!["path", "category"]);
    assert_eq!(
        value_of(&failure, "path").as_deref(),
        Some("/s/settings.json")
    );
    assert_eq!(
        value_of(&failure, "category").as_deref(),
        Some("permission denied")
    );
}

#[test]
fn the_login_failure_names_its_kind_and_nothing_of_the_shell_output() {
    let kinds = [
        (
            LoginFailure::CouldNotStart(ErrorKind::NotFound),
            "could_not_start",
        ),
        (LoginFailure::Exited(Some(3)), "exited"),
        (LoginFailure::PrintedNoPath, "printed_no_path"),
        (LoginFailure::TimedOut, "timed_out"),
    ];
    for (login, category) in kinds {
        let failure = Failure::LoginShellFailed(login);
        assert_eq!(failure.fields(), vec![("category", category.to_string())]);
    }
}

#[test]
fn fields_name_only_declared_safe_keys() {
    for failure in every_variant() {
        for (key, _) in failure.fields() {
            assert!(
                ALLOWED_KEYS.contains(&key),
                "{} carries the undeclared key {key}",
                failure.what()
            );
        }
    }
}

#[test]
fn each_new_failure_has_its_own_stable_name() {
    let new = [
        did_not_start(),
        lost_with_everything(),
        unusable(),
        refused(),
    ];
    let new_names: HashSet<&str> = new.iter().map(Failure::what).collect();
    assert_eq!(new_names.len(), 4);
    let old_names: HashSet<&str> = every_variant()[..9].iter().map(Failure::what).collect();
    assert!(new_names.is_disjoint(&old_names));
}

#[test]
fn a_journey_server_that_did_not_start_names_its_core_and_the_cause() {
    assert_eq!(
        did_not_start().fields(),
        vec![
            ("folder", "/core".to_string()),
            ("category", "did_not_start".to_string())
        ]
    );
}

#[test]
fn a_lost_server_names_the_core_the_project_the_reading_and_the_cause_when_it_has_them() {
    let failure = lost_with_everything();
    assert_eq!(value_of(&failure, "folder").as_deref(), Some("/core"));
    assert_eq!(
        value_of(&failure, "instance").as_deref(),
        Some("/work/inst")
    );
    assert_eq!(value_of(&failure, "project").as_deref(), Some("tracker18"));
    assert_eq!(
        value_of(&failure, "reading").as_deref(),
        Some("walk_states")
    );
    assert_eq!(value_of(&failure, "category").as_deref(), Some("no_answer"));

    let bare = Failure::JourneyServerLost {
        core: PathBuf::from("/core"),
        instance: None,
        project: None,
        reading: None,
        cause: LossCause::Exited,
    };
    let keys: Vec<&str> = bare.fields().iter().map(|(key, _)| *key).collect();
    assert_eq!(keys, vec!["folder", "category"]);
}

#[test]
fn an_unusable_answer_names_the_reading_and_the_kind_and_carries_no_body() {
    let failure = unusable();
    let keys: Vec<&str> = failure.fields().iter().map(|(key, _)| *key).collect();
    assert_eq!(keys, vec!["instance", "project", "reading", "category"]);
    assert_eq!(value_of(&failure, "reading").as_deref(), Some("journey"));
    assert_eq!(
        value_of(&failure, "category").as_deref(),
        Some("missing_field")
    );
}

#[test]
fn a_refused_project_names_the_instance_and_the_project_and_carries_no_text() {
    let failure = refused();
    let keys: Vec<&str> = failure.fields().iter().map(|(key, _)| *key).collect();
    assert_eq!(keys, vec!["instance", "project"]);
    assert_eq!(value_of(&failure, "project").as_deref(), Some("trakcer18"));
}
