//! Opens macOS's folder chooser through the dialog plugin. The plugin is called from Rust only,
//! on the worker thread the desk runs on, never the main thread, where a blocking chooser would
//! wait on itself.

#[cfg(feature = "test-bridge")]
mod scripted;

use std::path::PathBuf;

use ka_desk_core::FolderChooser;
use tauri::AppHandle;
use tauri_plugin_dialog::DialogExt;

#[cfg(feature = "test-bridge")]
pub use scripted::ScriptedFolderChooser;

/// The system's folder chooser.
pub struct NativeFolderDialog {
    app: AppHandle,
}

impl NativeFolderDialog {
    pub fn new(app: AppHandle) -> Self {
        Self { app }
    }
}

impl FolderChooser for NativeFolderDialog {
    /// The folder the owner picked; `None` when the chooser was cancelled.
    fn choose_folder(&self, title: &str) -> Option<PathBuf> {
        let picked = self
            .app
            .dialog()
            .file()
            .set_title(title)
            .blocking_pick_folder()?;
        picked.into_path().ok()
    }
}
