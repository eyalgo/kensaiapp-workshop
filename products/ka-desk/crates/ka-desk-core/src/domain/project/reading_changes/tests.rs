use std::time::Duration;

use super::{LatestChange, ReadingChange, ReadingChanges};
use crate::ports::{Moment, Offers, Reading};

const READINGS: [Reading; 2] = [Reading::ChangeStep, Reading::WalkStates];

fn at(seconds: u64) -> Moment {
    Moment {
        since_start: Duration::from_secs(seconds),
        clock_time: format!("t{seconds}"),
    }
}

fn all_listed() -> Offers {
    Offers {
        journey: true,
        change_step: true,
        walk_states: true,
    }
}

/// All three readings listed, except that `reading` is listed only when `named`.
fn offers(reading: Reading, named: bool) -> Offers {
    let mut offers = all_listed();
    match reading {
        Reading::Journey => offers.journey = named,
        Reading::ChangeStep => offers.change_step = named,
        Reading::WalkStates => offers.walk_states = named,
    }
    offers
}

fn kind(changes: &ReadingChanges, reading: Reading) -> Option<ReadingChange> {
    changes.line(reading).map(|(kind, _)| kind)
}

fn first_shown(changes: &ReadingChanges, reading: Reading) -> Option<Moment> {
    changes
        .line(reading)
        .and_then(|(_, moment)| moment.cloned())
}

#[test]
fn a_reading_listed_then_unlisted_is_withdrawn_and_then_listed_is_back() {
    for reading in READINGS {
        let mut changes = ReadingChanges::baseline(all_listed(), None);
        assert_eq!(kind(&changes, reading), None, "{reading:?} at baseline");

        changes.take(offers(reading, false));
        assert_eq!(kind(&changes, reading), Some(ReadingChange::Withdrawn));

        changes.take(offers(reading, true));
        assert_eq!(kind(&changes, reading), Some(ReadingChange::Back));

        changes.take(offers(reading, false));
        assert_eq!(
            kind(&changes, reading),
            Some(ReadingChange::Withdrawn),
            "a withdrawal replaces the return"
        );
    }
}

#[test]
fn a_reading_not_listed_at_baseline_and_then_listed_has_no_line() {
    for reading in READINGS {
        let mut changes = ReadingChanges::baseline(offers(reading, false), None);
        changes.take(offers(reading, true));
        assert_eq!(kind(&changes, reading), None, "{reading:?}");
    }
}

#[test]
fn a_kept_withdrawal_comes_back_when_the_baseline_does_not_list_the_reading_and_a_listing_does() {
    for reading in READINGS {
        let mut kept = ReadingChanges::baseline(all_listed(), None);
        kept.take(offers(reading, false));
        assert_eq!(kind(&kept, reading), Some(ReadingChange::Withdrawn));

        let mut changes = ReadingChanges::baseline(offers(reading, false), Some(&kept));
        assert_eq!(kind(&changes, reading), Some(ReadingChange::Withdrawn));
        changes.take(offers(reading, true));
        assert_eq!(kind(&changes, reading), Some(ReadingChange::Back));
    }
}

#[test]
fn a_listing_that_only_repeats_the_last_one_changes_nothing() {
    for reading in READINGS {
        let mut changes = ReadingChanges::baseline(all_listed(), None);
        changes.take(offers(reading, false));
        changes.stamp(&at(10));
        changes.take(offers(reading, false));
        assert_eq!(kind(&changes, reading), Some(ReadingChange::Withdrawn));
        assert_eq!(first_shown(&changes, reading), Some(at(10)), "{reading:?}");
    }
}

#[test]
fn a_listing_that_repeats_the_return_changes_nothing() {
    for reading in READINGS {
        let mut changes = ReadingChanges::baseline(all_listed(), None);
        changes.take(offers(reading, false));
        changes.take(offers(reading, true));
        changes.stamp(&at(20));
        changes.take(offers(reading, true));
        assert_eq!(kind(&changes, reading), Some(ReadingChange::Back));
        assert_eq!(first_shown(&changes, reading), Some(at(20)), "{reading:?}");
    }
}

#[test]
fn the_two_readings_move_apart_and_the_journey_listing_moves_neither() {
    let mut changes = ReadingChanges::baseline(all_listed(), None);
    changes.take(offers(Reading::ChangeStep, false));
    assert_eq!(
        kind(&changes, Reading::ChangeStep),
        Some(ReadingChange::Withdrawn)
    );
    assert_eq!(kind(&changes, Reading::WalkStates), None);

    let change_step_still_unlisted = |journey| Offers {
        journey,
        change_step: false,
        walk_states: true,
    };
    changes.take(change_step_still_unlisted(false));
    changes.take(change_step_still_unlisted(true));
    assert_eq!(
        kind(&changes, Reading::ChangeStep),
        Some(ReadingChange::Withdrawn),
        "the journey listing leaves the change step's line alone"
    );
    assert_eq!(kind(&changes, Reading::WalkStates), None);
    assert_eq!(kind(&changes, Reading::Journey), None, "it has no line");
}

#[test]
fn a_replacement_clears_the_first_shown_moment_and_a_stamp_sets_only_an_unshown_one() {
    for reading in READINGS {
        let mut changes = ReadingChanges::baseline(all_listed(), None);
        changes.take(offers(reading, false));
        assert_eq!(first_shown(&changes, reading), None, "unshown at first");

        changes.stamp(&at(10));
        assert_eq!(first_shown(&changes, reading), Some(at(10)));
        changes.stamp(&at(30));
        assert_eq!(
            first_shown(&changes, reading),
            Some(at(10)),
            "a stamp keeps the first moment"
        );

        changes.take(offers(reading, true));
        assert_eq!(kind(&changes, reading), Some(ReadingChange::Back));
        assert_eq!(
            first_shown(&changes, reading),
            None,
            "a replacement clears it"
        );
        changes.stamp(&at(40));
        assert_eq!(first_shown(&changes, reading), Some(at(40)));
    }
}

