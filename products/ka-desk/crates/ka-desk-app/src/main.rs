//! The composition root: reads the environment (the only place that does, QC-22), builds every
//! adapter and the `Desk`, and runs the Tauri window in a release build or the loopback bridge in
//! the test build.

use std::env;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;

use anyhow::{Context, Result};
use ka_desk_app::adapters::help::Help;
use ka_desk_app::adapters::instance_core::InstanceCoreFiles;
use ka_desk_app::adapters::journey_server::{ChildLauncher, Deadlines, JourneyServers};
use ka_desk_app::adapters::logger::{BUNDLE_IDENTIFIER, Logger, StandardErrorSink, SystemLogSink};
use ka_desk_app::adapters::login_environment::{LOGIN_SHELL_LIMIT, LoginShell, XCODE_SELECT};
use ka_desk_app::adapters::settings_file::{SettingsFile, StdDisk};
use ka_desk_app::adapters::system_clock::SystemClock;
use ka_desk_app::adapters::tool_finder::PathToolFinder;

#[cfg(not(feature = "test-bridge"))]
use ka_desk_app::adapters::clipboard::NativeClipboard;
#[cfg(not(feature = "test-bridge"))]
use ka_desk_app::adapters::folder_dialog::NativeFolderDialog;
#[cfg(not(feature = "test-bridge"))]
use ka_desk_app::adapters::help::WorkspaceBrowser;
#[cfg(not(feature = "test-bridge"))]
use ka_desk_app::adapters::reduced_motion::WorkspaceReducedMotion;
#[cfg(not(feature = "test-bridge"))]
use ka_desk_app::adapters::window_title::TauriWindowTitle;
#[cfg(not(feature = "test-bridge"))]
use ka_desk_app::entrypoints::{commands, window_events};
use ka_desk_core::{
    Clock, Desk, DeskPorts, InstanceCores, JourneyServer, Log, SearchPath, SettingsStore,
    ToolFinder,
};
#[cfg(not(feature = "test-bridge"))]
use tauri::Manager;

#[cfg(feature = "test-bridge")]
use ka_desk_app::adapters::clipboard::HeldClipboard;
#[cfg(feature = "test-bridge")]
use ka_desk_app::adapters::folder_dialog::ScriptedFolderChooser;
#[cfg(feature = "test-bridge")]
use ka_desk_app::adapters::help::RecordedHelp;
#[cfg(feature = "test-bridge")]
use ka_desk_app::adapters::reduced_motion::ScriptedReducedMotion;
#[cfg(feature = "test-bridge")]
use ka_desk_app::adapters::test_bridge;
#[cfg(feature = "test-bridge")]
use ka_desk_app::adapters::window_title::AbsentWindowTitle;

/// The shell used when the account record names none.
#[cfg(not(feature = "test-bridge"))]
const FALLBACK_SHELL: &str = "/bin/zsh";

/// The one folder ka-desk keeps its setting in.
fn settings_folder(home: &Path) -> PathBuf {
    home.join("Library/Application Support")
        .join(BUNDLE_IDENTIFIER)
}

/// The settings store, the instance reader, the tool finder, the journey server, the clock and
/// the log: the ports both builds make the same way. The log is one `Arc` every adapter shares.
fn shared_ports(home: &Path) -> SharedPorts {
    let log: Arc<dyn Log> = Arc::new(Logger::new(
        Box::new(SystemLogSink::new(BUNDLE_IDENTIFIER)),
        Box::new(StandardErrorSink),
    ));
    SharedPorts {
        settings: Box::new(SettingsFile::new(
            settings_folder(home),
            Box::new(StdDisk),
            Arc::clone(&log),
        )),
        cores: Box::new(InstanceCoreFiles::new(Arc::clone(&log))),
        finder: Box::new(PathToolFinder),
        journey: Box::new(JourneyServers::new(
            Box::new(ChildLauncher),
            Arc::clone(&log),
            Deadlines::default(),
        )),
        clock: Box::new(SystemClock::new()),
        log,
    }
}

struct SharedPorts {
    settings: Box<dyn SettingsStore>,
    cores: Box<dyn InstanceCores>,
    finder: Box<dyn ToolFinder>,
    journey: Box<dyn JourneyServer>,
    clock: Box<dyn Clock>,
    log: Arc<dyn Log>,
}

/// The `HOME` and `PATH` the program was opened with.
fn opened_with() -> Result<(PathBuf, SearchPath)> {
    let home = PathBuf::from(env::var_os("HOME").context("HOME is not set")?);
    let start_path = SearchPath::from_path_value(&env::var("PATH").unwrap_or_default());
    Ok((home, start_path))
}

