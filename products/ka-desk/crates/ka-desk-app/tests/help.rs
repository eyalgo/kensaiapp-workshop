//! Layer 2: the help adapter over a recording browser service.

use std::sync::{Arc, Mutex};

use ka_desk_app::adapters::help::{BrowserService, Help};
use ka_desk_core::{KENSAIAPP_ADDRESS, KensaiAppHelp, NativeFailure};

/// A browser service that records each address it is handed, and fails when told to.
#[derive(Clone, Default)]
struct Recording {
    handed: Arc<Mutex<Vec<String>>>,
    fails: bool,
}

impl BrowserService for Recording {
    fn open(&self, address: &str) -> Result<(), NativeFailure> {
        self.handed
            .lock()
            .expect("the record is writable")
            .push(address.to_owned());
        if self.fails {
            Err(NativeFailure::Unavailable)
        } else {
            Ok(())
        }
    }
}

impl Recording {
    fn handed(&self) -> Vec<String> {
        self.handed.lock().expect("the record is readable").clone()
    }
}

#[test]
fn help_hands_exactly_the_fixed_address_once_per_call() {
    let service = Recording::default();
    let help = Help::new(Box::new(service.clone()));

    assert_eq!(help.hand_address_to_browser(), Ok(()));

    assert_eq!(service.handed(), vec![KENSAIAPP_ADDRESS.to_owned()]);
    assert_eq!(KENSAIAPP_ADDRESS, "https://github.com/eyalgo/kensaiapp");
}

#[test]
fn help_hands_the_address_again_on_each_call() {
    let service = Recording::default();
    let help = Help::new(Box::new(service.clone()));

    help.hand_address_to_browser().expect("first call");
    help.hand_address_to_browser().expect("second call");

    assert_eq!(service.handed(), vec![KENSAIAPP_ADDRESS.to_owned(); 2]);
}

#[test]
fn a_failing_service_gives_a_native_failure() {
    let service = Recording {
        fails: true,
        ..Recording::default()
    };
    let help = Help::new(Box::new(service.clone()));

    assert_eq!(
        help.hand_address_to_browser(),
        Err(NativeFailure::Unavailable)
    );
    assert_eq!(service.handed().len(), 1);
}
