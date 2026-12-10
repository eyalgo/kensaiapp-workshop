//! Follows macOS's reduced-motion setting into the session on each tick.

use super::Desk;

impl Desk {
    /// Reads the setting with the lock released, and publishes only when it changed.
    pub(super) fn follow_reduced_motion(&self) {
        let reduced = self.ports.motion.reduced();
        let changed = self
            .adjust(|session| std::mem::replace(&mut session.reduced_motion, reduced) != reduced);
        if changed {
            self.publish();
        }
    }
}
