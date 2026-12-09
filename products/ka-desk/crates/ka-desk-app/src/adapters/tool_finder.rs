//! Finds every executable file of one program name on a search path. It runs nothing and reads
//! no version (QC-44).

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use ka_desk_core::{SearchPath, ToolFinder};

/// Looks for programs by name in the folders of a [`SearchPath`]. It holds no state.
#[derive(Debug, Clone, Copy, Default)]
pub struct PathToolFinder;

impl ToolFinder for PathToolFinder {
    fn executables_named(&self, path: &SearchPath, program: &str) -> Vec<PathBuf> {
        path.folders()
            .iter()
            .map(|folder| folder.join(program))
            .filter(|candidate| is_executable_file(candidate))
            .collect()
    }
}

/// A file, following links, with any execute bit set. A folder or a gone path is not one.
fn is_executable_file(path: &Path) -> bool {
    fs::metadata(path)
        .map(|metadata| metadata.is_file() && metadata.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}
