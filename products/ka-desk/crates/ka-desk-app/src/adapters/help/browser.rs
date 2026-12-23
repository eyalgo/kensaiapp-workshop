//! The seam between the help service and whatever opens an address.

use ka_desk_core::NativeFailure;

/// The narrow seam to the system's way of opening an address in a browser.
pub trait BrowserService: Send + Sync {
    fn open(&self, address: &str) -> Result<(), NativeFailure>;
}
