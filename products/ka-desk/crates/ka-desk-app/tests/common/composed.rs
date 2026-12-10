//! The real desk over the real journey adapter, whose servers are scripts the recording launcher
//! runs in-process, and mocks for the native ports. Layer 2 composes it to follow a project.

use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use ka_desk_app::adapters::journey_server::fakes::{RecordingLauncher, Script};
use ka_desk_app::adapters::journey_server::launcher::StartSpec;
use ka_desk_app::adapters::journey_server::{Deadlines, JourneyServers};
use ka_desk_core::{
    CoreCheck, CoreLine, Desk, DeskPorts, Failure, InstanceEntry, Log, LoginPath, MockClipboard,
    MockClock, MockFolderChooser, MockInstanceCores, MockKensaiAppHelp, MockLoginEnvironment,
    MockMotionSetting, MockSettingsStore, MockToolFinder, MockWindowTitle, Moment, SearchPath,
    Setting, SettingRead, SettingsStore, Warning,
};
use serde_json::{Value, json};

/// The failures the desk wrote, shared with the test.
#[derive(Clone, Default)]
pub struct Failures(Arc<Mutex<Vec<Failure>>>);

impl Failures {
    pub fn all(&self) -> Vec<Failure> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl Log for Failures {
    fn failure(&self, failure: &Failure) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(failure.clone());
    }

    fn warning(&self, _warning: &Warning) {}
}

/// A desk whose first look has ended, with the launcher its servers were started through.
pub struct Composed {
    pub desk: Desk,
    pub launcher: Arc<RecordingLauncher>,
    pub failures: Failures,
}

/// The core each instance is on: `(instance folder, core folder)`.
pub type Placement<'a> = (&'a str, &'a str);

/// Composes the desk over `settings`, with each instance on its core and each server started as
/// `script_for` says, and runs the first look.
pub fn compose(
    placements: &[Placement<'_>],
    settings: Box<dyn SettingsStore>,
    script_for: impl Fn(&StartSpec) -> Script + Send + Sync + 'static,
    deadlines: Deadlines,
) -> Composed {
    let launcher = Arc::new(RecordingLauncher::new(script_for));
    let failures = Failures::default();
    let desk = Desk::open(
        ports(placements, settings, &launcher, &failures, deadlines),
        SearchPath::default(),
    );
    desk.first_look();
    Composed {
        desk,
        launcher,
        failures,
    }
}

fn ports(
    placements: &[Placement<'_>],
    settings: Box<dyn SettingsStore>,
    launcher: &Arc<RecordingLauncher>,
    failures: &Failures,
    deadlines: Deadlines,
) -> DeskPorts {
    let cores: Vec<(PathBuf, PathBuf)> = placements
        .iter()
        .map(|(instance, core)| (PathBuf::from(instance), PathBuf::from(core)))
        .collect();
    let mut instance_cores = MockInstanceCores::new();
    instance_cores.expect_instance_present().return_const(true);
    instance_cores
        .expect_core_line()
        .returning(move |instance| {
            let core = cores
                .iter()
                .find(|(folder, _)| folder == instance)
                .map(|(_, core)| core.clone())
                .expect("the instance is placed");
            CoreLine::Names(core)
        });
    instance_cores
        .expect_check_core()
        .return_const(CoreCheck::Usable);
    instance_cores
        .expect_canonical_folder()
        .returning(|folder| folder.to_path_buf());
    let mut login = MockLoginEnvironment::new();
    login
        .expect_login_path()
        .returning(|| LoginPath::Taken(SearchPath::from_path_value("/usr/bin:/bin")));
    let mut finder = MockToolFinder::new();
    finder
        .expect_executables_named()
        .returning(|_, program| vec![PathBuf::from(format!("/opt/tools/{program}"))]);
    let mut clipboard = MockClipboard::new();
    clipboard.expect_copy_text().returning(|_| Ok(()));
    let mut title = MockWindowTitle::new();
    title.expect_set_title().returning(|_| ());
    let mut clock = MockClock::new();
    let seconds = std::sync::atomic::AtomicU64::new(0);
    clock.expect_now().returning(move || Moment {
        since_start: Duration::from_secs(seconds.fetch_add(1, std::sync::atomic::Ordering::SeqCst)),
        clock_time: "14:05".into(),
    });
    clock.expect_pause().returning(|_| ());
    let mut motion = MockMotionSetting::new();
    motion.expect_reduced().return_const(false);
    DeskPorts {
        settings,
        cores: Box::new(instance_cores),
        login: Box::new(login),
        finder: Box::new(finder),
        chooser: Box::new(MockFolderChooser::new()),
        clipboard: Box::new(clipboard),
        help: Box::new(MockKensaiAppHelp::new()),
        title: Box::new(title),
        journey: Box::new(JourneyServers::new(
            Box::new(Arc::clone(launcher)),
            Arc::new(failures.clone()),
            deadlines,
        )),
        clock: Box::new(clock),
        log: Arc::new(failures.clone()),
        motion: Box::new(motion),
    }
}

/// The three readings, and what each answers when it is valid.
pub fn valid(tool: &str) -> Value {
    match tool {
        "read_journey" => json!({
            "project": "tracker18",
            "instance_root": "/work/kensai",
            "journey": "/work/kensai/journeys/tracker18",
            "seed_picked": true,
            "seed_path": "/work/kensai/seed.md",
            "stations": [{"name": "Route cut", "ticked": true, "path": "/work/kensai/s1.md"}],
            "trail": [{"name": "entry", "path": "/work/kensai/t1.md"}],
            "open_stations": [{"name": "Open", "path": "/work/kensai/o1.md", "reached_when": null}],
        }),
        "read_change_step" => json!({
            "project": "tracker18",
            "instance_root": "/work/kensai",
            "state_file": "/work/kensai/system/logs/chain-change-tracker18-state.json",
            "status": "running",
            "change": "2026-12-09_a-change",
            "steps": [{"step": "plan", "run": "run-1"}],
        }),
        "read_walk_states" => json!({
            "project": "tracker18",
            "instance_root": "/work/kensai",
            "walks": [{
                "kind": "walk",
                "state_file": "/work/kensai/system/logs/chain-walk-tracker18-state.json",
                "case": "running",
                "end": null,
                "reason": null,
                "steps": [{"step": "go", "run": "run-2", "move": null}],
            }],
            "latest_report": null,
            "next_moves": [],
        }),
        other => panic!("{other} is not a reading"),
    }
}

/// A settings store that lists these instances, with no kept core and no last-open selection,
/// and saves without a word.
pub fn settings_with(instances: &[&str]) -> Box<dyn SettingsStore> {
    let setting = Setting {
        instances: instances
            .iter()
            .map(|folder| InstanceEntry {
                folder: PathBuf::from(folder),
                chosen_core: None,
            })
            .collect(),
        last_open: None,
    };
    let mut store = MockSettingsStore::new();
    store
        .expect_read()
        .return_once(move || SettingRead::Loaded(setting));
    store.expect_save().returning(|_| Ok(()));
    Box::new(store)
}

/// A script for a server that lists the three readings and answers each with its valid answer.
pub fn healthy_server() -> Script {
    use ka_desk_app::adapters::journey_server::fakes::{Reply, ScriptedMcp};
    let readings = ["read_journey", "read_change_step", "read_walk_states"];
    readings
        .iter()
        .fold(ScriptedMcp::new(&readings), |mcp, tool| {
            mcp.answering(tool, Reply::Structured(valid(tool)))
        })
        .script()
}
