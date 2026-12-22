//! Layer 1: the reading port crosses a trait object with owned values.

use std::path::{Path, PathBuf};

use super::{JourneyServer, MockJourneyServer};
use crate::domain::{
    Answer, ChangeStatus, ChangeStep, Generation, Journey, LossCause, Offered, Offers, Reading,
    ReadingAt, SeedState, UnusableKind, WalkStates,
};
use crate::ports::SearchPath;

fn at() -> ReadingAt {
    ReadingAt {
        core: PathBuf::from("/core"),
        instance: PathBuf::from("/instance"),
        project: "tracker18".to_string(),
    }
}

fn journey() -> Journey {
    Journey {
        seed: SeedState::NotPicked,
        trail_entries: 79,
        open_stations: Vec::new(),
    }
}

fn change_step() -> ChangeStep {
    ChangeStep {
        state_file: "/instance/system/logs/state.json".to_string(),
        status: ChangeStatus::NothingPending,
        change: None,
        steps: Vec::new(),
    }
}

#[test]
fn the_reading_port_can_be_mocked_with_owned_answers() {
    let mut mock = MockJourneyServer::new();
    mock.expect_offers().returning(|_, _| Offered::Connected {
        generation: Generation(1),
        offers: Offers {
            journey: true,
            change_step: true,
            walk_states: true,
        },
    });
    mock.expect_read_journey().returning(|_| Answer::Read {
        generation: Generation(1),
        value: journey(),
    });
    mock.expect_read_change_step().returning(|_| Answer::Read {
        generation: Generation(1),
        value: change_step(),
    });
    mock.expect_read_walk_states().returning(|_| Answer::Read {
        generation: Generation(1),
        value: WalkStates { walks: Vec::new() },
    });
    let port: Box<dyn JourneyServer> = Box::new(mock);

    let offered = port.offers(Path::new("/core"), &SearchPath::default());
    assert!(matches!(offered, Offered::Connected { .. }));
    assert_eq!(
        port.read_journey(&at()),
        Answer::Read {
            generation: Generation(1),
            value: journey()
        }
    );
    assert_eq!(
        port.read_change_step(&at()),
        Answer::Read {
            generation: Generation(1),
            value: change_step()
        }
    );
    assert_eq!(
        port.read_walk_states(&at()),
        Answer::Read {
            generation: Generation(1),
            value: WalkStates { walks: Vec::new() }
        }
    );
}

#[test]
fn a_mocked_port_returns_each_non_read_answer() {
    let mut mock = MockJourneyServer::new();
    let mut answers = vec![
        Answer::Refused {
            generation: Generation(2),
            text: "no such project".to_string(),
        },
        Answer::Unusable {
            generation: Generation(2),
            kind: UnusableKind::NotJson,
        },
        Answer::NotOffered,
        Answer::Lost {
            cause: LossCause::Exited,
        },
    ];
    mock.expect_read_journey()
        .times(4)
        .returning(move |_| answers.remove(0));
    let port: Box<dyn JourneyServer> = Box::new(mock);

    assert!(matches!(
        port.read_journey(&at()),
        Answer::Refused { text, .. } if text == "no such project"
    ));
    assert!(matches!(
        port.read_journey(&at()),
        Answer::Unusable {
            kind: UnusableKind::NotJson,
            ..
        }
    ));
    assert_eq!(port.read_journey(&at()), Answer::NotOffered);
    assert_eq!(
        port.read_journey(&at()),
        Answer::Lost {
            cause: LossCause::Exited
        }
    );
}

#[test]
fn each_reading_has_its_own_stable_name() {
    let names = [
        Reading::Journey.name(),
        Reading::ChangeStep.name(),
        Reading::WalkStates.name(),
    ];

    for (index, name) in names.iter().enumerate() {
        assert!(!name.is_empty());
        assert!(
            name.chars().all(|c| c.is_ascii_lowercase() || c == '_'),
            "{name} is lower-case with underscores"
        );
        assert!(!names[..index].contains(name), "{name} is repeated");
    }
}
