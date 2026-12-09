//! The one owner of the clock (QC-12): the monotonic time since it began, and the owner's time
//! of day as macOS formats it. No other module of the crate reads a clock.

use std::thread;
use std::time::{Duration, Instant};

use ka_desk_core::{Clock, Moment};
use objc2_foundation::{NSDate, NSDateFormatter, NSDateFormatterStyle};

/// The system's clock, started when it is made.
pub struct SystemClock {
    began: Instant,
}

impl SystemClock {
    pub fn new() -> Self {
        Self {
            began: Instant::now(),
        }
    }
}

impl Default for SystemClock {
    fn default() -> Self {
        Self::new()
    }
}

impl Clock for SystemClock {
    fn now(&self) -> Moment {
        Moment {
            since_start: self.began.elapsed(),
            clock_time: local_time_of_day(),
        }
    }

    fn pause(&self, length: Duration) {
        thread::sleep(length);
    }
}

/// The time of day as macOS formats it for the owner: the short time style, no date. A formatter
/// is not `Send`, so each call makes its own.
fn local_time_of_day() -> String {
    let formatter = NSDateFormatter::new();
    formatter.setDateStyle(NSDateFormatterStyle::NoStyle);
    formatter.setTimeStyle(NSDateFormatterStyle::ShortStyle);
    formatter.stringFromDate(&NSDate::now()).to_string()
}
