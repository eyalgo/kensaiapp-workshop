//! Layer 2: while the first look waits on the real login shell, the desk serves other commands.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use ka_desk_app::adapters::journey_server::fakes::RecordingLauncher;
use ka_desk_app::adapters::journey_server::{Deadlines, JourneyServers};
use ka_desk_app::adapters::login_environment::LoginShell;
use ka_desk_core::{
    Body, Command, CopyTarget, Desk, DeskPorts, MockClipboard, MockClock, MockFolderChooser,
    MockInstanceCores, MockKensaiAppHelp, MockLog, MockSettingsStore, MockToolFinder,
    MockWindowTitle, Outcome, Reply, SearchPath, SettingRead,
};

mod common;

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
        },
        SearchPath::default(),
    )
}

#[test]
fn while_first_look_waits_on_the_real_shell_other_commands_are_served() {
    let root = TempDir::new("responsiveness");
    let started = root.path().join("shell-started");
    let shell = root.path().join("fake-shell");
    fs::write(
        &shell,
        format!(
            "#!/bin/sh\necho started > '{}'\nsleep 1000\n",
            started.display()
        ),
    )
    .expect("shell is written");
    fs::set_permissions(&shell, fs::Permissions::from_mode(0o755)).expect("mode is set");
    let limit = Duration::from_millis(1500);
    let desk = desk_over(LoginShell::new(
        shell,
        root.path().join("no-xcode-select"),
        limit,
        Arc::new(RecordingLog::default()),
    ));

    std::thread::scope(|scope| {
        let look = scope.spawn(|| desk.first_look());
        let deadline = Instant::now() + Duration::from_secs(10);
        while !started.exists() {
            assert!(Instant::now() < deadline, "the real shell never started");
            std::thread::sleep(Duration::from_millis(10));
        }

        let asked = Instant::now();
        let read = desk.handle(Command::ReadView {
            after: None,
            ask: None,
        });
        let copy = desk.handle(Command::CopyPath {
            target: CopyTarget::KensaiappAddress,
        });

        assert!(!look.is_finished(), "the first look ended before the shell");
        assert!(asked.elapsed() < limit, "the commands waited for the shell");
        let Reply::View(view) = read else {
            panic!("read_view answers with the view");
        };
        assert!(matches!(view.body, Body::CheckingTools { .. }));
        assert_eq!(copy, Reply::Outcome(Outcome::Done));
        look.join().expect("the first look ended at the limit");
    });
}
