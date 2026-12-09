//! KensaiApp's core order: which folder serves as an instance's core (CP-16, CP-17, CP-20).

use std::path::{Path, PathBuf};

use crate::ports::{CoreCheck, CoreLine, InstanceCores};

/// Which step of the order found the core.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FoundBy {
    CoreLine,
    CoreDir,
    KeptFolder,
}

/// The core found, if any, and whether a kept folder existed but could not be used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoreDecision {
    pub found: Option<(PathBuf, FoundBy)>,
    pub kept_unusable: bool,
}

/// Decides an instance's core: the `CORE=` line if the instance has one, else its own `core/`,
/// else the folder the owner chose before. A deciding line or `core/` that fails sends the
/// decision to the kept folder; `core/` is never tried after a failed line.
pub fn decide_core(
    cores: &dyn InstanceCores,
    instance: &Path,
    kept: Option<&Path>,
) -> CoreDecision {
    if let Some(first) = first_candidate(cores, instance)
        && cores.check_core(&first.0) == CoreCheck::Usable
    {
        return CoreDecision {
            found: Some(first),
            kept_unusable: false,
        };
    }
    match kept {
        Some(folder) if cores.check_core(folder) == CoreCheck::Usable => CoreDecision {
            found: Some((folder.to_path_buf(), FoundBy::KeptFolder)),
            kept_unusable: false,
        },
        Some(_) => CoreDecision {
            found: None,
            kept_unusable: true,
        },
        None => CoreDecision {
            found: None,
            kept_unusable: false,
        },
    }
}

fn first_candidate(cores: &dyn InstanceCores, instance: &Path) -> Option<(PathBuf, FoundBy)> {
    match cores.core_line(instance) {
        CoreLine::Names(folder) => Some((folder, FoundBy::CoreLine)),
        CoreLine::Absent => cores
            .own_core_folder(instance)
            .map(|folder| (folder, FoundBy::CoreDir)),
    }
}

#[cfg(test)]
mod tests;
