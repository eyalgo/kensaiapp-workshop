//! Hands KensaiApp's fixed address to the owner's browser. It takes no destination and starts no
//! process (QC-26, QC-27).

#[cfg(feature = "test-bridge")]
mod recorded;

use ka_desk_core::{KENSAIAPP_ADDRESS, KensaiAppHelp, NativeFailure};
use objc2_app_kit::NSWorkspace;
use objc2_foundation::{NSString, NSURL};

#[cfg(feature = "test-bridge")]
pub use recorded::RecordedHelp;

/// The narrow seam to the system's way of opening an address in a browser.
pub trait BrowserService: Send + Sync {
    fn open(&self, address: &str) -> Result<(), NativeFailure>;
}

/// The help service: always the one address the core fixes.
pub struct Help {
    browser: Box<dyn BrowserService>,
}

impl Help {
    pub fn new(browser: Box<dyn BrowserService>) -> Self {
        Self { browser }
    }
}

impl KensaiAppHelp for Help {
    fn hand_address_to_browser(&self) -> Result<(), NativeFailure> {
        self.browser.open(KENSAIAPP_ADDRESS)
    }
}

/// Opens an address through NSWorkspace's open-URL call, which starts no process.
#[derive(Debug, Clone, Copy, Default)]
pub struct WorkspaceBrowser;

impl BrowserService for WorkspaceBrowser {
    fn open(&self, address: &str) -> Result<(), NativeFailure> {
        let url =
            NSURL::URLWithString(&NSString::from_str(address)).ok_or(NativeFailure::Refused)?;
        if NSWorkspace::sharedWorkspace().openURL(&url) {
            Ok(())
        } else {
            Err(NativeFailure::Unavailable)
        }
    }
}
