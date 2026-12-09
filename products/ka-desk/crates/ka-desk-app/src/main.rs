//! The composition root: reads `HOME` and `PATH` (the only environment reads, QC-22), builds every
//! adapter and the `Desk`, and runs the window.

use std::env;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;

use anyhow::{Context, Result};
use ka_desk_app::adapters::clipboard::NativeClipboard;
use ka_desk_app::adapters::folder_dialog::NativeFolderDialog;
use ka_desk_app::adapters::help::{Help, WorkspaceBrowser};
use ka_desk_app::adapters::instance_core::InstanceCoreFiles;
use ka_desk_app::adapters::logger::{BUNDLE_IDENTIFIER, Logger, StandardErrorSink, SystemLogSink};
use ka_desk_app::adapters::login_environment::{LOGIN_SHELL_LIMIT, LoginShell, XCODE_SELECT};
use ka_desk_app::adapters::settings_file::{SettingsFile, StdDisk};
use ka_desk_app::adapters::tool_finder::PathToolFinder;
use ka_desk_app::adapters::window_title::TauriWindowTitle;
use ka_desk_app::entrypoints::{commands, window_events};
use ka_desk_core::{Desk, DeskPorts, SearchPath};
use tauri::Manager;

/// The shell used when the account record names none.
const FALLBACK_SHELL: &str = "/bin/zsh";

/// The one folder ka-desk keeps its setting in.
fn settings_folder(home: &Path) -> PathBuf {
    home.join("Library/Application Support")
        .join(BUNDLE_IDENTIFIER)
}

/// Builds the desk, giving each native adapter the handle Tauri's setup hook provides.
fn build_desk(app: &tauri::AppHandle, home: &Path, start_path: SearchPath) -> Arc<Desk> {
    let shell = LoginShell::account_shell().unwrap_or_else(|| PathBuf::from(FALLBACK_SHELL));
    let ports = DeskPorts {
        settings: Box::new(SettingsFile::new(settings_folder(home), Box::new(StdDisk))),
        cores: Box::new(InstanceCoreFiles),
        login: Box::new(LoginShell::new(
            shell,
            PathBuf::from(XCODE_SELECT),
            LOGIN_SHELL_LIMIT,
        )),
        finder: Box::new(PathToolFinder),
        chooser: Box::new(NativeFolderDialog::new(app.clone())),
        clipboard: Box::new(NativeClipboard::new(app.clone())),
        help: Box::new(Help::new(Box::new(WorkspaceBrowser))),
        title: Box::new(TauriWindowTitle::new(app.clone())),
        log: Box::new(Logger::new(
            Box::new(SystemLogSink::new(BUNDLE_IDENTIFIER)),
            Box::new(StandardErrorSink),
        )),
    };
    Arc::new(Desk::open(ports, start_path))
}

fn main() -> Result<()> {
    let home = PathBuf::from(env::var_os("HOME").context("HOME is not set")?);
    let start_path = SearchPath::from_path_value(&env::var("PATH").unwrap_or_default());

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .setup(move |app| {
            let desk = build_desk(app.handle(), &home, start_path);
            app.manage(Arc::clone(&desk));
            // The first look waits on the login shell, so it runs off the event loop: the
            // window opens at once and the checking body shows until the look ends.
            thread::spawn(move || desk.first_look());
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
        ])
        .run(tauri::generate_context!())
        .context("the window could not run")
}
