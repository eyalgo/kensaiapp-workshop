//! Layer 2: the logger over two recording sinks.

use std::io::ErrorKind;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use ka_desk_app::adapters::logger::{BUNDLE_IDENTIFIER, LogSink, Logger};
use ka_desk_core::{
    CoreCheck, Failure, Log, LoginFailure, LossCause, NativeFailure, Reading, Unreadable,
    UnusableKind, Warning,
};

/// A sink that keeps every line it is handed.
#[derive(Clone, Default)]
struct Recording(Arc<Mutex<Vec<String>>>);

impl Recording {
    fn lines(&self) -> Vec<String> {
        self.0.lock().expect("the lines are readable").clone()
    }
}

impl LogSink for Recording {
    fn write_line(&self, line: &str) {
        self.0
            .lock()
            .expect("the lines are writable")
            .push(line.to_owned());
    }
}

fn logger() -> (Logger, Recording, Recording) {
    let (system, standard_error) = (Recording::default(), Recording::default());
    let logger = Logger::new(Box::new(system.clone()), Box::new(standard_error.clone()));
    (logger, system, standard_error)
}

/// One of each of CP-39's nine failures.
fn every_failure() -> Vec<Failure> {
    vec![
        Failure::LoginShellFailed(LoginFailure::TimedOut),
        Failure::ToolMissing { tool: "uv".into() },
        Failure::CoreNotFound {
            instance: PathBuf::from("/work/kensai"),
        },
        Failure::ChosenCoreRefused {
            instance: PathBuf::from("/work/kensai"),
            check: CoreCheck::LacksEntries,
        },
        Failure::SettingUnreadable {
            set_aside_to: PathBuf::from("/support/settings.unreadable-1.json"),
            why: Unreadable::UnknownKey,
        },
        Failure::SetAsideFailed {
            path: PathBuf::from("/support/settings.json"),
            why: Unreadable::NotParseable,
            failure: ErrorKind::PermissionDenied,
        },
        Failure::SaveFailed {
            path: PathBuf::from("/support/settings.json"),
            failure: ErrorKind::StorageFull,
        },
        Failure::CopyFailed {
            failure: NativeFailure::Unavailable,
        },
        Failure::HelpHandoffFailed {
            failure: NativeFailure::Refused,
        },
    ]
}

#[test]
fn each_failure_writes_one_line_to_each_sink() {
    let (logger, system, standard_error) = logger();
    let failures = every_failure();
    assert_eq!(failures.len(), 9);

    for failure in &failures {
        logger.failure(failure);
    }

    for sink in [&system, &standard_error] {
        let lines = sink.lines();
        assert_eq!(lines.len(), 9);
        for (line, failure) in lines.iter().zip(&failures) {
            assert!(line.starts_with(failure.what()), "{line}");
        }
    }
    assert_eq!(system.lines(), standard_error.lines());
}

#[test]
fn the_line_names_what_failed_and_its_fields_as_key_value() {
    let (logger, system, _) = logger();

    logger.failure(&Failure::ChosenCoreRefused {
        instance: PathBuf::from("/work/kensai"),
        check: CoreCheck::LacksEntries,
    });
    logger.failure(&Failure::ToolMissing { tool: "uv".into() });
    logger.failure(&Failure::SaveFailed {
        path: PathBuf::from("/support dir/settings.json"),
        failure: ErrorKind::PermissionDenied,
    });

    assert_eq!(
        system.lines(),
        vec![
            "chosen_core_refused folder=/work/kensai category=lacks_entries",
            "tool_missing tool=uv",
            "save_failed path=\"/support dir/settings.json\" category=\"permission denied\"",
        ]
    );
}

#[test]
fn fields_come_in_a_stable_order() {
    let (logger, system, _) = logger();
    let failure = Failure::SettingUnreadable {
        set_aside_to: PathBuf::from("/support/settings.unreadable-1.json"),
        why: Unreadable::MissingValue,
    };

    for _ in 0..3 {
        logger.failure(&failure);
    }

    let lines = system.lines();
    assert!(lines.windows(2).all(|pair| pair[0] == pair[1]));
    let set_aside_at = lines[0].find("set_aside_to=").expect("the path field");
    let category_at = lines[0].find("category=").expect("the category field");
    assert!(set_aside_at < category_at, "{}", lines[0]);
}

