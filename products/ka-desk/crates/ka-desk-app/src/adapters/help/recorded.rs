//! The test build's browser service: it records each address in a file instead of opening a
//! browser. One of the three places besides the three owners that name `std::fs` (QC-12, QC-20).

use std::io::Write;
use std::path::PathBuf;

use ka_desk_core::NativeFailure;

use super::browser::BrowserService;

/// Appends each address it is handed, alone on a line, to the record file.
pub struct RecordedHelp {
    record_file: PathBuf,
}

impl RecordedHelp {
    pub fn new(record_file: PathBuf) -> Self {
        Self { record_file }
    }
}

impl BrowserService for RecordedHelp {
    fn open(&self, address: &str) -> Result<(), NativeFailure> {
        if let Some(folder) = self.record_file.parent() {
            std::fs::create_dir_all(folder).map_err(|_| NativeFailure::Unavailable)?;
        }
        let mut record = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.record_file)
            .map_err(|_| NativeFailure::Unavailable)?;
        writeln!(record, "{address}").map_err(|_| NativeFailure::Unavailable)
    }
}
