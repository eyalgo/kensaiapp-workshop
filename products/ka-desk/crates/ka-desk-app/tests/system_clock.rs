//! Layer 2: the system clock, which is the one owner of the clock (QC-12).

use std::time::Duration;

use ka_desk_app::adapters::system_clock::SystemClock;
use ka_desk_core::Clock;

#[test]
fn since_start_never_decreases() {
    let clock = SystemClock::new();

    let first = clock.now();
    let second = clock.now();

    assert!(second.since_start >= first.since_start);
}

#[test]
fn the_clock_time_is_not_empty() {
    let moment = SystemClock::new().now();

    assert!(!moment.clock_time.trim().is_empty(), "{moment:?}");
}

#[test]
fn pause_waits_at_least_its_length() {
    let clock = SystemClock::new();
    let length = Duration::from_millis(120);

    let before = clock.now();
    clock.pause(length);
    let after = clock.now();

    assert!(
        after.since_start - before.since_start >= length,
        "{before:?} then {after:?}"
    );
}
