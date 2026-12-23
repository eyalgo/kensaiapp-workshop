//! Textual presentation of a supplied path.

use std::path::Path;

pub(in crate::domain) fn path_text(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

#[cfg(test)]
mod tests;