#[test]
fn the_baseline_keeps_the_kept_values_lines_with_their_first_shown_moments() {
    let mut kept = ReadingChanges::baseline(all_listed(), None);
    kept.take(offers(Reading::ChangeStep, false));
    kept.stamp(&at(10));
    kept.take(offers(Reading::WalkStates, false));
    kept.take(offers(Reading::WalkStates, true));
    kept.take(offers(Reading::ChangeStep, true));
    kept.take(offers(Reading::ChangeStep, false));
    kept.stamp(&at(20));

    let changes = ReadingChanges::baseline(all_listed(), Some(&kept));
    assert_eq!(
        kind(&changes, Reading::ChangeStep),
        Some(ReadingChange::Withdrawn)
    );
    assert_eq!(first_shown(&changes, Reading::ChangeStep), Some(at(20)));
    assert_eq!(
        kind(&changes, Reading::WalkStates),
        Some(ReadingChange::Back)
    );
    assert_eq!(first_shown(&changes, Reading::WalkStates), Some(at(20)));
}

fn latest(changes: &ReadingChanges, reading: Reading) -> Option<LatestChange> {
    changes.latest(reading)
}

fn numbered(change: ReadingChange, number: u64) -> Option<LatestChange> {
    Some(LatestChange { change, number })
}

#[test]
fn latest_numbers_each_change_of_one_reading_in_order() {
    for reading in READINGS {
        let mut changes = ReadingChanges::baseline(all_listed(), None);
        changes.take(offers(reading, false));
        assert_eq!(
            latest(&changes, reading),
            numbered(ReadingChange::Withdrawn, 1)
        );
        changes.take(offers(reading, true));
        assert_eq!(latest(&changes, reading), numbered(ReadingChange::Back, 2));
        changes.take(offers(reading, false));
        assert_eq!(
            latest(&changes, reading),
            numbered(ReadingChange::Withdrawn, 3),
            "{reading:?}"
        );
    }
}

#[test]
fn the_two_readings_count_apart() {
    let mut changes = ReadingChanges::baseline(all_listed(), None);
    changes.take(offers(Reading::WalkStates, false));
    changes.take(offers(Reading::WalkStates, true));
    changes.take(Offers {
        journey: true,
        change_step: false,
        walk_states: true,
    });
    assert_eq!(
        latest(&changes, Reading::ChangeStep),
        numbered(ReadingChange::Withdrawn, 1)
    );
    assert_eq!(
        latest(&changes, Reading::WalkStates),
        numbered(ReadingChange::Back, 2)
    );
}

#[test]
fn a_listing_that_repeats_the_last_one_takes_no_number() {
    for reading in READINGS {
        let mut changes = ReadingChanges::baseline(all_listed(), None);
        changes.take(offers(reading, false));
        let first = latest(&changes, reading);
        changes.take(offers(reading, false));
        assert_eq!(latest(&changes, reading), first, "{reading:?}");
        assert_eq!(first, numbered(ReadingChange::Withdrawn, 1));
    }
}

#[test]
fn baseline_with_a_kept_value_keeps_its_numbers_and_counts_on() {
    for reading in READINGS {
        let mut kept = ReadingChanges::baseline(all_listed(), None);
        kept.take(offers(reading, false));
        kept.take(offers(reading, true));
        let mut changes = ReadingChanges::baseline(all_listed(), Some(&kept));
        assert_eq!(latest(&changes, reading), numbered(ReadingChange::Back, 2));
        changes.take(offers(reading, false));
        assert_eq!(
            latest(&changes, reading),
            numbered(ReadingChange::Withdrawn, 3),
            "{reading:?}"
        );
    }
}

#[test]
fn latest_of_the_journey_reading_is_none_and_so_is_one_that_never_changed() {
    let mut changes = ReadingChanges::baseline(all_listed(), None);
    changes.take(offers(Reading::ChangeStep, false));
    assert_eq!(latest(&changes, Reading::Journey), None);
    assert_eq!(latest(&changes, Reading::WalkStates), None);
}

fn listing_of(changes: &ReadingChanges) -> Offers {
    changes.listing(false)
}

#[test]
fn a_value_never_given_a_listing_reads_every_reading_as_not_listed() {
    let changes = ReadingChanges::default();
    assert_eq!(
        changes.listing(true),
        Offers {
            journey: true,
            change_step: false,
            walk_states: false,
        }
    );
    assert!(!changes.listing(false).journey);
}

#[test]
fn the_baseline_offers_are_the_listing_read_back() {
    let offers = Offers {
        journey: true,
        change_step: false,
        walk_states: true,
    };
    let changes = ReadingChanges::baseline(offers, None);
    assert!(changes.listing(true).walk_states);
    assert!(!changes.listing(true).change_step);
}

#[test]
fn a_taken_listing_replaces_the_listing_and_a_withdrawal_reads_back_as_not_listed() {
    let mut changes = ReadingChanges::baseline(all_listed(), None);
    assert!(listing_of(&changes).walk_states);

    changes.take(offers(Reading::WalkStates, false));
    assert!(!listing_of(&changes).walk_states);
    assert!(listing_of(&changes).change_step);

    changes.take(all_listed());
    assert!(listing_of(&changes).walk_states);
}

#[test]
fn the_listing_read_carries_the_journey_flag_it_is_given() {
    let changes = ReadingChanges::baseline(all_listed(), None);
    assert!(changes.listing(true).journey);
    assert!(!changes.listing(false).journey);
}
