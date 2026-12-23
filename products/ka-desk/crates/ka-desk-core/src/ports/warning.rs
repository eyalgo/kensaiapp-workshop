//! The value an adapter logs at `warn` when it continues past a failure (CP-94).

/// One `warn` line: which adapter, what failed, and why continuing is correct.
///
/// The three names are constants the adapter declares, never runtime text. `context` holds only
/// safe values: a folder or path, or an error category (CP-93).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Warning {
    pub adapter: &'static str,
    pub failed: &'static str,
    pub continuing_because: &'static str,
    pub context: Vec<(&'static str, String)>,
}
