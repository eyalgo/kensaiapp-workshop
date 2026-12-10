//! The test build's folder chooser: it answers from a file instead of opening macOS's chooser.
//! One of the three places besides the three owners that name `std::fs` (QC-12, QC-20).

use std::io::ErrorKind;
use std::path::PathBuf;
use std::sync::Arc;

use ka_desk_core::{FolderChooser, Log, Warning};

/// Answers with the folder the answer file's first line names, read each time the chooser opens,
/// and cancels when the file is absent or its first line is empty. A file that is there and
/// cannot be read cancels too, with a `warn` line.
pub struct ScriptedFolderChooser {
    answer_file: PathBuf,
    log: Arc<dyn Log>,
}

impl ScriptedFolderChooser {
    pub fn new(answer_file: PathBuf, log: Arc<dyn Log>) -> Self {
        Self { answer_file, log }
    }
}

impl FolderChooser for ScriptedFolderChooser {
    fn choose_folder(&self, _title: &str) -> Option<PathBuf> {
        let answer = match std::fs::read_to_string(&self.answer_file) {
            Ok(answer) => answer,
            // No answer file is the ordinary way to cancel.
            Err(error) if error.kind() == ErrorKind::NotFound => return None,
            Err(error) => {
                self.log.warning(&Warning {
                    adapter: "folder_dialog",
                    failed: "read_the_answer_file",
                    continuing_because: "the test build's chooser cancels when it has no answer",
                    context: vec![
                        ("path", self.answer_file.display().to_string()),
                        ("category", error.kind().to_string()),
                    ],
                });
                return None;
            }
        };
        let first_line = answer.lines().next()?;
        (!first_line.is_empty()).then(|| PathBuf::from(first_line))
    }
}
