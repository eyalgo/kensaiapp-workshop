//! Sets the window's title.

use std::sync::Arc;

use ka_desk_core::{Log, Warning, WindowTitle};
use tauri::{AppHandle, Manager};

/// The label Tauri gives the first window.
const MAIN_WINDOW: &str = "main";

/// The program's one window.
pub struct TauriWindowTitle {
    app: AppHandle,
    log: Arc<dyn Log>,
}

impl TauriWindowTitle {
    pub fn new(app: AppHandle, log: Arc<dyn Log>) -> Self {
        Self { app, log }
    }
}

impl WindowTitle for TauriWindowTitle {
    fn set_title(&self, title: &str) {
        if let Some(window) = self.app.get_webview_window(MAIN_WINDOW)
            && window.set_title(title).is_err()
        {
            self.log.warning(&Warning {
                adapter: "window_title",
                failed: "set_the_title",
                continuing_because: "the port has no way to report it and the next change sets the title again",
                context: vec![("category", "refused".to_owned())],
            });
        }
    }
}

/// The test build's window title: it sets nothing, since the test build opens no window.
#[cfg(feature = "test-bridge")]
#[derive(Debug, Clone, Copy, Default)]
pub struct AbsentWindowTitle;

#[cfg(feature = "test-bridge")]
impl WindowTitle for AbsentWindowTitle {
    fn set_title(&self, _title: &str) {}
}
