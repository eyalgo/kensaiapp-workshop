use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::time::Duration;

use super::{Desk, DeskPorts};
use crate::domain::{Body, Failure, InstanceEntry, LastOpen, Notice, SaveMode, Setting, words};
use crate::ports::{
    CoreLine, LoginFailure, LoginPath, MockClipboard, MockFolderChooser, MockInstanceCores,
    MockKensaiAppHelp, MockLog, MockLoginEnvironment, MockSettingsStore, MockToolFinder,
    MockWindowTitle, SearchPath, SettingRead, Unreadable,
};

/// The nine ports as mocks, each with no expectation until a test gives it one.
struct Mocks {
    settings: MockSettingsStore,
    cores: MockInstanceCores,
    login: MockLoginEnvironment,
    finder: MockToolFinder,
    chooser: MockFolderChooser,
    clipboard: MockClipboard,
    help: MockKensaiAppHelp,
    title: MockWindowTitle,
    log: MockLog,
}

impl Mocks {
    fn new() -> Self {
        Self {
            settings: MockSettingsStore::new(),
            cores: MockInstanceCores::new(),
            login: MockLoginEnvironment::new(),
            finder: MockToolFinder::new(),
            chooser: MockFolderChooser::new(),
            clipboard: MockClipboard::new(),
            help: MockKensaiAppHelp::new(),
            title: MockWindowTitle::new(),
            log: MockLog::new(),
        }
    }

    /// The store reads this, and a title is set any number of times.
    fn reading(mut self, read: SettingRead) -> Self {
        self.settings.expect_read().return_once(move || read);
        self.title.expect_set_title().returning(|_| ());
        self
    }

    fn ports(self) -> DeskPorts {
        DeskPorts {
            settings: Box::new(self.settings),
            cores: Box::new(self.cores),
            login: Box::new(self.login),
            finder: Box::new(self.finder),
            chooser: Box::new(self.chooser),
            clipboard: Box::new(self.clipboard),
            help: Box::new(self.help),
            title: Box::new(self.title),
            log: Box::new(self.log),
        }
    }

    fn open(self) -> Desk {
        Desk::open(self.ports(), SearchPath::default())
    }

    fn open_on(self, folders: &[&str]) -> Desk {
        let path = SearchPath::new(folders.iter().map(PathBuf::from).collect());
        Desk::open(self.ports(), path)
    }

    /// The login shell gives this `PATH`, once.
    fn login_taking(&mut self, folders: &[&str]) {
        let path = SearchPath::new(folders.iter().map(PathBuf::from).collect());
        self.login
            .expect_login_path()
            .times(1)
            .return_once(move || LoginPath::Taken(path));
    }

    /// The finder finds every program, except that `missing` is not found on its first
    /// `times_missing` looks.
    fn finder_missing(&mut self, missing: &'static str, times_missing: usize) {
        let looks = AtomicUsize::new(0);
        self.finder
            .expect_executables_named()
            .returning(move |_, program| {
                if program == missing && looks.fetch_add(1, Ordering::SeqCst) < times_missing {
                    Vec::new()
                } else {
                    vec![PathBuf::from(format!("/bin/{program}"))]
                }
            });
    }

    /// Each instance in `present` is there, the others are not.
    fn instances_present(&mut self, present: &'static [&'static str]) {
        self.cores
            .expect_instance_present()
            .returning(move |folder| present.iter().any(|name| folder == Path::new(name)));
    }

    /// The log is told this failure once.
    fn logs(&mut self, expected: Failure) {
        self.log
            .expect_failure()
            .withf(move |failure| *failure == expected)
            .times(1)
            .return_const(());
    }
}

fn loaded(folders: &[&str]) -> SettingRead {
    SettingRead::Loaded(Setting {
        instances: folders.iter().map(|folder| entry(folder, None)).collect(),
        last_open: None,
    })
}

fn entry(folder: &str, core: Option<&str>) -> InstanceEntry {
    InstanceEntry {
        folder: PathBuf::from(folder),
        chosen_core: core.map(PathBuf::from),
    }
}

#[test]
fn an_absent_setting_opens_as_first_use_with_no_notice() {
    let desk = Mocks::new().reading(SettingRead::Absent).open();
    assert!(desk.lock().session.instances().is_empty());
    desk.update(|session| session.first_look_ended = true);
    let view = desk.wait_for_view(None);
    assert!(view.notice.is_none());
    assert_eq!(view.title, words::TITLE_FIRST_USE);
    assert!(matches!(view.body, Body::FirstUse { .. }));
}

