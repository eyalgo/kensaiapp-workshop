//! The test build's folder chooser: it answers from a file instead of opening macOS's chooser.
//! One of the two places besides the three owners that name `std::fs` (QC-12, QC-20).

use std::path::PathBuf;

use ka_desk_core::FolderChooser;

/// Answers with the folder the answer file's first line names, read each time the chooser opens,
/// and cancels when the file is absent or its first line is empty.
pub struct ScriptedFolderChooser {
    answer_file: PathBuf,
}

impl ScriptedFolderChooser {
    pub fn new(answer_file: PathBuf) -> Self {
        Self { answer_file }
    }
}

impl FolderChooser for ScriptedFolderChooser {
    fn choose_folder(&self, _title: &str) -> Option<PathBuf> {
        let answer = std::fs::read_to_string(&self.answer_file).ok()?;
        let first_line = answer.lines().next()?;
        (!first_line.is_empty()).then(|| PathBuf::from(first_line))
    }
}
