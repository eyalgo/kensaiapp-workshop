//! Helpers the layer-2 test files share.

// Each test file compiles this module on its own and uses part of it.
#![allow(dead_code)]

pub mod composed;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use ka_desk_core::{Failure, Log, Warning};

/// A folder under the system's temporary folder, removed when the test ends.
pub struct TempDir(PathBuf);

impl TempDir {
    pub fn new(label: &str) -> Self {
        static COUNTER: AtomicUsize = AtomicUsize::new(0);
        let unique = COUNTER.fetch_add(1, Ordering::SeqCst);
        let path = std::env::temp_dir().join(format!(
            "ka-desk-test-{label}-{}-{unique}",
            std::process::id()
        ));
        std::fs::create_dir_all(&path).expect("the test's folder is made");
        Self(path)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).ok();
    }
}

/// A [`Log`] that keeps every warning it is handed; clones share one record.
#[derive(Clone, Default)]
pub struct RecordingLog(Arc<Mutex<Vec<Warning>>>);

impl RecordingLog {
    pub fn warnings(&self) -> Vec<Warning> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl Log for RecordingLog {
    fn failure(&self, _failure: &Failure) {}

    fn warning(&self, warning: &Warning) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(warning.clone());
    }
}
