//! Layer 2: while the first look waits on the real login shell, the desk serves other commands.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use ka_desk_app::adapters::journey_server::fakes::RecordingLauncher;
use ka_desk_app::adapters::journey_server::{Deadlines, JourneyServers};
use ka_desk_app::adapters::login_environment::LoginShell;
use ka_desk_core::{
    Body, Command, CopyTarget, Desk, DeskPorts, MockClipboard, MockClock, MockFolderChooser,
    MockInstanceCores, MockKensaiAppHelp, MockLog, MockMotionSetting, MockSettingsStore,
    MockToolFinder, MockWindowTitle, Outcome, Reply, SearchPath, SettingRead,
};

mod common;

use common::composed::{compose, settings_with};
use common::{RecordingLog, TempDir};

fn desk_over(login: LoginShell) -> Desk {
    let mut settings = MockSettingsStore::new();
    settings.expect_read().return_once(|| SettingRead::Absent);
    let mut title = MockWindowTitle::new();
    title.expect_set_title().returning(|_| ());
    let mut finder = MockToolFinder::new();
    finder
        .expect_executables_named()
        .returning(|_, program| vec![PathBuf::from(format!("/opt/tools/{program}"))]);
    let mut clipboard = MockClipboard::new();
    clipboard.expect_copy_text().times(1).returning(|_| Ok(()));
    let mut log = MockLog::new();
    log.expect_failure().returning(|_| ());
    Desk::open(
        DeskPorts {
            settings: Box::new(settings),
            cores: Box::new(MockInstanceCores::new()),
            login: Box::new(login),
            finder: Box::new(finder),
            chooser: Box::new(MockFolderChooser::new()),
            clipboard: Box::new(clipboard),
            help: Box::new(MockKensaiAppHelp::new()),
            title: Box::new(title),
            journey: Box::new(JourneyServers::new(
                Box::new(RecordingLauncher::echoing()),
                Arc::new(RecordingLog::default()),
                Deadlines::default(),
            )),
            clock: Box::new(MockClock::new()),
            log: Arc::new(log),
            motion: Box::new(still_motion()),
        },
        SearchPath::default(),
    )
}

/// Waits until the file is there. The test waits on the file itself, with no deadline of its
/// own: the suite's one hang limit is the backstop (`testing_doctrine.md`, layer 2).
fn wait_for_file(file: &Path) {
    while !file.exists() {
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn while_first_look_waits_on_the_real_shell_other_commands_are_served() {
    let root = TempDir::new("responsiveness");
    let started = root.path().join("shell-started");
    let release = root.path().join("release");
    let shell = root.path().join("fake-shell");
    // The shell holds the first look until the test releases it, so whether the commands were
    // served while it waited is decided by events and never by how long anything took.
    fs::write(
        &shell,
        format!(
            "#!/bin/sh\necho started > '{}'\nwhile [ ! -e '{}' ]; do sleep 0.05; done\n",
            started.display(),
            release.display()
        ),
    )
    .expect("shell is written");
    fs::set_permissions(&shell, fs::Permissions::from_mode(0o755)).expect("mode is set");
    let desk = desk_over(LoginShell::new(
        shell,
        root.path().join("no-xcode-select"),
        Duration::from_secs(3600),
        Arc::new(RecordingLog::default()),
    ));

    std::thread::scope(|scope| {
        let look = scope.spawn(|| desk.first_look());
        wait_for_file(&started);

        let read = desk.handle(Command::ReadView {
            after: None,
            ask: None,
        });
        let copy = desk.handle(Command::CopyPath {
            target: CopyTarget::KensaiappAddress,
        });

        assert!(
            !look.is_finished(),
            "both commands were served while the first look still waited on the shell"
        );
        let Reply::View(view) = read else {
            panic!("read_view answers with the view");
        };
        assert!(matches!(view.body, Body::CheckingTools { .. }));
        assert_eq!(copy, Reply::Outcome(Outcome::Done));
        fs::write(&release, "").expect("the shell is released");
        look.join()
            .expect("the first look ended once the shell did");
    });
}

#[test]
fn while_an_opening_waits_on_a_server_that_never_answers_a_second_command_is_served() {
    use ka_desk_app::adapters::journey_server::fakes::{McpHandle, Reply as McpReply, ScriptedMcp};
    use std::sync::Mutex;

    let readings = ["read_journey", "read_change_step", "read_walk_states"];
    let handle: Arc<Mutex<Option<McpHandle>>> = Arc::default();
    let slot = Arc::clone(&handle);
    let composed = compose(
        &[("/work/kensai", "/work/core")],
        settings_with(&["/work/kensai"]),
        move |_| {
            // The server never answers the reading: it holds the call until the test releases
            // it, and then exits.
            let server = ScriptedMcp::new(&readings)
                .answering("read_journey", McpReply::Exit)
                .holding_each_reply_until_released();
            *slot.lock().expect("the slot") = Some(server.handle());
            server.script()
        },
        // No deadline ends the reading before the test releases the server.
        Deadlines {
            reading: Duration::from_secs(3600),
            handshake: Duration::from_secs(3600),
        },
    );
    let desk = &composed.desk;
    desk.follow_once();
    let server = handle
        .lock()
        .expect("the slot")
        .clone()
        .expect("the tick started the server");

    std::thread::scope(|scope| {
        let opening = scope.spawn(|| desk.open_project(Path::new("/work/kensai"), "tracker18"));
        server.wait_for_a_call();

        let copy = desk.handle(Command::CopyPath {
            target: CopyTarget::KensaiappAddress,
        });
        let read = desk.handle(Command::ReadView {
            after: None,
            ask: None,
        });
        assert!(
            !opening.is_finished(),
            "both commands were served while the opening still waited on the server"
        );
        assert_eq!(copy, Reply::Outcome(Outcome::Done));
        assert!(matches!(read, Reply::View(_)));
        server.release();
        assert_eq!(opening.join().expect("the opening ended"), Outcome::Done);
    });
    let Body::ProjectList { instances } = desk.wait_for_view(None).body else {
        panic!("no project opened");
    };
    let field = instances[0].field.as_ref().expect("the field");
    assert!(
        !field.offered,
        "the control is withdrawn once the server is lost"
    );
}

/// A motion setting that reads as off.
fn still_motion() -> MockMotionSetting {
    let mut motion = MockMotionSetting::new();
    motion.expect_reduced().return_const(false);
    motion
}
