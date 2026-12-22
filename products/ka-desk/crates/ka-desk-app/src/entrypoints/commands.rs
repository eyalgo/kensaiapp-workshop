//! The seven commands the page may call. Each only delegates to `Desk::handle` on a blocking
//! worker, so a command that waits (the chooser, a held `read_view`) never holds the event loop.

use std::path::PathBuf;
use std::sync::Arc;

use ka_desk_core::{Command, CopyTarget, Desk, Reply, Revision, ViewAsk};
use tauri::State;
use tauri::async_runtime::spawn_blocking;

/// The names of the commands the page may call: the whole of the page's reach (QC-26).
pub const REGISTERED: [&str; 7] = [
    "read_view",
    "add_instance",
    "choose_instance_core",
    "remove_instance",
    "copy_path",
    "open_kensaiapp_help",
    "open_project",
];

/// Runs the command on a blocking worker and hands back the core's reply.
async fn delegate(desk: State<'_, Arc<Desk>>, command: Command) -> Result<Reply, String> {
    let desk = Arc::clone(desk.inner());
    spawn_blocking(move || desk.handle(command))
        .await
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn read_view(
    desk: State<'_, Arc<Desk>>,
    after: Option<Revision>,
    ask: Option<ViewAsk>,
) -> Result<Reply, String> {
    delegate(desk, Command::ReadView { after, ask }).await
}

#[tauri::command]
pub async fn add_instance(desk: State<'_, Arc<Desk>>) -> Result<Reply, String> {
    delegate(desk, Command::AddInstance {}).await
}

#[tauri::command]
pub async fn choose_instance_core(
    desk: State<'_, Arc<Desk>>,
    instance: PathBuf,
) -> Result<Reply, String> {
    delegate(desk, Command::ChooseInstanceCore { instance }).await
}

#[tauri::command]
pub async fn remove_instance(
    desk: State<'_, Arc<Desk>>,
    instance: PathBuf,
) -> Result<Reply, String> {
    delegate(desk, Command::RemoveInstance { instance }).await
}

#[tauri::command]
pub async fn copy_path(desk: State<'_, Arc<Desk>>, target: CopyTarget) -> Result<Reply, String> {
    delegate(desk, Command::CopyPath { target }).await
}

#[tauri::command]
pub async fn open_kensaiapp_help(desk: State<'_, Arc<Desk>>) -> Result<Reply, String> {
    delegate(desk, Command::OpenKensaiappHelp {}).await
}

#[tauri::command]
pub async fn open_project(
    desk: State<'_, Arc<Desk>>,
    instance: PathBuf,
    project: String,
) -> Result<Reply, String> {
    delegate(desk, Command::OpenProject { instance, project }).await
}
