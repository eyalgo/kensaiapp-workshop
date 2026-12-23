use super::{Desk, DeskPorts};
use crate::domain::{
    Body, Command, CopyTarget, Notice, Outcome, Presence, Reply, SaveMode, ViewAsk, words,
};
use crate::ports::{
    CoreCheck, CoreLine, Failure, InstanceEntry, LastOpen, Log, LoginFailure, LoginPath,
    MockClipboard, MockClock, MockFolderChooser, MockInstanceCores, MockJourneyServer,
    MockKensaiAppHelp, MockLog, MockLoginEnvironment, MockMotionSetting, MockSettingsStore,
    MockToolFinder, MockWindowTitle, NativeFailure, SaveFailure, SearchPath, Setting, SettingRead,
    Unreadable,
};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, mpsc};
use std::time::Duration;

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

mod change_marks;
mod choosing_and_saving;
mod commands;
mod copying;
mod first_look;
mod setting_and_publishing;
