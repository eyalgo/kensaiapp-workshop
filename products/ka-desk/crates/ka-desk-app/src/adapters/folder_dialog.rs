//! Opens macOS's folder chooser through the dialog plugin. The plugin is called from Rust only,
//! on the worker thread the desk runs on, never the main thread, where a blocking chooser would
//! wait on itself.

#[cfg(feature = "test-bridge")]
mod scripted;

use std::path::PathBuf;
use std::sync::Arc;

use ka_desk_core::{FolderChooser, Log, Warning};
use tauri::AppHandle;
use tauri_plugin_dialog::DialogExt;

#[cfg(feature = "test-bridge")]
pub use scripted::ScriptedFolderChooser;

/// The system's folder chooser.
pub struct NativeFolderDialog {
    app: AppHandle,
    log: Arc<dyn Log>,
}

impl NativeFolderDialog {
    pub fn new(app: AppHandle, log: Arc<dyn Log>) -> Self {
        Self { app, log }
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
        match picked.into_path() {
            Ok(folder) => Some(folder),
            Err(_) => {
                self.log.warning(&Warning {
                    adapter: "folder_dialog",
                    failed: "take_the_choice_as_a_path",
                    continuing_because: "a choice that is no folder path is treated as a cancel",
                    context: vec![("category", "not_a_path".to_owned())],
                });
                None
            }
        }
    }
}
