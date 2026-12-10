//! The adapters: each implements one of the core's ports against the machine. Each adapter task
//! adds its own `pub mod` line here, and the test build's under `#[cfg(feature = "test-bridge")]`.

pub mod clipboard;
pub mod folder_dialog;
pub mod help;
pub mod instance_core;
pub mod journey_server;
pub mod logger;
pub mod login_environment;
pub mod reduced_motion;
pub mod settings_file;
pub mod system_clock;
#[cfg(feature = "test-bridge")]
pub mod test_bridge;
pub mod tool_finder;
pub mod window_title;
