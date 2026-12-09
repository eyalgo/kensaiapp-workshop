//! Sets the window's title.

use ka_desk_core::WindowTitle;
use tauri::{AppHandle, Manager};

/// The label Tauri gives the first window.
const MAIN_WINDOW: &str = "main";

/// The program's one window.
pub struct TauriWindowTitle {
    app: AppHandle,
}

impl TauriWindowTitle {
    pub fn new(app: AppHandle) -> Self {
        Self { app }
    }
}

impl WindowTitle for TauriWindowTitle {
    fn set_title(&self, title: &str) {
        if let Some(window) = self.app.get_webview_window(MAIN_WINDOW) {
            // The port has no way to report a refused title: the next change sets it again.
            window.set_title(title).ok();
        }
    }
}