#[test]
fn a_set_aside_setting_opens_with_the_notice_and_its_path_and_one_failure_logged() {
    let aside = PathBuf::from("/support/settings.unreadable-1.json");
    let mut mocks = Mocks::new().reading(SettingRead::SetAside {
        set_aside_to: aside.clone(),
        why: Unreadable::NotParseable,
    });
    mocks
        .log
        .expect_failure()
        .withf(move |failure| {
            *failure
                == Failure::SettingUnreadable {
                    set_aside_to: PathBuf::from("/support/settings.unreadable-1.json"),
                    why: Unreadable::NotParseable,
                }
        })
        .times(1)
        .return_const(());
    let desk = mocks.open();
    let view = desk.wait_for_view(None);
    assert_eq!(
        view.notice,
        Some(Notice {
            message: words::NOTICE_SET_ASIDE.into(),
            path: "/support/settings.unreadable-1.json".into(),
        })
    );
    assert!(desk.lock().session.instances().is_empty());
    assert_eq!(desk.lock().session.save_mode(), SaveMode::Normal);
}

#[test]
fn a_setting_that_could_not_be_set_aside_opens_with_the_files_own_path_and_blocks_saves() {
    let mut mocks = Mocks::new().reading(SettingRead::NotSetAside {
        path: PathBuf::from("/support/settings.json"),
        why: Unreadable::UnknownKey,
        failure: std::io::ErrorKind::PermissionDenied,
    });
    mocks
        .log
        .expect_failure()
        .withf(|failure| matches!(failure, Failure::SetAsideFailed { .. }))
        .times(1)
        .return_const(());
    mocks.settings.expect_save().never();
    let desk = mocks.open();
    let view = desk.wait_for_view(None);
    assert_eq!(
        view.notice,
        Some(Notice {
            message: words::NOTICE_NOT_SET_ASIDE.into(),
            path: "/support/settings.json".into(),
        })
    );
    assert_eq!(view.list_status.as_deref(), Some(words::SAVES_BLOCKED));
    assert_eq!(desk.lock().session.save_mode(), SaveMode::Refusing);
}

#[test]
fn a_loaded_setting_lists_its_instances_and_keeps_the_last_open_as_read() {
    let setting = Setting {
        instances: vec![entry("/a", Some("/core")), entry("/b", None)],
        last_open: Some(LastOpen {
            instance: PathBuf::from("/gone"),
            project: "tracker".into(),
        }),
    };
    let desk = Mocks::new()
        .reading(SettingRead::Loaded(setting.clone()))
        .open();
    assert_eq!(desk.lock().session.setting(), setting);
    assert!(desk.wait_for_view(None).notice.is_none());
}

#[test]
fn open_publishes_revision_one_with_the_checking_body() {
    let desk = Mocks::new().reading(SettingRead::Absent).open();
    let view = desk.wait_for_view(None);
    assert_eq!(view.revision, 1);
    assert_eq!(view.title, words::TITLE_CHECKING);
    assert!(matches!(view.body, Body::CheckingTools { .. }));
}

#[test]
fn the_window_title_is_set_when_it_changes_and_not_otherwise() {
    let mut mocks = Mocks::new();
    mocks
        .settings
        .expect_read()
        .return_once(|| SettingRead::Absent);
    mocks
        .title
        .expect_set_title()
        .withf(|title| title == words::TITLE_CHECKING)
        .times(1)
        .return_const(());
    mocks
        .title
        .expect_set_title()
        .withf(|title| title == words::TITLE_FIRST_USE)
        .times(1)
        .return_const(());
    let desk = mocks.open();
    desk.publish();
    desk.update(|session| session.first_look_ended = true);
    desk.publish();
    assert_eq!(desk.wait_for_view(None).revision, 4);
}

#[test]
fn waiting_for_a_view_returns_only_after_a_publish() {
    fn is_send_and_sync<T: Send + Sync>(_: &T) {}
    let desk = Mocks::new().reading(SettingRead::Absent).open();
    is_send_and_sync(&desk);
    let (sender, receiver) = mpsc::channel();
    std::thread::scope(|scope| {
        scope.spawn(|| sender.send(desk.wait_for_view(Some(1)).revision));
        assert!(receiver.recv_timeout(Duration::from_millis(100)).is_err());
        desk.publish();
        assert_eq!(receiver.recv(), Ok(2));
    });
}

