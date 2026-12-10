use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, mpsc};
use std::time::Duration;

use super::{Desk, DeskPorts};
use crate::domain::{
    Body, Command, CopyTarget, Failure, InstanceEntry, LastOpen, Notice, Outcome, Presence, Reply,
    SaveMode, Setting, ViewAsk, words,
};
use crate::ports::{
    CoreCheck, CoreLine, Log, LoginFailure, LoginPath, MockClipboard, MockClock, MockFolderChooser,
    MockInstanceCores, MockJourneyServer, MockKensaiAppHelp, MockLog, MockLoginEnvironment,
    MockMotionSetting, MockSettingsStore, MockToolFinder, MockWindowTitle, NativeFailure,
    SaveFailure, SearchPath, SettingRead, Unreadable,
};

/// The twelve ports as mocks, each with no expectation until a test gives it one; the motion
/// setting alone reads as off unless a test says otherwise.
pub(super) struct Mocks {
    pub(super) settings: MockSettingsStore,
    pub(super) cores: MockInstanceCores,
    pub(super) login: MockLoginEnvironment,
    pub(super) finder: MockToolFinder,
    pub(super) chooser: MockFolderChooser,
    pub(super) clipboard: MockClipboard,
    pub(super) help: MockKensaiAppHelp,
    pub(super) title: MockWindowTitle,
    pub(super) journey: MockJourneyServer,
    pub(super) clock: MockClock,
    pub(super) log: MockLog,
    pub(super) motion: MockMotionSetting,
}

impl Mocks {
    pub(super) fn new() -> Self {
        Self {
            settings: MockSettingsStore::new(),
            cores: MockInstanceCores::new(),
            login: MockLoginEnvironment::new(),
            finder: MockToolFinder::new(),
            chooser: MockFolderChooser::new(),
            clipboard: MockClipboard::new(),
            help: MockKensaiAppHelp::new(),
            title: MockWindowTitle::new(),
            journey: MockJourneyServer::new(),
            clock: MockClock::new(),
            log: MockLog::new(),
            motion: MockMotionSetting::new(),
        }
    }

    /// The store reads this, and a title is set any number of times.
    pub(super) fn reading(mut self, read: SettingRead) -> Self {
        self.settings.expect_read().return_once(move || read);
        self.title.expect_set_title().returning(|_| ());
        self
    }

    pub(super) fn ports(mut self) -> DeskPorts {
        // Expectations match in the order given, so a test's own comes before this default.
        self.motion.expect_reduced().return_const(false);
        DeskPorts {
            settings: Box::new(self.settings),
            cores: Box::new(self.cores),
            login: Box::new(self.login),
            finder: Box::new(self.finder),
            chooser: Box::new(self.chooser),
            clipboard: Box::new(self.clipboard),
            help: Box::new(self.help),
            title: Box::new(self.title),
            journey: Box::new(self.journey),
            clock: Box::new(self.clock),
            log: Arc::new(self.log),
            motion: Box::new(self.motion),
        }
    }

    pub(super) fn open(self) -> Desk {
        Desk::open(self.ports(), SearchPath::default())
    }

    pub(super) fn open_on(self, folders: &[&str]) -> Desk {
        let path = SearchPath::new(folders.iter().map(PathBuf::from).collect());
        Desk::open(self.ports(), path)
    }

    /// The login shell gives this `PATH`, once.
    pub(super) fn login_taking(&mut self, folders: &[&str]) {
        let path = SearchPath::new(folders.iter().map(PathBuf::from).collect());
        self.login
            .expect_login_path()
            .times(1)
            .return_once(move || LoginPath::Taken(path));
    }

    /// The finder finds every program, except that `missing` is not found on its first
    /// `times_missing` looks.
    pub(super) fn finder_missing(&mut self, missing: &'static str, times_missing: usize) {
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
    pub(super) fn instances_present(&mut self, present: &'static [&'static str]) {
        self.cores
            .expect_instance_present()
            .returning(move |folder| present.iter().any(|name| folder == Path::new(name)));
    }

    /// The chooser is opened once, with this title, and answers `answer`; `None` is a cancel.
    pub(super) fn choosing(&mut self, title: &str, answer: Option<&str>) {
        let title = title.to_string();
        let answer = answer.map(PathBuf::from);
        self.chooser
            .expect_choose_folder()
            .withf(move |asked| asked == title)
            .times(1)
            .return_once(move |_| answer);
    }

    /// Every instance is there, and its `CORE=` line names a core that serves.
    pub(super) fn cores_serving(&mut self, core: &'static str) {
        self.cores.expect_instance_present().return_const(true);
        self.cores
            .expect_core_line()
            .returning(move |_| CoreLine::Names(PathBuf::from(core)));
        self.cores
            .expect_check_core()
            .return_const(CoreCheck::Usable);
    }

    /// Every folder is its own canonical one.
    pub(super) fn canonical_is_the_folder_itself(&mut self) {
        self.cores
            .expect_canonical_folder()
            .returning(|folder| folder.to_path_buf());
    }

