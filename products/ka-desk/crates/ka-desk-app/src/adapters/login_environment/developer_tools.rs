//! The developer-tools check of CP-8: `xcode-select -p` names a folder that holds `usr/bin/git`.

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use ka_desk_core::{DeveloperTools, Log};

use super::process::{run_limited, warn};

/// `Present` only when `xcode-select -p` exits 0 and the folder it prints holds `usr/bin/git`.
pub(super) fn check(xcode_select: &Path, limit: Duration, log: &Arc<dyn Log>) -> DeveloperTools {
    let finished = match run_limited(xcode_select, &["-p"], limit, log) {
        Ok(finished) => finished,
        Err(failure) => {
            warn(
                log.as_ref(),
                "run_xcode_select",
                "a tool that cannot be asked is reported as absent",
                failure.category().to_owned(),
            );
            return DeveloperTools::Absent;
        }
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
