//! A listed instance's display name. An instance's identity is its folder path.

use std::path::Path;

/// An instance's display name is the last component of its folder path.
pub(super) fn instance_name(folder: &Path) -> String {
    folder
        .file_name()
        .unwrap_or(folder.as_os_str())
        .to_string_lossy()
        .into_owned()
}
