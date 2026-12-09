use std::collections::HashSet;
use std::io::ErrorKind;
use std::path::PathBuf;

use super::Failure;
use crate::ports::{CoreCheck, LoginFailure, NativeFailure, Unreadable};

const ALLOWED_KEYS: [&str; 5] = ["folder", "tool", "path", "set_aside_to", "category"];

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
    ]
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
    assert_eq!(names.len(), 9);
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
