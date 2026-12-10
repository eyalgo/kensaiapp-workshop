//! The test build's reduced-motion setting: it answers from a file instead of asking macOS.
//! One of the three places besides the three owners that name `std::fs` (QC-12, QC-20).

use std::io::ErrorKind;
use std::path::PathBuf;
use std::sync::Arc;

use ka_desk_core::{Log, MotionSetting, Warning};

/// The first line that turns the setting on.
const ON: &str = "on";

/// Reduced motion is on exactly while the file's first line is `on`, read afresh on each call. An
/// absent file is off. A file that is there and cannot be read is off too, with a `warn` line.
pub struct ScriptedReducedMotion {
    file: PathBuf,
    log: Arc<dyn Log>,
}

impl ScriptedReducedMotion {
    pub fn new(file: PathBuf, log: Arc<dyn Log>) -> Self {
        Self { file, log }
    }
}

impl MotionSetting for ScriptedReducedMotion {
    fn reduced(&self) -> bool {
        match std::fs::read_to_string(&self.file) {
            Ok(text) => text.lines().next() == Some(ON),
            // No file is the ordinary way to leave the setting off.
            Err(error) if error.kind() == ErrorKind::NotFound => false,
            Err(error) => {
                self.log.warning(&Warning {
                    adapter: "reduced_motion",
                    failed: "read_the_setting_file",
                    continuing_because: "the test build's setting reads as off when its file cannot be read",
                    context: vec![
                        ("path", self.file.display().to_string()),
                        ("category", error.kind().to_string()),
                    ],
                });
                false
            }
        }
    }
}
