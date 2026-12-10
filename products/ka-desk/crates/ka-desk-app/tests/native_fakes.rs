//! Layer 2: the test build's stand-ins for the native services. Built only with `test-bridge`.
#![cfg(feature = "test-bridge")]

mod common;

use std::fs;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use ka_desk_app::adapters::clipboard::HeldClipboard;
use ka_desk_app::adapters::folder_dialog::ScriptedFolderChooser;
use ka_desk_app::adapters::help::{BrowserService, Help, RecordedHelp};
use ka_desk_app::adapters::test_bridge;
use ka_desk_app::adapters::window_title::AbsentWindowTitle;
use ka_desk_core::{
    Clipboard, Desk, DeskPorts, FolderChooser, KENSAIAPP_ADDRESS, KensaiAppHelp, MockClipboard,
    MockClock, MockFolderChooser, MockInstanceCores, MockJourneyServer, MockKensaiAppHelp, MockLog,
    MockLoginEnvironment, MockMotionSetting, MockSettingsStore, MockToolFinder, MockWindowTitle,
    SearchPath, SettingRead, WindowTitle,
};

use common::{RecordingLog, TempDir};

#[test]
fn the_scripted_chooser_answers_the_answer_files_first_line() {
    let root = TempDir::new("chooser-first-line");
    let answer = root.path().join("answer");
    fs::write(&answer, "/work/kensai\n/work/second\n").expect("answer is written");

    let chosen = ScriptedFolderChooser::new(answer, Arc::new(RecordingLog::default()))
        .choose_folder("Choose an instance folder");

    assert_eq!(chosen, Some(PathBuf::from("/work/kensai")));
}

#[test]
fn the_scripted_chooser_re_reads_the_file_each_time() {
    let root = TempDir::new("chooser-re-reads");
    let answer = root.path().join("answer");
    let chooser = ScriptedFolderChooser::new(answer.clone(), Arc::new(RecordingLog::default()));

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
    let chooser = ScriptedFolderChooser::new(answer.clone(), Arc::new(RecordingLog::default()));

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

/// A desk over mocks with no expectations beyond opening, for a request that never reaches it.
fn quiet_desk() -> Arc<Desk> {
    let mut settings = MockSettingsStore::new();
    settings.expect_read().return_once(|| SettingRead::Absent);
    let mut title = MockWindowTitle::new();
    title.expect_set_title().returning(|_| ());
    Arc::new(Desk::open(
        DeskPorts {
            settings: Box::new(settings),
            cores: Box::new(MockInstanceCores::new()),
            login: Box::new(MockLoginEnvironment::new()),
            finder: Box::new(MockToolFinder::new()),
            chooser: Box::new(MockFolderChooser::new()),
            clipboard: Box::new(MockClipboard::new()),
            help: Box::new(MockKensaiAppHelp::new()),
            title: Box::new(title),
            journey: Box::new(MockJourneyServer::new()),
            clock: Box::new(MockClock::new()),
            log: Arc::new(MockLog::new()),
            motion: Box::new(still_motion()),
        },
        SearchPath::default(),
    ))
}

#[test]
fn the_test_bridges_failed_respond_writes_a_warn_line() {
    let log = RecordingLog::default();
    let listener = test_bridge::listen().expect("the bridge binds");
    let port = listener.port();
    let (desk, shared) = (quiet_desk(), Arc::new(log.clone()));
    thread::spawn(move || listener.serve(desk, shared));

    // The bridge answers `Expect: 100-continue` before it reads the body. A client that reads
    // one byte of that answer and closes leaves unread data behind, so the close resets the
    // connection and the bridge's request fails.
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("the bridge listens");
    stream
        .write_all(
            b"POST /command HTTP/1.1\r\nHost: bridge\r\nExpect: 100-continue\r\n\
              Content-Length: 1000\r\n\r\n",
        )
        .expect("the request is sent");
    stream
        .read_exact(&mut [0u8; 1])
        .expect("the bridge sends its go-ahead");
    drop(stream);

    let deadline = Instant::now() + Duration::from_secs(10);
    while log.warnings().is_empty() {
        assert!(Instant::now() < deadline, "the bridge wrote no warn line");
        thread::sleep(Duration::from_millis(10));
    }
    let warnings = log.warnings();
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert_eq!(warnings[0].adapter, "test_bridge");
    assert!(!warnings[0].failed.is_empty());
    assert!(!warnings[0].continuing_because.is_empty());
    assert!(
        warnings[0]
            .context
            .iter()
            .any(|(key, _)| *key == "category")
    );
}

#[test]
fn an_answer_file_that_cannot_be_read_cancels_with_a_warn_line_and_an_absent_one_does_not() {
    let root = TempDir::new("chooser-warns");
    let log = RecordingLog::default();
    // A folder where the file should be: it exists, and reading it fails.
    let unreadable = root.path().join("answer");
    fs::create_dir(&unreadable).expect("the folder is made");

    let unreadable_chooser = ScriptedFolderChooser::new(unreadable, Arc::new(log.clone()));
    let absent_chooser =
        ScriptedFolderChooser::new(root.path().join("absent"), Arc::new(log.clone()));

    assert_eq!(unreadable_chooser.choose_folder("title"), None);
    assert_eq!(log.warnings().len(), 1, "{:?}", log.warnings());
    assert_eq!(log.warnings()[0].adapter, "folder_dialog");
    assert_eq!(absent_chooser.choose_folder("title"), None);
    assert_eq!(log.warnings().len(), 1, "{:?}", log.warnings());
}

/// A motion setting that reads as off.
fn still_motion() -> MockMotionSetting {
    let mut motion = MockMotionSetting::new();
    motion.expect_reduced().return_const(false);
    motion
}
