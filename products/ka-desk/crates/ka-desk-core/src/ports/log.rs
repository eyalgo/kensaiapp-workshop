//! The log port: where the core writes each failure and each warning.

use super::failure::Failure;
use super::warning::Warning;

/// Where each failure is written, once, and each failure an adapter continues past.
#[cfg_attr(any(test, feature = "testing"), mockall::automock)]
pub trait Log: Send + Sync {
    fn failure(&self, failure: &Failure);
    /// One `warn` line for a failure an adapter continued past (CP-94).
    fn warning(&self, warning: &Warning);
}
