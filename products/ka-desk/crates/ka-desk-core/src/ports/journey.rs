//! The reading port: what the project view reads of an instance's journey, through the core's own
//! journey server. It has no move, launcher or answer method (CP-73, CP-96).

use std::path::Path;

use super::environment::SearchPath;
use super::readings::{Answer, ChangeStep, Journey, Offered, ReadingAt, WalkStates};

/// The journey server of each core, as the desk reads it.
#[cfg_attr(any(test, feature = "testing"), mockall::automock)]
pub trait JourneyServer: Send + Sync {
    /// Starts the core's server when none is live, then asks it for its tool list. No other method
    /// starts a process.
    fn offers(&self, core: &Path, path: &SearchPath) -> Offered;
    fn read_journey(&self, at: &ReadingAt) -> Answer<Journey>;
    fn read_change_step(&self, at: &ReadingAt) -> Answer<ChangeStep>;
    fn read_walk_states(&self, at: &ReadingAt) -> Answer<WalkStates>;
}

#[cfg(test)]
mod tests;
