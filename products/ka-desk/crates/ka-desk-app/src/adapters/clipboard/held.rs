//! The test build's clipboard: it holds the copied text in memory.

use std::sync::{Mutex, PoisonError};

use ka_desk_core::{Clipboard, NativeFailure};

/// Holds the last text copied to it.
#[derive(Debug, Default)]
pub struct HeldClipboard {
    held: Mutex<Option<String>>,
}

impl HeldClipboard {
    /// The last text copied, or `None` before any copy.
    pub fn held(&self) -> Option<String> {
        self.held
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl Clipboard for HeldClipboard {
    fn copy_text(&self, text: &str) -> Result<(), NativeFailure> {
        *self.held.lock().unwrap_or_else(PoisonError::into_inner) = Some(text.to_owned());
        Ok(())
    }
}
