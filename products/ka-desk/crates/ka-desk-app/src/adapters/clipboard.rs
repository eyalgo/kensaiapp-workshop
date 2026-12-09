//! Writes text to the system clipboard through the clipboard plugin, called from Rust only.

#[cfg(feature = "test-bridge")]
mod held;

use ka_desk_core::{Clipboard, NativeFailure};
use tauri::AppHandle;
use tauri_plugin_clipboard_manager::ClipboardExt;

#[cfg(feature = "test-bridge")]
pub use held::HeldClipboard;

/// The system clipboard.
pub struct NativeClipboard {
    app: AppHandle,
}

impl NativeClipboard {
    pub fn new(app: AppHandle) -> Self {
        Self { app }
    }
}

impl Clipboard for NativeClipboard {
    fn copy_text(&self, text: &str) -> Result<(), NativeFailure> {
        self.app
            .clipboard()
            .write_text(text)
            .map_err(|_| NativeFailure::Unavailable)
    }
}
