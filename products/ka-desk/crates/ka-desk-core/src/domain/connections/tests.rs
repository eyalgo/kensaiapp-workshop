use std::path::{Path, PathBuf};

use super::{Connection, Connections};
use crate::domain::{Failure, Generation, LossCause, Offered, Offers, Reading};

fn core() -> PathBuf {
    PathBuf::from("/work/kensai/core")
}

fn offers(journey: bool) -> Offers {
    Offers {
        journey,
        change_step: false,
        walk_states: false,
    }
}

fn connected(generation: u64, journey: bool) -> Offered {
    Offered::Connected {
        generation: Generation(generation),
        offers: offers(journey),
    }
}

fn unreachable(cause: LossCause) -> Offered {
    Offered::Unreachable { cause }
}

#[test]
fn a_core_starts_as_not_yet_and_connects_on_an_offered_list() {
    let mut connections = Connections::default();
    assert_eq!(connections.state(&core()), Connection::NotYet);

    let failure = connections.record(&core(), &connected(1, true));
    assert_eq!(failure, None);
    assert_eq!(
        connections.state(&core()),
        Connection::Connected {
            generation: Generation(1),
            offers: offers(true),
        }
    );
    assert!(connections.is_connected(&core()));
    assert_eq!(connections.generation(&core()), Some(Generation(1)));
}

#[test]
fn a_core_that_cannot_be_reached_becomes_unreachable_and_returns_one_failure() {
    let mut connections = Connections::default();
    let failure = connections.record(&core(), &unreachable(LossCause::DidNotStart));
    assert_eq!(
        failure,
        Some(Failure::JourneyServerDidNotStart {
            core: core(),
            cause: LossCause::DidNotStart,
        })
    );
    assert_eq!(connections.state(&core()), Connection::Unreachable);

    let mut connections = Connections::default();
    connections.record(&core(), &connected(1, true));
    let failure = connections.record(&core(), &unreachable(LossCause::Exited));
    assert_eq!(
        failure,
        Some(Failure::JourneyServerLost {
            core: core(),
            instance: None,
            project: None,
            reading: None,
            cause: LossCause::Exited,
        })
    );
    assert_eq!(connections.state(&core()), Connection::Unreachable);
}

#[test]
fn repeated_failed_attempts_while_unreachable_return_no_further_failure() {
    let mut connections = Connections::default();
    let failures: Vec<Failure> = (0..3)
        .filter_map(|_| connections.record(&core(), &unreachable(LossCause::DidNotStart)))
        .collect();
    assert_eq!(failures.len(), 1);
}

#[test]
fn an_unreachable_core_that_connects_and_fails_again_returns_a_new_failure() {
    let mut connections = Connections::default();
    assert!(
        connections
            .record(&core(), &unreachable(LossCause::DidNotStart))
            .is_some()
    );
    assert_eq!(connections.record(&core(), &connected(2, true)), None);
    assert!(
        connections
            .record(&core(), &unreachable(LossCause::NoAnswer))
            .is_some()
    );
}

#[test]
fn the_offers_change_across_ticks_while_connected() {
    let mut connections = Connections::default();
    connections.record(&core(), &connected(1, false));
    assert!(!connections.offers_read_journey(&core()));

    connections.record(&core(), &connected(1, true));
    assert!(connections.offers_read_journey(&core()));

    connections.record(&core(), &connected(1, false));
    assert!(!connections.offers_read_journey(&core()));
    assert!(connections.is_connected(&core()), "no reconnect was needed");
}

#[test]
fn a_new_generation_replaces_the_held_one() {
    let mut connections = Connections::default();
    connections.record(&core(), &connected(1, true));
    connections.record(&core(), &connected(2, true));
    assert_eq!(connections.generation(&core()), Some(Generation(2)));
}

#[test]
fn a_core_with_no_attempt_yet_offers_no_reading() {
    let connections = Connections::default();
    let other = Path::new("/work/other/core");
    assert!(!connections.is_connected(other));
    assert!(!connections.offers_read_journey(other));
    assert_eq!(connections.generation(other), None);
}

#[test]
fn a_reading_lost_while_connected_returns_one_lost_failure_with_its_context() {
    let mut connections = Connections::default();
    connections.record(&core(), &connected(1, true));
    let instance = Path::new("/work/inst");
    let failure = connections.lose(
        &core(),
        instance,
        "tracker18",
        Reading::Journey,
        LossCause::NoAnswer,
    );
    assert_eq!(
        failure,
        Some(Failure::JourneyServerLost {
            core: core(),
            instance: Some(PathBuf::from("/work/inst")),
            project: Some("tracker18".into()),
            reading: Some(Reading::Journey),
            cause: LossCause::NoAnswer,
        })
    );
    assert_eq!(connections.state(&core()), Connection::Unreachable);
    let again = connections.lose(
        &core(),
        instance,
        "tracker18",
        Reading::Journey,
        LossCause::NoAnswer,
    );
    assert_eq!(again, None, "one line for a run of losses");
}
