//! The developer-tools check of CP-8: `xcode-select -p` names a folder that holds `usr/bin/git`.

use std::path::Path;
use std::time::Duration;

use ka_desk_core::DeveloperTools;

use super::run_limited;

/// `Present` only when `xcode-select -p` exits 0 and the folder it prints holds `usr/bin/git`.
pub(super) fn check(xcode_select: &Path, limit: Duration) -> DeveloperTools {
    let Ok(finished) = run_limited(xcode_select, &["-p"], limit) else {
        return DeveloperTools::Absent;
    };
    if !finished.status.success() {
        return DeveloperTools::Absent;
    }
    let printed = String::from_utf8_lossy(&finished.stdout);
    let folder = printed.trim();
    if !folder.is_empty() && Path::new(folder).join("usr/bin/git").is_file() {
        DeveloperTools::Present
    } else {
        DeveloperTools::Absent
    }
}