#[test]
fn a_wait_for_an_older_revision_returns_at_once() {
    let desk = Mocks::new().reading(SettingRead::Absent).open();
    desk.publish();
    assert_eq!(desk.wait_for_view(Some(0)).revision, 2);
    assert_eq!(desk.wait_for_view(Some(1)).revision, 2);
}

#[test]
fn a_failed_login_shell_looks_on_the_start_path_and_logs_one_line() {
    let mut mocks = Mocks::new().reading(SettingRead::Absent);
    mocks
        .login
        .expect_login_path()
        .times(1)
        .return_once(|| LoginPath::Failed(LoginFailure::Exited(Some(1))));
    mocks.logs(Failure::LoginShellFailed(LoginFailure::Exited(Some(1))));
    mocks
        .finder
        .expect_executables_named()
        .withf(|path, _| path.folders() == [PathBuf::from("/start")])
        .times(3)
        .returning(|_, program| vec![PathBuf::from(format!("/start/{program}"))]);
    let desk = mocks.open_on(&["/start"]);
    desk.first_look();
    assert!(matches!(
        desk.wait_for_view(None).body,
        Body::FirstUse { .. }
    ));
}

#[test]
fn a_timed_out_login_shell_does_the_same() {
    let mut mocks = Mocks::new().reading(SettingRead::Absent);
    mocks
        .login
        .expect_login_path()
        .times(1)
        .return_once(|| LoginPath::Failed(LoginFailure::TimedOut));
    mocks.logs(Failure::LoginShellFailed(LoginFailure::TimedOut));
    mocks.finder_missing("claude", 0);
    let desk = mocks.open_on(&["/start"]);
    desk.first_look();
    assert!(matches!(
        desk.wait_for_view(None).body,
        Body::FirstUse { .. }
    ));
}

#[test]
fn a_missing_instance_gets_no_core_lookup() {
    let mut mocks = Mocks::new().reading(loaded(&["/gone"]));
    mocks.login_taking(&["/bin"]);
    mocks.finder_missing("claude", 0);
    mocks.instances_present(&[]);
    let desk = mocks.open();
    desk.first_look();
    let view = desk.wait_for_view(None);
    let Body::ProjectList { instances } = view.body else {
        panic!("a missing instance is listed");
    };
    assert_eq!(instances[0].missing.as_deref(), Some(words::MISSING));
}

#[test]
fn the_first_look_ends_with_the_body_that_cp_2_gives() {
    let mut mocks = Mocks::new().reading(loaded(&["/here"]));
    mocks.login_taking(&["/bin"]);
    mocks.finder_missing("claude", 0);
    mocks.instances_present(&["/here"]);
    mocks
        .cores
        .expect_core_line()
        .return_const(CoreLine::Absent);
    mocks.cores.expect_own_core_folder().return_const(None);
    mocks.logs(Failure::CoreNotFound {
        instance: PathBuf::from("/here"),
    });
    let desk = mocks.open();
    desk.first_look();
    let view = desk.wait_for_view(None);
    assert!(matches!(view.body, Body::CoreChoosing { .. }));
    assert_eq!(view.title, words::TITLE_CORE_CHOOSING);
}

#[test]
fn a_missing_tool_is_logged_once_and_named() {
    let mut mocks = Mocks::new().reading(SettingRead::Absent);
    mocks.login_taking(&["/bin"]);
    mocks.finder_missing("uv", usize::MAX);
    mocks.logs(Failure::ToolMissing { tool: "uv".into() });
    let desk = mocks.open();
    desk.first_look();
    let Body::MissingTools { tools, .. } = desk.wait_for_view(None).body else {
        panic!("a missing tool shows its screen");
    };
    assert_eq!(
        tools
            .iter()
            .map(|tool| tool.name.as_str())
            .collect::<Vec<_>>(),
        ["uv"]
    );
}

