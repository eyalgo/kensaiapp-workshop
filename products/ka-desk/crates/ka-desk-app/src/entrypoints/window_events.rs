//! Hands the window's coming to the front to the desk.

use std::sync::Arc;

use ka_desk_core::Desk;
use tauri::async_runtime::spawn_blocking;
use tauri::{Manager, Window, WindowEvent};

/// When the window comes to the front, the desk looks for the tools again (on a blocking
/// worker, since the look runs the tool finder).
pub fn on_window_event(window: &Window, event: &WindowEvent) {
    if let WindowEvent::Focused(true) = event {
        let desk = Arc::clone(&*window.state::<Arc<Desk>>());
        spawn_blocking(move || desk.window_came_to_front());
    }
}