/// Opens the desk and starts its first look on a thread of its own: the look waits on the login
/// shell, so the window or the bridge is up before it ends. A second thread follows the open
/// project; its ticks do nothing until the first look has ended.
fn open_and_look(ports: DeskPorts, start_path: SearchPath) -> Arc<Desk> {
    let desk = Arc::new(Desk::open(ports, start_path));
    let looking = Arc::clone(&desk);
    thread::spawn(move || looking.first_look());
    let following = Arc::clone(&desk);
    thread::spawn(move || {
        following.follow();
    });
    desk
}

/// Builds the desk of the release build, giving each native adapter the handle Tauri's setup hook
/// provides.
#[cfg(not(feature = "test-bridge"))]
fn build_desk(app: &tauri::AppHandle, home: &Path, start_path: SearchPath) -> Arc<Desk> {
    let shared = shared_ports(home);
    let shell = LoginShell::account_shell(shared.log.as_ref())
        .unwrap_or_else(|| PathBuf::from(FALLBACK_SHELL));
    open_and_look(
        DeskPorts {
            settings: shared.settings,
            cores: shared.cores,
            login: Box::new(LoginShell::new(
                shell,
                PathBuf::from(XCODE_SELECT),
                LOGIN_SHELL_LIMIT,
                Arc::clone(&shared.log),
            )),
            finder: shared.finder,
            chooser: Box::new(NativeFolderDialog::new(
                app.clone(),
                Arc::clone(&shared.log),
            )),
            clipboard: Box::new(NativeClipboard::new(app.clone())),
            help: Box::new(Help::new(Box::new(WorkspaceBrowser))),
            title: Box::new(TauriWindowTitle::new(app.clone(), Arc::clone(&shared.log))),
            journey: shared.journey,
            clock: shared.clock,
            log: shared.log,
            motion: Box::new(WorkspaceReducedMotion),
        },
        start_path,
    )
}

/// A variable the test build is started with, naming a file or a program.
#[cfg(feature = "test-bridge")]
fn test_variable(name: &str) -> Result<PathBuf> {
    Ok(PathBuf::from(
        env::var_os(name).with_context(|| format!("{name} is not set"))?,
    ))
}

/// The test build: no window, scripted native services, and the page on the loopback address.
#[cfg(feature = "test-bridge")]
fn main() -> Result<()> {
    let (home, start_path) = opened_with()?;
    let shared = shared_ports(&home);
    let log = Arc::clone(&shared.log);
    let ports = DeskPorts {
        settings: shared.settings,
        cores: shared.cores,
        login: Box::new(LoginShell::new(
            test_variable("KA_DESK_TEST_LOGIN_SHELL")?,
            PathBuf::from(XCODE_SELECT),
            LOGIN_SHELL_LIMIT,
            Arc::clone(&shared.log),
        )),
        finder: shared.finder,
        chooser: Box::new(ScriptedFolderChooser::new(
            test_variable("KA_DESK_TEST_FOLDER_CHOICE")?,
            Arc::clone(&shared.log),
        )),
        clipboard: Box::new(HeldClipboard::default()),
        help: Box::new(Help::new(Box::new(RecordedHelp::new(test_variable(
            "KA_DESK_TEST_HELP_RECORD",
        )?)))),
        title: Box::new(AbsentWindowTitle),
        journey: shared.journey,
        clock: shared.clock,
        motion: Box::new(ScriptedReducedMotion::new(
            test_variable("KA_DESK_TEST_REDUCED_MOTION")?,
            Arc::clone(&shared.log),
        )),
        log: shared.log,
    };
    let desk = open_and_look(ports, start_path);
    test_bridge::serve(desk, log).context("the test bridge stopped")
}

/// The release build: the Tauri window.
#[cfg(not(feature = "test-bridge"))]
fn main() -> Result<()> {
    let (home, start_path) = opened_with()?;
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .setup(move |app| {
            app.manage(build_desk(app.handle(), &home, start_path));
            Ok(())
        })
        .on_window_event(window_events::on_window_event)
        .invoke_handler(tauri::generate_handler![
            commands::read_view,
            commands::add_instance,
            commands::choose_instance_core,
            commands::remove_instance,
            commands::copy_path,
            commands::open_kensaiapp_help,
            commands::open_project,
        ])
        .run(tauri::generate_context!())
        .context("the window could not run")
}
