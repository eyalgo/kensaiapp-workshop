//! The marks through the desk: a publish remembers what it drew (CP-502, CP-507, CP-508).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use super::*;
use crate::domain::{
    Answer, ChangeStatus, ChangeStep, Generation, Journey, Line, Offered, Offers, SeedState,
    StepRun, Tool, WalkStates,
};
use crate::ports::Moment;

const INSTANCE: &str = "/a";

/// What the scripted server answers and what the clock reads, both moved by the test.
#[derive(Clone)]
struct Script {
    step: Arc<Mutex<&'static str>>,
    seconds: Arc<AtomicU64>,
}

impl Script {
    fn new() -> Self {
        Self {
            step: Arc::new(Mutex::new("plan")),
            seconds: Arc::new(AtomicU64::new(10)),
        }
    }

    fn step_is(&self, step: &'static str) {
        *self.step.lock().unwrap() = step;
    }

    fn time_is(&self, seconds: u64) {
        self.seconds.store(seconds, Ordering::SeqCst);
    }
}

fn read<T>(value: T) -> Answer<T> {
    Answer::Read {
        generation: Generation(1),
        value,
    }
}

fn serving(script: &Script) -> Mocks {
    let mut mocks = Mocks::new();
    let seconds = Arc::clone(&script.seconds);
    mocks.clock.expect_now().returning(move || Moment {
        since_start: Duration::from_secs(seconds.load(Ordering::SeqCst)),
        clock_time: "14:05".into(),
    });
    mocks
        .journey
        .expect_offers()
        .returning(|_, _| Offered::Connected {
            generation: Generation(1),
            offers: Offers {
                journey: true,
                change_step: true,
                walk_states: true,
            },
        });
    mocks.journey.expect_read_journey().returning(|_| {
        read(Journey {
            seed: SeedState::NotPicked,
            trail_entries: 3,
            open_stations: vec![],
        })
    });
    let step = Arc::clone(&script.step);
    mocks.journey.expect_read_change_step().returning(move |_| {
        read(ChangeStep {
            state_file: "/work/state.json".into(),
            status: ChangeStatus::Running,
            change: Some("first".into()),
            steps: vec![StepRun {
                step: (*step.lock().unwrap()).into(),
                run: "a".into(),
            }],
        })
    });
    mocks
        .journey
        .expect_read_walk_states()
        .returning(|_| read(WalkStates { walks: vec![] }));
    mocks.settings.expect_save().returning(|_| Ok(()));
    mocks
}

/// A desk with "tracker18" opened by name and all three of its readings drawn.
fn showing_the_project(script: &Script) -> Desk {
    let desk = settled(serving(script), loaded(&[INSTANCE]));
    desk.update(|session| {
        for listed in session.instances_mut() {
            listed.found_core = Some(PathBuf::from("/core"));
        }
    });
    desk.follow_once();
    open_by_name(&desk);
    desk
}

fn open_by_name(desk: &Desk) {
    desk.open_project(Path::new(INSTANCE), "tracker18");
    desk.follow_once();
}

/// A desk showing "Step: review" with its mark, first shown at 20 seconds.
fn with_a_marked_step(script: &Script) -> Desk {
    let desk = showing_the_project(script);
    script.step_is("review");
    script.time_is(20);
    desk.follow_once();
    desk
}

/// The words of the mark on the drawn line reading `text`; the line must be drawn.
fn mark_on(desk: &Desk, text: &str) -> Option<String> {
    fn find<'a>(lines: &'a [Line], text: &str) -> Option<&'a Line> {
        lines.iter().find_map(|line| {
            if line.text == text {
                Some(line)
            } else {
                find(&line.lines, text)
            }
        })
    }
    let Body::ProjectView { parts, .. } = desk.wait_for_view(None).body else {
        panic!("expected the project view");
    };
    parts
        .iter()
        .find_map(|part| find(&part.lines, text))
        .unwrap_or_else(|| panic!("no line reads {text}"))
        .mark
        .as_ref()
        .map(|mark| mark.text.clone())
}

#[test]
fn a_published_change_is_marked_and_a_tick_that_changes_nothing_publishes_nothing() {
    let script = Script::new();
    let desk = showing_the_project(&script);
    assert_eq!(mark_on(&desk, "Step: plan"), None);

    script.step_is("review");
    desk.follow_once();

    assert_eq!(
        mark_on(&desk, "Step: review").as_deref(),
        Some("Updated · just now")
    );
    let published = desk.wait_for_view(None).revision;
    desk.follow_once();
    assert_eq!(desk.wait_for_view(None).revision, published);
}

#[test]
fn the_same_project_opened_again_by_name_keeps_the_mark_with_its_age() {
    let script = Script::new();
    let desk = with_a_marked_step(&script);

    let before = serde_json::to_value(desk.wait_for_view(None)).unwrap();
    let opening = before["body"]["open_serial"]
        .as_u64()
        .expect("an opening serial");
    desk.follow_once();
    let refreshed = serde_json::to_value(desk.wait_for_view(None)).unwrap();
    assert_eq!(refreshed["body"]["open_serial"], opening);

    script.time_is(140);
    open_by_name(&desk);
    let reopened = serde_json::to_value(desk.wait_for_view(None)).unwrap();
    assert!(reopened["body"]["open_serial"].as_u64().unwrap() > opening);

    assert_eq!(
        mark_on(&desk, "Step: review").as_deref(),
        Some("Updated · 2 min ago")
    );
}

#[test]
fn another_screen_advances_nothing_and_the_next_project_view_marks_the_change_at_just_now() {
    let script = Script::new();
    let desk = with_a_marked_step(&script);

    desk.update(|session| session.missing_tools = vec![Tool::Git]);
    script.step_is("close");
    script.time_is(200);
    desk.follow_once();
    assert!(matches!(
        desk.wait_for_view(None).body,
        Body::MissingTools { .. }
    ));
    desk.update(|session| session.missing_tools = Vec::new());

    assert_eq!(
        mark_on(&desk, "Step: close").as_deref(),
        Some("Updated · just now")
    );
}

#[test]
fn a_new_desk_over_the_same_setting_starts_with_no_mark() {
    let script = Script::new();
    drop(with_a_marked_step(&script));

    let relaunched = showing_the_project(&script);

    assert_eq!(mark_on(&relaunched, "Step: review"), None);
}

#[test]
fn pending_refused_and_superseded_openings_keep_the_published_opening_serial() {
    let script = Script::new();
    let desk = with_a_marked_step(&script);
    let serial = |desk: &Desk| {
        let Body::ProjectView { open_serial, .. } = desk.wait_for_view(None).body else {
            panic!("expected a project view");
        };
        open_serial
    };
    let opened = serial(&desk);
    let first =
        desk.update(|session| session.begin_opening(PathBuf::from(INSTANCE), "tracker18".into()));
    assert_eq!(serial(&desk), opened, "a pending request is not an opening");
    let replacement =
        desk.update(|session| session.begin_opening(PathBuf::from(INSTANCE), "nope".into()));
    desk.update(|session| {
        assert!(!session.refuse_opening(first, "late refusal".into()));
    });
    assert_eq!(
        serial(&desk),
        opened,
        "the superseded request changes nothing"
    );
    desk.update(|session| {
        assert!(session.refuse_opening(replacement, "No such project".into()));
    });
    assert_eq!(serial(&desk), opened, "a refusal is not an opening");
    assert_eq!(
        mark_on(&desk, "Step: review").as_deref(),
        Some("Updated · just now")
    );
}