    /// `given` resolves to `real`, and any other folder is its own canonical one.
    pub(super) fn canonical_resolving(
        &mut self,
        given: &'static [&'static str],
        real: &'static str,
    ) {
        self.cores
            .expect_canonical_folder()
            .returning(move |folder| {
                if given.iter().any(|name| folder == Path::new(name)) {
                    PathBuf::from(real)
                } else {
                    folder.to_path_buf()
                }
            });
    }

    /// The store is asked to save this list, once, and does.
    pub(super) fn saving(&mut self, instances: Vec<InstanceEntry>) {
        self.settings
            .expect_save()
            .withf(move |setting| setting.instances == instances)
            .times(1)
            .returning(|_| Ok(()));
    }

    /// The log is told this failure once.
    pub(super) fn logs(&mut self, expected: Failure) {
        self.log
            .expect_failure()
            .withf(move |failure| *failure == expected)
            .times(1)
            .return_const(());
    }
}

/// A desk whose first look has ended with every listed instance there and no core found.
pub(super) fn settled(mocks: Mocks, read: SettingRead) -> Desk {
    let desk = mocks.reading(read).open();
    desk.update(|session| {
        session.first_look_ended = true;
        for listed in session.instances_mut() {
            listed.presence = Presence::Present;
        }
    });
    desk
}

pub(super) fn loaded(folders: &[&str]) -> SettingRead {
    SettingRead::Loaded(Setting {
        instances: folders.iter().map(|folder| entry(folder, None)).collect(),
        last_open: None,
    })
}

