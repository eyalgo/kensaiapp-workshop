//! Reads an instance's `CORE=` line, its own `core/` folder and whether a candidate core serves
//! (QC-21, QC-41, QC-42).

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ka_desk_core::{CoreCheck, CoreLine, InstanceCores, Log, Warning};

/// The entries a core must hold to serve: the supported start contract, as KensaiApp states it.
const REQUIRED_ENTRIES: [&str; 2] = ["tools/locked_python.sh", "mcp/kensaiapp_server.py"];
/// The only key ka-desk reads in an instance's `.env`.
const CORE_KEY: &str = "CORE";
/// The name this adapter gives its warnings.
const ADAPTER: &str = "instance_core";

/// The files of an instance, read to find its core. It holds the log it writes a warning to.
pub struct InstanceCoreFiles {
    log: Arc<dyn Log>,
}

impl InstanceCoreFiles {
    /// Reads instances' files and writes a warning to `log` for a failure it continues past.
    ///
    /// An empty path names no folder, so finding its real folder fails: the path comes back as
    /// given, and one warning is written.
    ///
    /// ```
    /// use std::path::Path;
    /// use std::sync::Arc;
    ///
    /// use ka_desk_app::adapters::instance_core::InstanceCoreFiles;
    /// use ka_desk_core::{InstanceCores, MockLog};
    ///
    /// let mut log = MockLog::new();
    /// log.expect_warning()
    ///     .withf(|warning| warning.failed == "find_the_real_folder")
    ///     .times(1)
    ///     .return_const(());
    /// let cores = InstanceCoreFiles::new(Arc::new(log));
    ///
    /// assert_eq!(cores.canonical_folder(Path::new("")), Path::new(""));
    /// ```
    pub fn new(log: Arc<dyn Log>) -> Self {
        Self { log }
    }
}

impl InstanceCores for InstanceCoreFiles {
    fn instance_present(&self, folder: &Path) -> bool {
        folder.is_dir()
    }

    fn core_line(&self, instance: &Path) -> CoreLine {
        let Ok(text) = fs::read_to_string(instance.join(".env")) else {
            return CoreLine::Absent;
        };
        match first_core_value(&text) {
            Some(value) if !value.is_empty() => CoreLine::Names(instance.join(value)),
            _ => CoreLine::Absent,
        }
    }

    fn own_core_folder(&self, instance: &Path) -> Option<PathBuf> {
        let core = instance.join("core");
        core.is_dir().then_some(core)
    }

    fn check_core(&self, folder: &Path) -> CoreCheck {
        if !folder.is_absolute() {
            return CoreCheck::Relative;
        }
        let Ok(metadata) = fs::metadata(folder) else {
            return CoreCheck::Gone;
        };
        if !metadata.is_dir() {
            return CoreCheck::NotAFolder;
        }
        let holds_every_entry = REQUIRED_ENTRIES
            .iter()
            .all(|entry| folder.join(entry).is_file());
        if holds_every_entry {
            CoreCheck::Usable
        } else {
            CoreCheck::LacksEntries
        }
    }

    fn canonical_folder(&self, folder: &Path) -> PathBuf {
        fs::canonicalize(folder).unwrap_or_else(|error| {
            self.log.warning(&Warning {
                adapter: ADAPTER,
                failed: "find_the_real_folder",
                continuing_because: "the folder is kept as given, which still names the core",
                context: vec![
                    ("path", folder.display().to_string()),
                    ("category", error.kind().to_string()),
                ],
            });
            folder.to_path_buf()
        })
    }
}

/// The value of the first line that is not blank, not a comment, holds `=` and whose key is
/// `CORE`, trimmed of spaces and then of quotes. A later `CORE` line is never read.
fn first_core_value(text: &str) -> Option<&str> {
    text.lines().find_map(|line| {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            return None;
        }
        let (key, value) = line.split_once('=')?;
        (key.trim() == CORE_KEY).then(|| unquote(value.trim()))
    })
}

/// Takes one pair of matching quotes off a value, then the spaces inside them.
fn unquote(value: &str) -> &str {
    for quote in ['"', '\''] {
        if let Some(inner) = value
            .strip_prefix(quote)
            .and_then(|rest| rest.strip_suffix(quote))
        {
            return inner.trim();
        }
    }
    value
}
