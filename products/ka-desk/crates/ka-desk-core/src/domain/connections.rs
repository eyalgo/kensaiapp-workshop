//! Each core's connection state across ticks, and the one failure line a run of failures earns
//! (CP-63, CP-73, CP-91, CP-93).

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use super::failure::Failure;
use super::readings::{Generation, LossCause, Offered, Offers, Reading};

/// Where one core's journey server stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Connection {
    /// No attempt has been made yet.
    NotYet,
    Connected {
        generation: Generation,
        offers: Offers,
    },
    Unreachable,
}

/// The connection of every core ka-desk has asked, by its canonical path.
#[derive(Debug, Clone, Default)]
pub struct Connections {
    cores: HashMap<PathBuf, Connection>,
}

impl Connections {
    pub fn state(&self, core: &Path) -> Connection {
        self.cores.get(core).copied().unwrap_or(Connection::NotYet)
    }

    pub fn is_connected(&self, core: &Path) -> bool {
        matches!(self.state(core), Connection::Connected { .. })
    }

    /// The generation of the server the core is connected to now.
    pub fn generation(&self, core: &Path) -> Option<Generation> {
        match self.state(core) {
            Connection::Connected { generation, .. } => Some(generation),
            _ => None,
        }
    }

    /// Whether the core is connected and lists `read_journey`, which the control needs.
    pub fn offers_read_journey(&self, core: &Path) -> bool {
        matches!(
            self.state(core),
            Connection::Connected { offers, .. } if offers.journey
        )
    }

    /// Takes what asking the core's server for its tools found. A failure comes back only when
    /// the core passes into `Unreachable`, so a run of failed attempts writes one line.
    pub fn record(&mut self, core: &Path, offered: &Offered) -> Option<Failure> {
        let before = self.state(core);
        let after = match offered {
            Offered::Connected { generation, offers } => Connection::Connected {
                generation: *generation,
                offers: *offers,
            },
            Offered::Unreachable { .. } => Connection::Unreachable,
        };
        self.cores.insert(core.to_path_buf(), after);
        let Offered::Unreachable { cause } = offered else {
            return None;
        };
        match before {
            Connection::NotYet => Some(Failure::JourneyServerDidNotStart {
                core: core.to_path_buf(),
                cause: *cause,
            }),
            Connection::Connected { .. } => Some(Failure::JourneyServerLost {
                core: core.to_path_buf(),
                instance: None,
                project: None,
                reading: None,
                cause: *cause,
            }),
            Connection::Unreachable => None,
        }
    }

    /// Takes a reading that found the core's server lost. A failure comes back only when the core
    /// was connected, with where the reading was taken, so a run of losses writes one line.
    pub fn lose(
        &mut self,
        core: &Path,
        instance: &Path,
        project: &str,
        reading: Reading,
        cause: LossCause,
    ) -> Option<Failure> {
        let was_connected = self.is_connected(core);
        self.cores
            .insert(core.to_path_buf(), Connection::Unreachable);
        was_connected.then(|| Failure::JourneyServerLost {
            core: core.to_path_buf(),
            instance: Some(instance.to_path_buf()),
            project: Some(project.to_string()),
            reading: Some(reading),
            cause,
        })
    }
}

#[cfg(test)]
mod tests;