pub(super) fn entry(folder: &str, core: Option<&str>) -> InstanceEntry {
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

/// Mocks over an absent setting whose motion setting reads whatever the returned switch holds.
fn switched_motion(on: bool) -> (Mocks, Arc<AtomicBool>) {
    let switch = Arc::new(AtomicBool::new(on));
    let read = Arc::clone(&switch);
    let mut mocks = Mocks::new().reading(SettingRead::Absent);
    mocks
        .motion
        .expect_reduced()
        .returning(move || read.load(Ordering::SeqCst));
    (mocks, switch)
}

#[test]
fn the_first_view_carries_the_setting_read_before_it_is_published() {
    let (mocks, _switch) = switched_motion(true);

    let view = mocks.open().wait_for_view(None);

    assert_eq!(view.revision, 1);
    assert!(view.reduced_motion);
}

#[test]
fn a_tick_that_reads_a_changed_setting_publishes_it_before_the_first_look_ends() {
    let (mocks, switch) = switched_motion(false);
    let desk = mocks.open();

    for (revision, on) in [(2, true), (3, false)] {
        switch.store(on, Ordering::SeqCst);
        desk.follow_once();

        let view = desk.wait_for_view(None);
        assert_eq!(view.revision, revision);
        assert_eq!(view.reduced_motion, on);
        assert!(matches!(view.body, Body::CheckingTools { .. }));
    }
}

#[test]
fn a_tick_after_the_first_look_follows_the_setting_too() {
    let (mocks, switch) = switched_motion(false);
    let desk = mocks.open();
    desk.update(|session| session.first_look_ended = true);

    switch.store(true, Ordering::SeqCst);
    desk.follow_once();

    let view = desk.wait_for_view(None);
    assert!(view.reduced_motion);
    assert!(matches!(view.body, Body::FirstUse { .. }));
}

#[test]
fn a_tick_that_reads_the_same_setting_publishes_nothing() {
    let (mocks, _switch) = switched_motion(true);
    let desk = mocks.open();

    desk.follow_once();
    desk.follow_once();

    assert_eq!(desk.wait_for_view(None).revision, 1);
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
fn a_desk_built_with_a_shared_log_writes_a_failure_through_it() {
    let mut mocks = Mocks::new().reading(SettingRead::Absent);
    mocks.login_taking(&["/bin"]);
    mocks.finder_missing("uv", usize::MAX);
    let mut log = MockLog::new();
    log.expect_failure()
        .withf(|failure| failure.what() == "tool_missing")
        .times(1)
        .return_const(());
    let shared: Arc<dyn Log> = Arc::new(log);
    let mut ports = mocks.ports();
    ports.log = Arc::clone(&shared);

    let desk = Desk::open(ports, SearchPath::default());
    desk.first_look();
    drop(desk);

    // The test now holds the one log the desk wrote through; dropping it checks the expectation.
    assert_eq!(Arc::strong_count(&shared), 1);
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

// CP-11: "each time ka-desk's window comes to the front, ka-desk looks for each tool again… While
// it looks, the screen says it is checking", and change_text.md gives the line for both triggers.
#[test]
fn coming_to_the_front_shows_the_checking_line_while_it_looks_then_follows_cp_2() {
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
        // Owned here, so a failed assertion drops it and the waiting look ends with the scope.
        let release_tx = release_tx;
        let front = scope.spawn(|| desk.window_came_to_front());
        entered_rx.recv().expect("the second look began");
        // The checking line is published before the look starts, so it is the view now.
        let during = desk.wait_for_view(None);
        assert_eq!(during.revision, before + 1);
        let Body::MissingTools { looking, .. } = during.body else {
            panic!("the screen stays while it looks");
        };
        assert_eq!(looking.as_deref(), Some(words::CHECKING_AGAIN));
        release_tx.send(()).expect("the look is waiting");
        front.join().expect("the look ended");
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
    mocks
        .clipboard
        .expect_copy_text()
        .times(1)
        .returning(|_| Ok(()));
    let desk = mocks.open();
    std::thread::scope(|scope| {
        let look = scope.spawn(|| desk.first_look());
        entered_rx
            .recv()
            .expect("the first look reached the login port");
        let read = desk.handle(Command::ReadView {
            after: None,
            ask: None,
        });
        let Reply::View(view) = read else {
            panic!("read_view answers with the view");
        };
        assert!(matches!(view.body, Body::CheckingTools { .. }));
        let copy = desk.handle(Command::CopyPath {
            target: CopyTarget::KensaiappAddress,
        });
        assert_eq!(copy, Reply::Outcome(Outcome::Done));
        release_tx.send(()).expect("the login port is waiting");
        look.join().expect("the first look ended");
    });
    assert!(matches!(
        desk.wait_for_view(None).body,
        Body::FirstUse { .. }
    ));
}

const INSTANCE_TITLE: &str = words::CHOOSER_INSTANCE_TITLE;

fn core_title(instance: &str) -> String {
    words::with_instance(words::CHOOSER_CORE_TITLE, instance)
}

pub(super) fn save_failure() -> SaveFailure {
    SaveFailure {
        path: PathBuf::from("/support/settings.json"),
        failure: std::io::ErrorKind::StorageFull,
    }
}

#[test]
fn cancelling_the_instance_chooser_saves_nothing_and_replies_cancelled() {
    let mut mocks = Mocks::new();
    mocks.choosing(INSTANCE_TITLE, None);
    mocks.settings.expect_save().never();
    let desk = settled(mocks, SettingRead::Absent);
    assert_eq!(desk.add_instance(), Outcome::Cancelled);
    assert!(desk.lock().session.instances().is_empty());
    assert!(!desk.lock().session.chooser_open);
}

#[test]
fn the_save_comes_before_every_core_lookup() {
    let mut sequence = mockall::Sequence::new();
    let mut mocks = Mocks::new();
    mocks.choosing(INSTANCE_TITLE, Some("/new"));
    mocks
        .settings
        .expect_save()
        .times(1)
        .in_sequence(&mut sequence)
        .returning(|_| Ok(()));
    mocks
        .cores
        .expect_instance_present()
        .times(1)
        .in_sequence(&mut sequence)
        .return_const(true);
    mocks
        .cores
        .expect_core_line()
        .times(1)
        .in_sequence(&mut sequence)
        .returning(|_| CoreLine::Names(PathBuf::from("/core")));
    mocks
        .cores
        .expect_check_core()
        .times(1)
        .in_sequence(&mut sequence)
        .return_const(CoreCheck::Usable);
    mocks
        .cores
        .expect_canonical_folder()
        .times(1)
        .in_sequence(&mut sequence)
        .returning(|folder| folder.to_path_buf());
    let desk = settled(mocks, SettingRead::Absent);
    assert_eq!(desk.add_instance(), Outcome::Done);
}

#[test]
fn a_found_core_is_never_in_a_saved_setting() {
    let mut mocks = Mocks::new();
    mocks.choosing(INSTANCE_TITLE, Some("/new"));
    mocks.saving(vec![entry("/new", None)]);
    mocks.cores_serving("/core");
    mocks.canonical_is_the_folder_itself();
    let desk = settled(mocks, SettingRead::Absent);
    assert_eq!(desk.add_instance(), Outcome::Done);
    let state = desk.lock();
    assert_eq!(
        state.session.instances()[0].found_core,
        Some(PathBuf::from("/core"))
    );
    assert_eq!(state.session.setting().instances, vec![entry("/new", None)]);
}

#[test]
fn adding_an_instance_closes_the_notice() {
    let mut mocks = Mocks::new();
    mocks.logs(Failure::SettingUnreadable {
        set_aside_to: PathBuf::from("/support/settings.unreadable-1.json"),
        why: Unreadable::NotParseable,
    });
    mocks.choosing(INSTANCE_TITLE, Some("/new"));
    mocks.saving(vec![entry("/new", None)]);
    mocks.cores_serving("/core");
    mocks.canonical_is_the_folder_itself();
    let read = SettingRead::SetAside {
        set_aside_to: PathBuf::from("/support/settings.unreadable-1.json"),
        why: Unreadable::NotParseable,
    };
    let desk = settled(mocks, read);
    assert!(desk.wait_for_view(None).notice.is_some());
    desk.add_instance();
    assert!(desk.wait_for_view(None).notice.is_none());
}

#[test]
fn adding_a_folder_already_listed_saves_nothing_and_replies_done() {
    let mut mocks = Mocks::new();
    mocks.choosing(INSTANCE_TITLE, Some("/a"));
    mocks.settings.expect_save().never();
    let desk = settled(mocks, loaded(&["/a"]));
    assert_eq!(desk.add_instance(), Outcome::Done);
    assert_eq!(
        desk.lock().session.setting().instances,
        vec![entry("/a", None)]
    );
}

#[test]
fn a_folder_that_is_not_an_instance_is_listed_and_not_refused() {
    let mut mocks = Mocks::new();
    mocks.choosing(INSTANCE_TITLE, Some("/not-kensaiapp"));
    mocks.saving(vec![entry("/not-kensaiapp", None)]);
    mocks.cores.expect_instance_present().return_const(true);
    mocks
        .cores
        .expect_core_line()
        .return_const(CoreLine::Absent);
    mocks.cores.expect_own_core_folder().return_const(None);
    mocks.logs(Failure::CoreNotFound {
        instance: PathBuf::from("/not-kensaiapp"),
    });
    let desk = settled(mocks, SettingRead::Absent);
    assert_eq!(desk.add_instance(), Outcome::Done);
    assert!(matches!(
        desk.wait_for_view(None).body,
        Body::CoreChoosing { .. }
    ));
}

#[test]
fn a_refused_chosen_core_leaves_the_saved_setting_untouched_and_shows_the_refusal() {
    let mut mocks = Mocks::new();
    mocks.choosing(&core_title("a"), Some("/bad"));
    mocks
        .cores
        .expect_check_core()
        .return_const(CoreCheck::LacksEntries);
    mocks.logs(Failure::ChosenCoreRefused {
        instance: PathBuf::from("/a"),
        check: CoreCheck::LacksEntries,
    });
    mocks.settings.expect_save().never();
    let desk = settled(mocks, loaded(&["/a"]));
    assert_eq!(desk.choose_instance_core(Path::new("/a")), Outcome::Refused);
    let Body::CoreChoosing { refusal, .. } = desk.wait_for_view(None).body else {
        panic!("the choosing screen stays");
    };
    assert_eq!(refusal.as_deref(), Some(words::CHOSEN_FOLDER_REFUSED));
    assert_eq!(
        desk.lock().session.setting().instances,
        vec![entry("/a", None)]
    );
}

#[test]
fn a_relative_chosen_core_is_refused() {
    let mut mocks = Mocks::new();
    mocks.choosing(&core_title("a"), Some("relative/core"));
    mocks
        .cores
        .expect_check_core()
        .return_const(CoreCheck::Relative);
    mocks.log.expect_failure().return_const(());
    mocks.settings.expect_save().never();
    let desk = settled(mocks, loaded(&["/a"]));
    assert_eq!(desk.choose_instance_core(Path::new("/a")), Outcome::Refused);
}

#[test]
fn a_usable_chosen_core_is_saved_in_place_of_the_kept_one() {
    let mut mocks = Mocks::new();
    mocks.choosing(&core_title("a"), Some("/new-core"));
    mocks
        .cores
        .expect_check_core()
        .return_const(CoreCheck::Usable);
    mocks.canonical_is_the_folder_itself();
    mocks.saving(vec![entry("/a", Some("/new-core"))]);
    let read = SettingRead::Loaded(Setting {
        instances: vec![entry("/a", Some("/old-core"))],
        last_open: None,
    });
    let desk = settled(mocks, read);
    assert_eq!(desk.choose_instance_core(Path::new("/a")), Outcome::Done);
    assert!(matches!(
        desk.wait_for_view(None).body,
        Body::ProjectList { .. }
    ));
}

#[test]
fn cancelling_the_core_chooser_changes_nothing() {
    let mut mocks = Mocks::new();
    mocks.choosing(&core_title("a"), None);
    mocks.settings.expect_save().never();
    let desk = settled(mocks, loaded(&["/a"]));
    let before = desk.wait_for_view(None).revision;
    assert_eq!(
        desk.choose_instance_core(Path::new("/a")),
        Outcome::Cancelled
    );
    assert_eq!(desk.wait_for_view(None).revision, before);
    assert_eq!(
        desk.lock().session.setting().instances,
        vec![entry("/a", None)]
    );
}

#[test]
fn removing_drops_the_entry_with_its_chosen_core_and_saves() {
    let mut mocks = Mocks::new();
    mocks.saving(vec![entry("/b", None)]);
    let read = SettingRead::Loaded(Setting {
        instances: vec![entry("/a", Some("/core")), entry("/b", None)],
        last_open: None,
    });
    let desk = settled(mocks, read);
    assert_eq!(desk.remove_instance(Path::new("/a")), Outcome::Done);
    assert_eq!(
        desk.lock().session.setting().instances,
        vec![entry("/b", None)]
    );
}

#[test]
fn removing_an_unlisted_id_replies_refused() {
    let mut mocks = Mocks::new();
    mocks.settings.expect_save().never();
    let desk = settled(mocks, loaded(&["/a"]));
    let before = desk.wait_for_view(None).revision;
    assert_eq!(desk.remove_instance(Path::new("/other")), Outcome::Refused);
    assert_eq!(desk.wait_for_view(None).revision, before);
}

#[test]
fn a_failed_save_shows_the_line_logs_once_and_keeps_the_change_for_the_session() {
    let mut mocks = Mocks::new();
    mocks.choosing(INSTANCE_TITLE, Some("/b"));
    mocks.cores_serving("/core");
    mocks.canonical_is_the_folder_itself();
    mocks
        .settings
        .expect_save()
        .times(1)
        .returning(|_| Err(save_failure()));
    mocks.logs(Failure::SaveFailed {
        path: PathBuf::from("/support/settings.json"),
        failure: std::io::ErrorKind::StorageFull,
    });
    let desk = settled(mocks, loaded(&["/a"]));
    assert_eq!(desk.add_instance(), Outcome::Done);
    let view = desk.wait_for_view(None);
    assert_eq!(view.list_status.as_deref(), Some(words::SAVE_FAILED));
    assert_eq!(
        desk.lock().session.setting().instances,
        vec![entry("/a", None), entry("/b", None)]
    );
}

#[test]
fn a_removal_whose_save_fails_still_removes_the_instance_for_the_session() {
    let mut mocks = Mocks::new();
    mocks
        .settings
        .expect_save()
        .times(1)
        .returning(|_| Err(save_failure()));
    mocks.log.expect_failure().times(1).return_const(());
    let desk = settled(mocks, loaded(&["/a"]));
    assert_eq!(desk.remove_instance(Path::new("/a")), Outcome::Done);
    assert!(desk.lock().session.instances().is_empty());
    assert_eq!(
        desk.wait_for_view(None).list_status.as_deref(),
        Some(words::SAVE_FAILED)
    );
}

#[test]
fn in_refusing_mode_no_save_reaches_the_store_and_the_screen_says_changes_will_not_be_kept() {
    let mut mocks = Mocks::new();
    mocks.log.expect_failure().times(1).return_const(());
    mocks.choosing(INSTANCE_TITLE, Some("/a"));
    mocks.cores_serving("/core");
    mocks.canonical_is_the_folder_itself();
    mocks.settings.expect_save().never();
    let read = SettingRead::NotSetAside {
        path: PathBuf::from("/support/settings.json"),
        why: Unreadable::NotParseable,
        failure: std::io::ErrorKind::PermissionDenied,
    };
    let desk = settled(mocks, read);
    assert_eq!(desk.add_instance(), Outcome::Done);
    let view = desk.wait_for_view(None);
    assert_eq!(view.list_status.as_deref(), Some(words::SAVES_BLOCKED));
    assert_eq!(desk.lock().session.instances().len(), 1);
}

#[test]
fn every_save_carries_the_last_open_selection_as_read() {
    let last_open = LastOpen {
        instance: PathBuf::from("/gone"),
        project: "tracker".into(),
    };
    let expected = Some(last_open.clone());
    let mut mocks = Mocks::new();
    mocks.choosing(INSTANCE_TITLE, Some("/b"));
    mocks.cores_serving("/core");
    mocks.canonical_is_the_folder_itself();
    mocks
        .settings
        .expect_save()
        .withf(move |setting| setting.last_open == expected)
        .times(2)
        .returning(|_| Ok(()));
    let read = SettingRead::Loaded(Setting {
        instances: vec![entry("/a", None)],
        last_open: Some(last_open),
    });
    let desk = settled(mocks, read);
    desk.add_instance();
    desk.remove_instance(Path::new("/a"));
}

#[test]
fn a_second_chooser_request_while_one_is_open_replies_busy() {
    let (entered_tx, entered_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel::<()>();
    let mut mocks = Mocks::new();
    mocks
        .chooser
        .expect_choose_folder()
        .times(1)
        .return_once(move |_| {
            entered_tx.send(()).ok();
            release_rx.recv().ok();
            None
        });
    let desk = settled(mocks, loaded(&["/a"]));
    std::thread::scope(|scope| {
        let first = scope.spawn(|| desk.add_instance());
        entered_rx.recv().expect("the chooser opened");
        assert_eq!(desk.add_instance(), Outcome::Busy);
        assert_eq!(desk.choose_instance_core(Path::new("/a")), Outcome::Busy);
        release_tx.send(()).expect("the chooser is waiting");
        assert_eq!(
            first.join().expect("the first request ended"),
            Outcome::Cancelled
        );
    });
}

fn read(after: Option<u64>, ask: Option<ViewAsk>) -> Command {
    Command::ReadView { after, ask }
}

fn view_of(reply: Reply) -> crate::domain::View {
    match reply {
        Reply::View(view) => *view,
        other => panic!("expected a view, got {other:?}"),
    }
}

fn copying(target: CopyTarget) -> Command {
    Command::CopyPath { target }
}

fn set_aside() -> SettingRead {
    SettingRead::SetAside {
        set_aside_to: PathBuf::from("/support/settings.unreadable-1.json"),
        why: Unreadable::NotParseable,
    }
}

#[test]
fn each_command_reaches_its_intent_and_nothing_else() {
    let desk = settled(Mocks::new(), SettingRead::Absent);
    assert!(matches!(desk.handle(read(None, None)), Reply::View(_)));

    let mut mocks = Mocks::new();
    mocks.choosing(INSTANCE_TITLE, None);
    let desk = settled(mocks, SettingRead::Absent);
    assert_eq!(
        desk.handle(Command::AddInstance {}),
        Reply::Outcome(Outcome::Cancelled)
    );

    let mut mocks = Mocks::new();
    mocks.choosing(&core_title("a"), None);
    let desk = settled(mocks, loaded(&["/a"]));
    let choose = Command::ChooseInstanceCore {
        instance: PathBuf::from("/a"),
    };
    assert_eq!(desk.handle(choose), Reply::Outcome(Outcome::Cancelled));

    let mut mocks = Mocks::new();
    mocks.saving(Vec::new());
    let desk = settled(mocks, loaded(&["/a"]));
    let remove = Command::RemoveInstance {
        instance: PathBuf::from("/a"),
    };
    assert_eq!(desk.handle(remove), Reply::Outcome(Outcome::Done));

    let mut mocks = Mocks::new();
    mocks
        .clipboard
        .expect_copy_text()
        .times(1)
        .returning(|_| Ok(()));
    let desk = settled(mocks, SettingRead::Absent);
    let reply = desk.handle(copying(CopyTarget::KensaiappAddress));
    assert_eq!(reply, Reply::Outcome(Outcome::Done));

    let mut mocks = Mocks::new();
    mocks
        .help
        .expect_hand_address_to_browser()
        .times(1)
        .returning(|| Ok(()));
    let desk = settled(mocks, SettingRead::Absent);
    let reply = desk.handle(Command::OpenKensaiappHelp {});
    assert_eq!(reply, Reply::Outcome(Outcome::Done));
}

#[test]
fn read_view_with_check_tools_again_looks_again() {
    let mut mocks = Mocks::new().reading(SettingRead::Absent);
    mocks.login_taking(&["/bin"]);
    mocks.finder_missing("uv", 1);
    mocks.logs(Failure::ToolMissing { tool: "uv".into() });
    let desk = mocks.open();
    desk.first_look();
    let before = desk.wait_for_view(None);
    assert!(matches!(before.body, Body::MissingTools { .. }));
    let asked = read(Some(before.revision), Some(ViewAsk::CheckToolsAgain));
    let view = view_of(desk.handle(asked));
    assert!(matches!(view.body, Body::FirstUse { .. }));
    assert!(view.revision > before.revision);
}

#[test]
fn read_view_with_close_notice_closes_it_and_returns_with_a_new_revision() {
    let mut mocks = Mocks::new();
    mocks.log.expect_failure().times(1).return_const(());
    let desk = settled(mocks, set_aside());
    let before = desk.wait_for_view(None);
    assert!(before.notice.is_some());
    let closed = view_of(desk.handle(read(Some(before.revision), Some(ViewAsk::CloseNotice))));
    assert!(closed.notice.is_none());
    assert!(closed.revision > before.revision);
    let again = view_of(desk.handle(read(Some(closed.revision), Some(ViewAsk::CloseNotice))));
    assert!(again.revision > closed.revision);
}

#[test]
fn read_view_returns_only_after_the_asked_revision() {
    let desk = Mocks::new().reading(SettingRead::Absent).open();
    let (sender, receiver) = mpsc::channel();
    std::thread::scope(|scope| {
        scope.spawn(|| sender.send(view_of(desk.handle(read(Some(1), None))).revision));
        assert!(receiver.recv_timeout(Duration::from_millis(100)).is_err());
        desk.publish();
        assert_eq!(receiver.recv(), Ok(2));
    });
    assert_eq!(view_of(desk.handle(read(Some(0), None))).revision, 2);
}

#[test]
fn copy_path_of_the_notice_copies_its_path() {
    let mut mocks = Mocks::new();
    mocks.log.expect_failure().times(1).return_const(());
    mocks
        .clipboard
        .expect_copy_text()
        .withf(|text| text == "/support/settings.unreadable-1.json")
        .times(1)
        .returning(|_| Ok(()));
    let desk = settled(mocks, set_aside());
    let reply = desk.handle(copying(CopyTarget::NoticePath));
    assert_eq!(reply, Reply::Outcome(Outcome::Done));
}

#[test]
fn copy_path_of_the_address_copies_the_fixed_address() {
    let mut mocks = Mocks::new();
    mocks
        .clipboard
        .expect_copy_text()
        .withf(|text| text == crate::ports::KENSAIAPP_ADDRESS)
        .times(1)
        .returning(|_| Ok(()));
    let desk = settled(mocks, SettingRead::Absent);
    let reply = desk.handle(copying(CopyTarget::KensaiappAddress));
    assert_eq!(reply, Reply::Outcome(Outcome::Done));
}

#[test]
fn copy_path_of_a_listed_instance_copies_its_folder_and_of_an_unlisted_one_nothing() {
    let mut mocks = Mocks::new();
    mocks
        .clipboard
        .expect_copy_text()
        .withf(|text| text == "/a")
        .times(1)
        .returning(|_| Ok(()));
    let desk = settled(mocks, loaded(&["/a"]));
    let listed = desk.handle(copying(CopyTarget::InstancePath(PathBuf::from("/a"))));
    assert_eq!(listed, Reply::Outcome(Outcome::Done));
    let unlisted = desk.handle(copying(CopyTarget::InstancePath(PathBuf::from("/other"))));
    assert_eq!(unlisted, Reply::Outcome(Outcome::Refused));
}

#[test]
fn copy_path_of_an_unlisted_instance_replies_refused_and_copies_nothing() {
    let mut mocks = Mocks::new();
    mocks.clipboard.expect_copy_text().never();
    let desk = settled(mocks, loaded(&["/a"]));
    let reply = desk.handle(copying(CopyTarget::InstancePath(PathBuf::from("/other"))));
    assert_eq!(reply, Reply::Outcome(Outcome::Refused));
    let no_notice = desk.handle(copying(CopyTarget::NoticePath));
    assert_eq!(no_notice, Reply::Outcome(Outcome::Refused));
}

#[test]
fn a_failed_copy_logs_one_line_and_replies_refused() {
    let mut mocks = Mocks::new();
    mocks
        .clipboard
        .expect_copy_text()
        .times(1)
        .returning(|_| Err(NativeFailure::Unavailable));
    mocks.logs(Failure::CopyFailed {
        failure: NativeFailure::Unavailable,
    });
    let desk = settled(mocks, SettingRead::Absent);
    let reply = desk.handle(copying(CopyTarget::KensaiappAddress));
    assert_eq!(reply, Reply::Outcome(Outcome::Refused));
}

#[test]
fn open_help_calls_the_help_port_once_with_no_destination() {
    let mut mocks = Mocks::new();
    mocks
        .help
        .expect_hand_address_to_browser()
        .times(1)
        .returning(|| Ok(()));
    let desk = settled(mocks, SettingRead::Absent);
    let reply = desk.handle(Command::OpenKensaiappHelp {});
    assert_eq!(reply, Reply::Outcome(Outcome::Done));
}

#[test]
fn a_failed_help_handoff_logs_one_line() {
    let mut mocks = Mocks::new();
    mocks
        .help
        .expect_hand_address_to_browser()
        .times(1)
        .returning(|| Err(NativeFailure::Refused));
    mocks.logs(Failure::HelpHandoffFailed {
        failure: NativeFailure::Refused,
    });
    let desk = settled(mocks, SettingRead::Absent);
    let reply = desk.handle(Command::OpenKensaiappHelp {});
    assert_eq!(reply, Reply::Outcome(Outcome::Refused));
}

#[test]
fn found_core_holds_what_canonical_folder_returns_after_the_look() {
    let mut mocks = Mocks::new().reading(loaded(&["/here"]));
    mocks.login_taking(&["/bin"]);
    mocks.finder_missing("claude", 0);
    mocks.cores_serving("/core-link");
    mocks.canonical_resolving(&["/core-link"], "/real/core");
    let desk = mocks.open();
    desk.first_look();
    let state = desk.lock();
    assert_eq!(
        state.session.instances()[0].found_core,
        Some(PathBuf::from("/real/core"))
    );
}

#[test]
fn found_core_holds_what_canonical_folder_returns_after_choosing_a_core() {
    let mut mocks = Mocks::new();
    mocks.choosing(&core_title("a"), Some("/new-core"));
    mocks
        .cores
        .expect_check_core()
        .return_const(CoreCheck::Usable);
    mocks.canonical_resolving(&["/new-core"], "/real/core");
    mocks.saving(vec![entry("/a", Some("/new-core"))]);
    let desk = settled(mocks, loaded(&["/a"]));
    assert_eq!(desk.choose_instance_core(Path::new("/a")), Outcome::Done);
    let state = desk.lock();
    assert_eq!(
        state.session.instances()[0].found_core,
        Some(PathBuf::from("/real/core"))
    );
    assert_eq!(
        state.session.setting().instances,
        vec![entry("/a", Some("/new-core"))],
        "the kept core is the folder as chosen"
    );
}

#[test]
fn two_instances_with_cores_that_share_a_canonical_path_hold_the_same_found_core() {
    let mut mocks = Mocks::new().reading(loaded(&["/a", "/b"]));
    mocks.login_taking(&["/bin"]);
    mocks.finder_missing("claude", 0);
    mocks.cores.expect_instance_present().return_const(true);
    mocks.cores.expect_core_line().returning(|instance| {
        let core = if instance == Path::new("/a") {
            "/link/core"
        } else {
            "/other/link/core"
        };
        CoreLine::Names(PathBuf::from(core))
    });
    mocks
        .cores
        .expect_check_core()
        .return_const(CoreCheck::Usable);
    mocks.canonical_resolving(&["/link/core", "/other/link/core"], "/real/core");
    let desk = mocks.open();
    desk.first_look();
    let state = desk.lock();
    let found: Vec<_> = state
        .session
        .instances()
        .iter()
        .map(|listed| listed.found_core.clone())
        .collect();
    assert_eq!(found, vec![Some(PathBuf::from("/real/core")); 2]);
}

/// A desk with a project open on `/a`, whose journey shows one open station at `/p/specs.md`.
fn showing_a_station(mocks: Mocks) -> Desk {
    let desk = settled(mocks, loaded(&["/a"]));
    desk.update(|session| {
        session.instances_mut()[0].found_core = Some(PathBuf::from("/core"));
        // The journey is drawn only while its server offers `read_journey` (CP-110).
        session.connections.record(
            Path::new("/core"),
            &crate::domain::Offered::Connected {
                generation: crate::domain::Generation(1),
                offers: crate::domain::Offers {
                    journey: true,
                    change_step: true,
                    walk_states: true,
                },
            },
        );
        let mut project =
            crate::domain::OpenProject::new(1, PathBuf::from("/a"), "tracker18".into());
        project.journey.value = Some(crate::domain::Journey {
            seed: crate::domain::SeedState::NotPicked,
            trail_entries: 0,
            open_stations: vec![crate::domain::OpenStation {
                name: "specs".into(),
                path: "/p/specs.md".into(),
                reached_when: None,
            }],
        });
        session.project = Some(project);
    });
    desk
}

#[test]
fn a_shown_path_is_copied() {
    let mut mocks = Mocks::new();
    mocks
        .clipboard
        .expect_copy_text()
        .withf(|text| text == "/p/specs.md")
        .times(1)
        .returning(|_| Ok(()));
    let desk = showing_a_station(mocks);
    let reply = desk.handle(copying(CopyTarget::ShownPath("/p/specs.md".into())));
    assert_eq!(reply, Reply::Outcome(Outcome::Done));
}

#[test]
fn a_path_the_body_does_not_show_is_refused_and_copies_nothing() {
    let mut mocks = Mocks::new();
    mocks.clipboard.expect_copy_text().never();
    let desk = showing_a_station(mocks);
    let reply = desk.handle(copying(CopyTarget::ShownPath("/etc/passwd".into())));
    assert_eq!(reply, Reply::Outcome(Outcome::Refused));

    let list = settled(Mocks::new(), loaded(&["/a"]));
    let reply = list.handle(copying(CopyTarget::ShownPath("/p/specs.md".into())));
    assert_eq!(
        reply,
        Reply::Outcome(Outcome::Refused),
        "no project is open"
    );
}

#[test]
fn close_list_clears_a_refusal_so_the_next_view_has_none() {
    let mut mocks = Mocks::new();
    mocks.clock.expect_now().returning(|| crate::ports::Moment {
        since_start: Duration::from_secs(1),
        clock_time: "14:05".into(),
    });
    mocks
        .journey
        .expect_read_journey()
        .times(1)
        .returning(|_| crate::domain::Answer::Refused {
            generation: crate::domain::Generation(1),
            text: "No such project".into(),
        });
    mocks.log.expect_failure().return_const(());
    let desk = settled(mocks, loaded(&["/a"]));
    desk.update(|session| {
        session.instances_mut()[0].found_core = Some(PathBuf::from("/core"));
        session.connections.record(
            Path::new("/core"),
            &crate::domain::Offered::Connected {
                generation: crate::domain::Generation(1),
                offers: crate::domain::Offers {
                    journey: true,
                    change_step: true,
                    walk_states: true,
                },
            },
        );
    });
    desk.open_project(Path::new("/a"), "nope");
    let shown = |view: crate::domain::View| match view.body {
        Body::ProjectList { instances } => instances[0].field.clone().and_then(|f| f.refusal),
        other => panic!("expected the list, found {other:?}"),
    };
    assert!(shown(desk.wait_for_view(None)).is_some());
    let reply = desk.handle(Command::ReadView {
        after: None,
        ask: Some(ViewAsk::CloseList),
    });
    let Reply::View(view) = reply else {
        panic!("read_view answers with the view");
    };
    assert!(shown(*view).is_none());
}