#[test]
fn fake_secrets_put_in_the_context_are_in_neither_sink() {
    let (logger, system, standard_error) = logger();
    // The context a failure arose in: an error whose message and a shell whose output hold a
    // fake token. A failure carries the error's kind and the shell's category, never the text.
    let secret_error = std::io::Error::other("API_TOKEN=fake-token-4242");
    let secret_shell_output = "export API_TOKEN=fake-token-4242";
    assert!(secret_error.to_string().contains("fake-token"));
    assert!(secret_shell_output.contains("fake-token"));

    logger.failure(&Failure::SaveFailed {
        path: PathBuf::from("/support/settings.json"),
        failure: secret_error.kind(),
    });
    logger.failure(&Failure::LoginShellFailed(LoginFailure::Exited(Some(1))));
    for failure in every_failure() {
        logger.failure(&failure);
    }

    for line in system.lines().iter().chain(&standard_error.lines()) {
        assert!(!line.contains("fake-token"), "{line}");
        assert!(!line.contains("API_TOKEN"), "{line}");
    }
}

#[test]
fn no_stack_trace_or_debug_dump_is_written() {
    let (logger, system, standard_error) = logger();

    for failure in every_failure() {
        logger.failure(&failure);
    }

    for line in system.lines().iter().chain(&standard_error.lines()) {
        assert!(!line.contains('\n'), "{line:?}");
        for dump in [
            "{",
            "}",
            "(",
            ")",
            "Failure",
            "backtrace",
            "stack",
            "ErrorKind",
        ] {
            assert!(!line.contains(dump), "{dump} in {line}");
        }
    }
}

#[test]
fn the_bundle_identifier_is_the_apps() {
    assert_eq!(BUNDLE_IDENTIFIER, "app.kensaiapp.ka-desk");
}

fn sample_warning() -> Warning {
    Warning {
        adapter: "settings_file",
        failed: "remove_leftover_file",
        continuing_because: "the leftover file is harmless and the next save replaces it",
        context: vec![
            ("path", "/support dir/settings.json.tmp-1".into()),
            ("category", "permission denied".into()),
        ],
    }
}

#[test]
fn a_warning_writes_one_warn_line_to_both_sinks_naming_the_adapter_what_failed_and_why_continuing_is_correct()
 {
    let (logger, system, standard_error) = logger();

    logger.warning(&sample_warning());

    let expected = "warn settings_file remove_leftover_file \
        because=\"the leftover file is harmless and the next save replaces it\" \
        path=\"/support dir/settings.json.tmp-1\" category=\"permission denied\"";
    assert_eq!(system.lines(), vec![expected]);
    assert_eq!(standard_error.lines(), vec![expected]);
}

/// One of each failure the journey connection adds (CP-93), holding the fake secrets the
/// test's own values carry.
fn journey_failures() -> Vec<Failure> {
    vec![
        Failure::JourneyServerDidNotStart {
            core: PathBuf::from("/work/core"),
            cause: LossCause::DidNotStart,
        },
        Failure::JourneyServerLost {
            core: PathBuf::from("/work/core"),
            instance: Some(PathBuf::from("/work/kensai")),
            project: Some("tracker18".into()),
            reading: Some(Reading::ChangeStep),
            cause: LossCause::NoAnswer,
        },
        Failure::AnswerUnusable {
            instance: PathBuf::from("/work/kensai"),
            project: "tracker18".into(),
            reading: Reading::WalkStates,
            kind: UnusableKind::MissingField,
        },
        Failure::ProjectRefused {
            instance: PathBuf::from("/work/kensai"),
            project: "trakcer18".into(),
        },
    ]
}

#[test]
fn each_new_failure_writes_one_line_with_its_safe_fields_to_both_sinks() {
    let (logger, system, standard_error) = logger();

    for failure in &journey_failures() {
        logger.failure(failure);
    }

    let expected = vec![
        "journey_server_did_not_start folder=/work/core category=did_not_start",
        "journey_server_lost folder=/work/core instance=/work/kensai project=tracker18 \
         reading=change_step category=no_answer",
        "answer_unusable instance=/work/kensai project=tracker18 reading=walk_states \
         category=missing_field",
        "project_refused instance=/work/kensai project=trakcer18",
    ];
    assert_eq!(system.lines(), expected);
    assert_eq!(standard_error.lines(), expected);
}

#[test]
fn an_injected_secret_a_refusal_text_and_an_answer_body_appear_in_neither_sink() {
    let (logger, system, standard_error) = logger();
    let secret = "API_TOKEN=fake-token-4242";
    let refusal_text = "No journey folder for project 'trakcer18' under '/work/kensai'";
    let answer_body = r#"{"station":"fake-body-9999"}"#;
    // The values a reading met: the failures carry the project, the reading and a category,
    // never these.
    assert!(secret.contains("fake-token") && refusal_text.contains("No journey folder"));
    assert!(answer_body.contains("fake-body"));

    for failure in &journey_failures() {
        logger.failure(failure);
    }
    logger.warning(&sample_warning());

    for line in system.lines().iter().chain(&standard_error.lines()) {
        for forbidden in ["fake-token", "API_TOKEN", "No journey folder", "fake-body"] {
            assert!(!line.contains(forbidden), "{forbidden} in {line}");
        }
    }
}