#[test]
fn check_again_never_calls_login_path_again() {
    let mut mocks = Mocks::new().reading(SettingRead::Absent);
    mocks.login_taking(&["/bin"]);
    mocks.finder_missing("uv", 1);
    mocks.logs(Failure::ToolMissing { tool: "uv".into() });
    let desk = mocks.open();
    desk.first_look();
    assert!(matches!(
        desk.wait_for_view(None).body,
        Body::MissingTools { .. }
    ));
    desk.check_tools_again();
    assert!(matches!(
        desk.wait_for_view(None).body,
        Body::FirstUse { .. }
    ));
}

#[test]
fn check_again_shows_the_checking_line_while_it_looks_then_follows_cp_2() {
    let (entered_tx, entered_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel::<()>();
    let looks = AtomicUsize::new(0);
    let mut mocks = Mocks::new().reading(SettingRead::Absent);
    mocks.login_taking(&["/bin"]);
    mocks.logs(Failure::ToolMissing { tool: "uv".into() });
    mocks
        .finder
        .expect_executables_named()
        .returning(move |_, program| {
            if program != "uv" {
                return vec![PathBuf::from(format!("/bin/{program}"))];
            }
            match looks.fetch_add(1, Ordering::SeqCst) {
                0 => Vec::new(),
                _ => {
                    entered_tx.send(()).ok();
                    release_rx.recv().ok();
                    vec![PathBuf::from("/bin/uv")]
                }
            }
        });
    let desk = mocks.open();
    desk.first_look();
    let before = desk.wait_for_view(None).revision;
    std::thread::scope(|scope| {
        let again = scope.spawn(|| desk.check_tools_again());
        entered_rx.recv().expect("the second look began");
        let during = desk.wait_for_view(Some(before));
        let Body::MissingTools { looking, .. } = during.body else {
            panic!("the screen stays while it looks");
        };
        assert_eq!(looking.as_deref(), Some(words::CHECKING_AGAIN));
        release_tx.send(()).expect("the look is waiting");
        again.join().expect("the look ended");
    });
    let after = desk.wait_for_view(None);
    assert_eq!(after.revision, before + 2);
    assert!(matches!(after.body, Body::FirstUse { .. }));
}

#[test]
fn coming_to_the_front_looks_again_only_while_a_tool_is_missing() {
    let mut nothing_missing = Mocks::new().reading(SettingRead::Absent);
    nothing_missing.login_taking(&["/bin"]);
    nothing_missing
        .finder
        .expect_executables_named()
        .times(3)
        .returning(|_, program| vec![PathBuf::from(format!("/bin/{program}"))]);
    let desk = nothing_missing.open();
    desk.first_look();
    desk.window_came_to_front();

    let mut one_missing = Mocks::new().reading(SettingRead::Absent);
    one_missing.login_taking(&["/bin"]);
    one_missing.finder_missing("uv", 1);
    one_missing.logs(Failure::ToolMissing { tool: "uv".into() });
    let desk = one_missing.open();
    desk.first_look();
    desk.window_came_to_front();
    assert!(matches!(
        desk.wait_for_view(None).body,
        Body::FirstUse { .. }
    ));
}

#[test]
fn coming_to_the_front_before_the_first_look_ends_does_nothing() {
    let desk = Mocks::new().reading(SettingRead::Absent).open();
    desk.window_came_to_front();
    assert_eq!(desk.wait_for_view(None).revision, 1);
}

#[test]
fn while_the_first_look_waits_in_the_login_port_other_commands_are_served() {
    let (entered_tx, entered_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel::<()>();
    let mut mocks = Mocks::new().reading(SettingRead::Absent);
    mocks
        .login
        .expect_login_path()
        .times(1)
        .return_once(move || {
            entered_tx.send(()).ok();
            release_rx.recv().ok();
            LoginPath::Taken(SearchPath::new(vec![PathBuf::from("/bin")]))
        });
    mocks.finder_missing("claude", 0);
    let desk = mocks.open();
    std::thread::scope(|scope| {
        let look = scope.spawn(|| desk.first_look());
        entered_rx
            .recv()
            .expect("the first look reached the login port");
        let view = desk.wait_for_view(None);
        assert!(matches!(view.body, Body::CheckingTools { .. }));
        release_tx.send(()).expect("the login port is waiting");
        look.join().expect("the first look ended");
    });
    assert!(matches!(
        desk.wait_for_view(None).body,
        Body::FirstUse { .. }
    ));
}
