//! Reads macOS's reduced-motion setting, the one owner of that reading (QC-12).

#[cfg(feature = "test-bridge")]
mod scripted;

use ka_desk_core::MotionSetting;
use objc2::rc::autoreleasepool;
use objc2_app_kit::NSWorkspace;

#[cfg(feature = "test-bridge")]
pub use scripted::ScriptedReducedMotion;

/// Asks `NSWorkspace` whether the display should reduce motion. The call answers a `bool` and
/// cannot fail, so there is no failure to continue past.
#[derive(Debug, Clone, Copy, Default)]
pub struct WorkspaceReducedMotion;

impl MotionSetting for WorkspaceReducedMotion {
    fn reduced(&self) -> bool {
        // The follow thread that asks has no autorelease pool of its own.
        autoreleasepool(|_| NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion())
    }
}
