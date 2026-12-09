use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

use super::{Desk, DeskPorts};
use crate::domain::{Body, Failure, InstanceEntry, LastOpen, Notice, SaveMode, Setting, words};
use crate::ports::{
    MockClipboard, MockFolderChooser, MockInstanceCores, MockKensaiAppHelp, MockLog,
    MockLoginEnvironment, MockSettingsStore, MockToolFinder, MockWindowTitle, SearchPath,
    SettingRead, Unreadable,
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
