//! Layer 2: the test build's stand-ins for the native services. Built only with `test-bridge`.
#![cfg(feature = "test-bridge")]

mod common;

use std::fs;
use std::path::PathBuf;

use ka_desk_app::adapters::clipboard::HeldClipboard;
use ka_desk_app::adapters::folder_dialog::ScriptedFolderChooser;
use ka_desk_app::adapters::help::{BrowserService, Help, RecordedHelp};
use ka_desk_app::adapters::window_title::AbsentWindowTitle;
use ka_desk_core::{Clipboard, FolderChooser, KENSAIAPP_ADDRESS, KensaiAppHelp, WindowTitle};

use common::TempDir;

#[test]
fn the_scripted_chooser_answers_the_answer_files_first_line() {
    let root = TempDir::new("chooser-first-line");
    let answer = root.path().join("answer");
    fs::write(&answer, "/work/kensai\n/work/second\n").expect("answer is written");

    let chosen = ScriptedFolderChooser::new(answer).choose_folder("Choose an instance folder");

    assert_eq!(chosen, Some(PathBuf::from("/work/kensai")));
}

#[test]
fn the_scripted_chooser_re_reads_the_file_each_time() {
    let root = TempDir::new("chooser-re-reads");
    let answer = root.path().join("answer");
    let chooser = ScriptedFolderChooser::new(answer.clone());

    fs::write(&answer, "/work/one\n").expect("answer is written");
    assert_eq!(
        chooser.choose_folder("title"),
        Some(PathBuf::from("/work/one"))
    );
    fs::write(&answer, "/work/two\n").expect("answer is rewritten");
    assert_eq!(
        chooser.choose_folder("title"),
        Some(PathBuf::from("/work/two"))
    );
    fs::write(&answer, "").expect("answer is emptied");
    assert_eq!(chooser.choose_folder("title"), None);
}

#[test]
fn the_scripted_chooser_cancels_when_the_file_is_absent_or_empty() {
    let root = TempDir::new("chooser-cancels");
    let answer = root.path().join("answer");
    let chooser = ScriptedFolderChooser::new(answer.clone());

    assert_eq!(chooser.choose_folder("title"), None);
    fs::write(&answer, "").expect("answer is written");
    assert_eq!(chooser.choose_folder("title"), None);
    fs::write(&answer, "\n/work/after-a-blank-line\n").expect("answer is written");
    assert_eq!(chooser.choose_folder("title"), None);
}

#[test]
fn the_recorded_help_appends_exactly_the_address_it_is_handed() {
    let root = TempDir::new("recorded-help");
    let record = root.path().join("records").join("help");
    let browser = RecordedHelp::new(record.clone());

    browser
        .open("https://example.test/one")
        .expect("first address");
    browser
        .open("https://example.test/two")
        .expect("second address");
    assert_eq!(
        fs::read_to_string(&record).expect("the record is read"),
        "https://example.test/one\nhttps://example.test/two\n"
    );

    Help::new(Box::new(RecordedHelp::new(record.clone())))
        .hand_address_to_browser()
        .expect("the fixed address is handed");
    let lines: Vec<String> = fs::read_to_string(&record)
        .expect("the record is read")
        .lines()
        .map(str::to_owned)
        .collect();
    assert_eq!(lines.last().map(String::as_str), Some(KENSAIAPP_ADDRESS));
}

#[test]
fn the_held_clipboard_holds_the_last_copied_text() {
    let clipboard = HeldClipboard::default();
    assert_eq!(clipboard.held(), None);

    clipboard.copy_text("/work/kensai").expect("first copy");
    clipboard.copy_text("/work/second").expect("second copy");

    assert_eq!(clipboard.held().as_deref(), Some("/work/second"));
}

#[test]
fn the_absent_window_title_sets_nothing() {
    let title: Box<dyn WindowTitle> = Box::new(AbsentWindowTitle);

    title.set_title("KensaiApp");

    assert_eq!(std::mem::size_of::<AbsentWindowTitle>(), 0);
}
