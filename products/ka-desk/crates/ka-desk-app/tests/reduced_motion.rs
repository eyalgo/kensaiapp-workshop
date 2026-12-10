//! Layer 2: the test build's reduced-motion setting, read from a file.
#![cfg(feature = "test-bridge")]

use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use ka_desk_app::adapters::logger::{LogSink, Logger};
use ka_desk_app::adapters::reduced_motion::ScriptedReducedMotion;
use ka_desk_core::MotionSetting;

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

/// A fresh folder for one test, a reader of the `setting` file in it, and both log sinks.
fn reader(test: &str) -> (PathBuf, ScriptedReducedMotion, Recording, Recording) {
    let folder = std::env::temp_dir().join(format!(
        "ka-desk-reduced-motion-{}-{test}",
        std::process::id()
    ));
    let _absent_is_fine = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("the test folder is made");
    let file = folder.join("setting");
    let (system, standard_error) = (Recording::default(), Recording::default());
    let log = Logger::new(Box::new(system.clone()), Box::new(standard_error.clone()));
    let reader = ScriptedReducedMotion::new(file.clone(), Arc::new(log));
    (file, reader, system, standard_error)
}

#[test]
fn absent_empty_or_off_reads_off() {
    let (file, reader, system, standard_error) = reader("off");

    assert!(!reader.reduced(), "no file");
    assert!(system.lines().is_empty(), "an absent file writes no line");
    assert!(standard_error.lines().is_empty());
    for text in [
        "",
        "off\n",
        "yes\n",
        "ON\n",
        " on\n",
        "on \n",
        "off\non\n",
        "\non\n",
    ] {
        fs::write(&file, text).expect("the file is written");
        assert!(!reader.reduced(), "{text:?}");
    }
}

#[test]
fn on_reads_on() {
    let (file, reader, _, _) = reader("on");

    for text in ["on", "on\n", "on\r\n", "on\noff\n", "on\nanything else"] {
        fs::write(&file, text).expect("the file is written");
        assert!(reader.reduced(), "{text:?}");
    }
}

#[test]
fn a_change_to_the_file_is_followed_on_the_next_read() {
    let (file, reader, _, _) = reader("followed");

    for (text, expected) in [("off", false), ("on", true), ("off", false)] {
        fs::write(&file, text).expect("the file is written");
        assert_eq!(reader.reduced(), expected, "{text}");
    }
}

#[test]
fn an_unreadable_file_reads_off_with_one_warn_line_in_both_sinks() {
    let (file, reader, system, standard_error) = reader("unreadable");
    fs::create_dir(&file).expect("a folder stands where the file would");

    assert!(!reader.reduced());

    for lines in [system.lines(), standard_error.lines()] {
        assert_eq!(lines.len(), 1, "{lines:?}");
        let line = &lines[0];
        for part in [
            "warn",
            "reduced_motion",
            "read_the_setting_file",
            "reads as off when its file cannot be read",
            "path",
            "category",
            "is a directory",
        ] {
            assert!(line.contains(part), "{part} is not in {line}");
        }
        assert!(line.contains(&file.display().to_string()), "{line}");
    }
}
