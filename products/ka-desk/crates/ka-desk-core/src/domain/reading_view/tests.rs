use super::*;
use crate::domain::readings::StepRun;
use crate::domain::readings::{ChangeStatus, SeedState};
use std::{path::PathBuf, time::Duration};

#[test]
fn held_reading_presentation_keeps_each_availability_case() {
    let mut held = Held::<u32>::default();
    assert!(matches!(status(&held, true, false), Status::Unread));
    assert!(matches!(status(&held, false, false), Status::CannotBeShown));
    assert!(matches!(status(&held, true, true), Status::Unreachable));
    held.unusable = true;
    assert!(matches!(status(&held, true, false), Status::CannotBeShown));
    held.value = Some(42);
    assert!(matches!(status(&held, true, false), Status::Value(42)));
    assert!(matches!(status(&held, false, true), Status::Value(42)));
    assert!(matches!(status(&held, false, false), Status::CannotBeShown));
    let mut project = OpenProject::new(1, PathBuf::from("/fixture/instance"), "project".into());
    project.journey.value = Some(Journey {
        seed: SeedState::NotPicked,
        trail_entries: 0,
        open_stations: vec![],
    });
    let offers = Offers {
        journey: true,
        change_step: true,
        walk_states: true,
    };
    assert!(matches!(journey_status(&project, offers), Status::Value(_)));
    project.journey_returning = true;
    assert!(matches!(
        journey_status(&project, offers),
        Status::CannotBeShown
    ));
    assert!(matches!(change_status(&project, offers), Status::Unread));
    project.change_step.value = Some(ChangeStep {
        state_file: "state".into(),
        status: ChangeStatus::Ended,
        change: None,
        steps: vec![],
    });
    assert!(matches!(change_status(&project, offers), Status::Value(_)));
}

#[test]
fn presentation_primitives_preserve_order_identity_and_old_time() {
    let station = SeedStation {
        name: "same name".into(),
        path: "one".into(),
        ticked: false,
    };
    let mut open = OpenStation {
        name: "different name".into(),
        path: "one".into(),
        reached_when: None,
    };
    assert!(is_open(&station, &[open.clone()]));
    open.path = "two".into();
    assert!(!is_open(&station, &[open]));
    let line = plain("key", "words");
    assert_eq!(line.key, "key");
    assert_eq!(line.text, "words");
    assert!(line.path.is_none() && line.old.is_none() && line.mark.is_none());
    assert!(line.lines.is_empty() && !line.marks_change);
    let answer = answered_group(
        PartKey::Stands,
        Source::Journey,
        &[line, plain("next", "later")],
    );
    assert_eq!(answer.part, PartKey::Stands);
    assert_eq!(answer.source, Source::Journey);
    assert_eq!(answer.keys, ["key", "next"]);
    let moment = Moment {
        since_start: Duration::from_secs(10),
        clock_time: "14:05".into(),
    };
    let mut held = Held::<u32> {
        read_at: Some(moment.clone()),
        ..Default::default()
    };
    assert!(old_since(&held).is_none() && old_mark(&held).is_none());
    held.old = true;
    assert_eq!(old_since(&held), Some(&moment));
    assert_eq!(old_mark(&held), Some(read_at_mark(&moment)));
    assert_eq!(
        read_at_mark(&moment),
        words::fill(words::OLD_READ_AT, &[(words::TIME_READ, "14:05")])
    );
    held.read_at = None;
    assert!(old_mark(&held).is_none());
}

pub(crate) fn change(
    status: ChangeStatus,
    key: Option<&str>,
    steps: &[(&str, &str)],
) -> ChangeStep {
    ChangeStep {
        state_file: "/work/inst/change.json".into(),
        status,
        change: key.map(str::to_string),
        steps: steps
            .iter()
            .map(|(step, run)| StepRun {
                step: (*step).into(),
                run: (*run).into(),
            })
            .collect(),
    }
}
