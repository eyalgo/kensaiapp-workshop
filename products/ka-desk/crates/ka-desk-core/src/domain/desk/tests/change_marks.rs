//! The marks through the desk: a publish remembers what it drew (CP-502, CP-507, CP-508).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use super::*;
use crate::domain::session::Session;
use crate::domain::{Line, Mark, PartKey, ReadingChanges, Tool, words};
use crate::ports::{
    Answer, ChangeStatus, ChangeStep, Generation, Journey, LossCause, Moment, Offered, Offers,
    OpenStation, SeedState, StepRun, Walk, WalkCase, WalkKind, WalkStates, WalkStep,
};

const INSTANCE: &str = "/a";

/// What the scripted server answers and what the clock reads, both moved by the test.
#[derive(Clone)]
struct Script {
    steps: Arc<Mutex<Vec<&'static str>>>,
    /// The key of the change in flight.
    change: Arc<Mutex<&'static str>>,
    stations: Arc<Mutex<Vec<&'static str>>>,
    seconds: Arc<AtomicU64>,
    walking: Arc<AtomicBool>,
    /// The step the running walk is on, when it names one.
    walk_step: Arc<Mutex<Option<&'static str>>>,
    /// Whether the server lists `read_walk_states`.
    walk_states_listed: Arc<AtomicBool>,
    /// Whether the server lists `read_change_step`.
    change_step_listed: Arc<AtomicBool>,
    /// Whether the server lists `read_journey`.
    journey_listed: Arc<AtomicBool>,
    /// Whether the server answers at all.
    reachable: Arc<AtomicBool>,
}

impl Script {
    fn new() -> Self {
        Self {
            steps: Arc::new(Mutex::new(vec!["plan"])),
            change: Arc::new(Mutex::new("first")),
            stations: Arc::new(Mutex::new(vec![])),
            seconds: Arc::new(AtomicU64::new(10)),
            walking: Arc::new(AtomicBool::new(false)),
            walk_step: Arc::new(Mutex::new(None)),
            walk_states_listed: Arc::new(AtomicBool::new(true)),
            change_step_listed: Arc::new(AtomicBool::new(true)),
            journey_listed: Arc::new(AtomicBool::new(true)),
            reachable: Arc::new(AtomicBool::new(true)),
        }
    }

    fn step_is(&self, step: &'static str) {
        *self.steps.lock().unwrap() = vec![step];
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
    let walk_states_listed = Arc::clone(&script.walk_states_listed);
    let change_step_listed = Arc::clone(&script.change_step_listed);
    let journey_listed = Arc::clone(&script.journey_listed);
    let reachable = Arc::clone(&script.reachable);
    mocks.journey.expect_offers().returning(move |_, _| {
        if !reachable.load(Ordering::SeqCst) {
            return Offered::Unreachable {
                cause: LossCause::NoAnswer,
            };
        }
        Offered::Connected {
            generation: Generation(1),
            offers: Offers {
                journey: journey_listed.load(Ordering::SeqCst),
                change_step: change_step_listed.load(Ordering::SeqCst),
                walk_states: walk_states_listed.load(Ordering::SeqCst),
            },
        }
    });
    let stations = Arc::clone(&script.stations);
    mocks.journey.expect_read_journey().returning(move |_| {
        read(Journey {
            seed: SeedState::NotPicked,
            trail_entries: 3,
            open_stations: stations
                .lock()
                .unwrap()
                .iter()
                .map(|name| OpenStation {
                    name: (*name).into(),
                    path: format!("/work/{name}.md"),
                    reached_when: None,
                })
                .collect(),
        })
    });
    let steps = Arc::clone(&script.steps);
    let change = Arc::clone(&script.change);
    mocks.journey.expect_read_change_step().returning(move |_| {
        read(ChangeStep {
            state_file: "/work/state.json".into(),
            status: ChangeStatus::Running,
            change: Some((*change.lock().unwrap()).into()),
            steps: steps
                .lock()
                .unwrap()
                .iter()
                .map(|step| StepRun {
                    step: (*step).into(),
                    run: "a".into(),
                })
                .collect(),
        })
    });
    let walking = Arc::clone(&script.walking);
    let walk_step = Arc::clone(&script.walk_step);
    mocks.journey.expect_read_walk_states().returning(move |_| {
        read(WalkStates {
            walks: if walking.load(Ordering::SeqCst) {
                vec![Walk {
                    kind: WalkKind::Walk,
                    state_file: "/work/walk.json".into(),
                    case: WalkCase::Running,
                    steps: walk_step
                        .lock()
                        .unwrap()
                        .iter()
                        .map(|step| WalkStep {
                            step: Some((*step).into()),
                            ..WalkStep::default()
                        })
                        .collect(),
                }]
            } else {
                vec![]
            },
        })
    });
    mocks.settings.expect_save().returning(|_| Ok(()));
    mocks
}

/// A desk with "tracker18" opened by name and all three of its readings drawn.
fn showing_the_project(script: &Script) -> Desk {
    showing_with(serving(script))
}

fn showing_with(mocks: Mocks) -> Desk {
    let desk = settled(mocks, loaded(&[INSTANCE]));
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
fn mark_record(desk: &Desk, text: &str) -> Option<Mark> {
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
        .cloned()
}

fn mark_on(desk: &Desk, text: &str) -> Option<String> {
    mark_record(desk, text).map(|mark| mark.text)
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
        Some("New · just now")
    );
    let published = desk.wait_for_view(None).revision;
    desk.follow_once();
    assert_eq!(desk.wait_for_view(None).revision, published);
}

#[test]
fn the_same_project_opened_again_by_name_keeps_the_mark_with_its_age() {
    let script = Script::new();
    let desk = with_a_marked_step(&script);

    let standing = mark_record(&desk, "Step: review").unwrap();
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
        mark_record(&desk, "Step: review").unwrap().key,
        standing.key
    );

    assert_eq!(
        mark_on(&desk, "Step: review").as_deref(),
        Some("New · 2 min ago")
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
        Some("New · just now")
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
    let mark_key = mark_record(&desk, "Step: review")
        .expect("the step is marked")
        .key;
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
        Some("New · just now")
    );
    assert_eq!(
        mark_record(&desk, "Step: review")
            .expect("the step is still marked")
            .key,
        mark_key,
        "the openings keep the mark's key"
    );
}

fn serial(desk: &Desk) -> u64 {
    let Body::ProjectView { open_serial, .. } = desk.wait_for_view(None).body else {
        panic!("expected a project view");
    };
    open_serial
}

fn removal(desk: &Desk) -> Option<Line> {
    let Body::ProjectView { parts, .. } = desk.wait_for_view(None).body else {
        panic!("expected a project view");
    };
    let part = parts
        .iter()
        .find(|part| part.key == PartKey::Stands)
        .unwrap();
    let gone: Vec<_> = part
        .lines
        .iter()
        .filter(|line| line.key.starts_with("changed-gone-"))
        .collect();
    assert!(gone.len() <= 1);
    if let Some(line) = gone.first() {
        let at = part.lines.iter().position(|one| one == *line).unwrap();
        assert_eq!(
            part.lines[at - 1].key,
            "change",
            "the removal line closes the change's block"
        );
    }
    gone.first().map(|line| (*line).clone())
}

fn independent_desk(script: &Script, instances: &[&str]) -> Desk {
    *script.steps.lock().unwrap() = vec!["plan", "review"];
    *script.stations.lock().unwrap() = vec!["One"];
    let desk = settled(serving(script), loaded(instances));
    desk.update(|session| {
        for listed in session.instances_mut() {
            listed.found_core = Some(PathBuf::from("/core"));
        }
    });
    desk.follow_once();
    open_by_name(&desk);
    desk
}

fn remove_then_add(desk: &Desk, script: &Script) -> (Line, Mark) {
    *script.steps.lock().unwrap() = vec!["plan"];
    script.time_is(100);
    desk.follow_once();
    let removed = removal(desk).unwrap();
    assert_eq!(
        removed.text,
        "Something shown here before is no longer given · just now"
    );
    *script.stations.lock().unwrap() = vec!["One", "Two"];
    script.time_is(220);
    desk.follow_once();
    let station = mark_record(desk, "Open station: Two").unwrap();
    assert_eq!(station.text, "New · just now");
    assert_eq!(removal(desk).unwrap().key, removed.key);
    assert_eq!(
        removal(desk).unwrap().text,
        "Something shown here before is no longer given · 2 min ago"
    );
    (removed, station)
}

fn assert_lifetimes(
    desk: &Desk,
    removed: &Line,
    station: &Mark,
    gone_age: &str,
    station_age: &str,
) {
    let gone = removal(desk).unwrap();
    assert_eq!(gone.key, removed.key);
    assert_eq!(
        gone.text,
        format!("Something shown here before is no longer given · {gone_age}")
    );
    let standing = mark_record(desk, "Open station: Two").unwrap();
    assert_eq!(standing.key, station.key);
    assert_eq!(standing.text, format!("New · {station_age}"));
    assert_eq!(mark_record(desk, "Open station: One"), None);
    let change_mark = mark_on(desk, "Change in flight: first");
    assert!(
        !matches!(change_mark.as_deref(), Some(text) if text.starts_with("New") || text.starts_with("Updated")),
        "the change's own line carries no mark of its own: {change_mark:?}"
    );
}

#[test]
fn published_marks_keep_both_lifetimes_across_independent_readings() {
    let script = Script::new();
    let desk = independent_desk(&script, &[INSTANCE]);
    let (removed, station) = remove_then_add(&desk, &script);
    assert_eq!(mark_on(&desk, "Step: plan"), None);
    script.step_is("close");
    script.time_is(400);
    desk.follow_once();
    assert_lifetimes(&desk, &removed, &station, "5 min ago", "3 min ago");
    let step = mark_record(&desk, "Step: close").unwrap();
    assert_eq!(step.text, "New · just now");
    assert_ne!(step.key, station.key);
}

#[test]
fn same_project_reopening_keeps_both_stamps_through_the_journey_only_view() {
    let script = Script::new();
    let desk = independent_desk(&script, &[INSTANCE]);
    let (removed, station) = remove_then_add(&desk, &script);
    script.step_is("close");
    script.time_is(280);
    desk.follow_once();
    let step = mark_record(&desk, "Step: close").unwrap();
    let opened = serial(&desk);
    script.time_is(400);
    desk.open_project(Path::new(INSTANCE), "tracker18");
    assert!(serial(&desk) > opened);
    assert!(removal(&desk).is_none());
    let Body::ProjectView { parts, .. } = desk.wait_for_view(None).body else {
        panic!("project");
    };
    let change = parts
        .iter()
        .find(|part| part.key == PartKey::Stands)
        .unwrap()
        .lines
        .iter()
        .find(|line| matches!(line.key.as_str(), "change" | "reading"))
        .unwrap();
    assert!(change.mark.is_none() && change.lines.iter().all(|line| line.mark.is_none()));
    let midway = mark_record(&desk, "Open station: Two").unwrap();
    assert_eq!(midway.key, station.key);
    assert_eq!(midway.text, "New · 3 min ago");
    let successful = serial(&desk);
    desk.follow_once();
    assert_eq!(serial(&desk), successful);
    assert_lifetimes(&desk, &removed, &station, "5 min ago", "3 min ago");
    let returned = mark_record(&desk, "Step: close").unwrap();
    assert_eq!(returned.key, step.key);
    assert_eq!(returned.text, "New · 2 min ago");
}

#[test]
fn a_newer_running_answer_after_reopening_compares_with_the_last_drawn_answer() {
    let script = Script::new();
    let desk = independent_desk(&script, &[INSTANCE]);
    let (removed, station) = remove_then_add(&desk, &script);
    script.step_is("review");
    script.time_is(280);
    desk.follow_once();
    let previous = mark_record(&desk, "Step: review").unwrap();
    script.time_is(340);
    desk.open_project(Path::new(INSTANCE), "tracker18");
    assert!(removal(&desk).is_none());
    script.step_is("close");
    script.time_is(400);
    desk.follow_once();
    let next = mark_record(&desk, "Step: close").unwrap();
    assert_ne!(next.key, previous.key);
    assert_eq!(next.text, "New · just now");
    assert_lifetimes(&desk, &removed, &station, "5 min ago", "3 min ago");
}

fn assert_no_marks(desk: &Desk) {
    fn unmarked(lines: &[Line]) -> bool {
        lines.iter().all(|line| {
            line.mark.is_none() && !line.key.starts_with("changed-gone-") && unmarked(&line.lines)
        })
    }
    let Body::ProjectView {
        state_mark, parts, ..
    } = desk.wait_for_view(None).body
    else {
        panic!("project");
    };
    assert_eq!(state_mark, None);
    assert!(parts.iter().all(|part| unmarked(&part.lines)));
}

#[test]
fn the_same_project_name_on_another_instance_starts_without_marks() {
    let script = Script::new();
    script.walking.store(true, Ordering::SeqCst);
    let desk = independent_desk(&script, &[INSTANCE, "/b"]);
    remove_then_add(&desk, &script);
    script.walking.store(false, Ordering::SeqCst);
    desk.follow_once();
    let Body::ProjectView { state_mark, .. } = desk.wait_for_view(None).body else {
        panic!("project");
    };
    assert!(
        state_mark.is_some(),
        "switch from a genuinely marked header"
    );
    desk.open_project(Path::new("/b"), "tracker18");
    assert_no_marks(&desk);
    desk.follow_once();
    assert_no_marks(&desk);
    desk.open_project(Path::new(INSTANCE), "tracker18");
    assert_no_marks(&desk);
    desk.follow_once();
    assert_no_marks(&desk);
}

fn moment_at(seconds: u64) -> Moment {
    Moment {
        since_start: Duration::from_secs(seconds),
        clock_time: "14:05".into(),
    }
}

/// Puts both newer readings' withdrawal on the open project, as a listing naming neither would,
/// with the latest moment given at `seconds`. The line is not stamped: only a publish stamps it.
fn withdraw_both_readings(session: &mut Session, seconds: u64) {
    let project = session.project.as_mut().expect("a project is open");
    let listed = Offers {
        journey: true,
        change_step: true,
        walk_states: true,
    };
    project.reading_changes = ReadingChanges::baseline(listed, None);
    project.reading_changes.take(Offers {
        change_step: false,
        walk_states: false,
        ..listed
    });
    project.seen_at = Some(moment_at(seconds));
}

/// The words of the change-step withdrawal line in the view now published.
fn withdrawal_words(desk: &Desk) -> String {
    let Body::ProjectView { parts, .. } = desk.wait_for_view(None).body else {
        panic!("expected the project view");
    };
    parts
        .into_iter()
        .flat_map(|part| part.lines)
        .find(|line| line.key == "changed-change-step-withdrawn")
        .expect("the withdrawal line is drawn")
        .text
}

#[test]
fn a_withdrawal_taken_while_a_screen_hides_the_project_view_reads_just_now_in_the_first_view_after()
{
    let script = Script::new();
    let desk = showing_the_project(&script);

    desk.update(|session| {
        session.missing_tools = vec![Tool::Git];
        withdraw_both_readings(session, 500);
    });
    assert!(matches!(
        desk.wait_for_view(None).body,
        Body::MissingTools { .. }
    ));
    desk.update(|session| session.missing_tools = Vec::new());

    assert!(withdrawal_words(&desk).ends_with(" · just now"));
    // The age counts from that first view, not from the moment the withdrawal was taken.
    desk.update(|session| session.project.as_mut().unwrap().seen_at = Some(moment_at(740)));
    assert!(withdrawal_words(&desk).ends_with(" · 4 min ago"));
}

#[test]
fn a_stamped_line_keeps_its_first_shown_moment_across_later_publishes() {
    let script = Script::new();
    let desk = showing_the_project(&script);

    desk.update(|session| withdraw_both_readings(session, 10));
    assert!(withdrawal_words(&desk).ends_with(" · just now"));

    desk.update(|session| session.project.as_mut().unwrap().seen_at = Some(moment_at(190)));
    assert!(withdrawal_words(&desk).ends_with(" · 3 min ago"));
    desk.update(|session| session.project.as_mut().unwrap().seen_at = Some(moment_at(400)));
    assert!(withdrawal_words(&desk).ends_with(" · 6 min ago"));
}

#[test]
fn a_withdrawal_or_return_gives_the_header_its_mark_and_the_return_mark_replaces_the_updated_one() {
    let script = Script::new();
    let desk = with_a_marked_step(&script);
    let key = mark_record(&desk, "Step: review")
        .expect("the step is marked")
        .key;
    let header_mark = || {
        let Body::ProjectView { state_mark, .. } = desk.wait_for_view(None).body else {
            panic!("expected the project view");
        };
        state_mark.expect("the header carries a mark")
    };
    let mut header_keys = Vec::new();

    for (seconds, listed, age, template) in [
        (100, false, "1 min ago", words::HEADER_MARK_WITHDRAWN),
        (200, true, "3 min ago", words::HEADER_MARK_BACK),
    ] {
        script.walk_states_listed.store(listed, Ordering::SeqCst);
        script.time_is(seconds);
        desk.follow_once();
        let mark = mark_record(&desk, "Step: review").expect("the step keeps its mark");
        assert_eq!(mark.key, key, "at {seconds} s");
        assert_eq!(mark.text, format!("New · {age}"), "at {seconds} s");
        let header = header_mark();
        assert_eq!(
            header.text,
            template.replace(words::AGE, "just now"),
            "at {seconds} s"
        );
        header_keys.push(header.key);
        let Body::ProjectView { parts, .. } = desk.wait_for_view(None).body else {
            panic!("expected the project view");
        };
        let found = parts
            .iter()
            .flat_map(|part| part.lines.iter())
            .find(|one| one.key.starts_with("changed-walk-states"));
        assert_eq!(found, None, "the body draws no walks line at {seconds} s");
    }

    assert_ne!(header_keys[0], header_keys[1]);
    assert!(!header_keys.contains(&key));
}

mod header;
mod moves;

/// Request item 5: a step that leaves with nothing taking its place is told by the removal line
/// alone. The role's sentence goes with the last running step, and that rewording is no news.
#[test]
fn the_last_running_step_leaving_gives_the_removal_line_and_no_other_mark() {
    let script = Script::new();
    let desk = showing_the_project(&script);

    script.steps.lock().unwrap().clear();
    script.time_is(20);
    desk.follow_once();

    assert_eq!(mark_on(&desk, words::RUN_TIME_CANNOT_BE_SHOWN), None);
    assert_eq!(mark_on(&desk, "Change in flight: first"), None);
    assert!(removal(&desk).is_some());
}

#[test]
fn a_step_giving_way_publishes_its_done_line_marked_updated_beside_its_done_stone() {
    let script = Script::new();
    let desk = showing_the_project(&script);

    script.step_is("review");
    desk.follow_once();

    let Body::ProjectView { parts, scene, .. } = desk.wait_for_view(None).body else {
        panic!("expected the project view");
    };
    let change = parts
        .iter()
        .find(|part| part.key == PartKey::Stands)
        .and_then(|part| part.lines.iter().find(|line| line.key == "change"))
        .expect("the change in flight is drawn");
    assert_eq!(
        change.mark.as_ref().map(|mark| mark.text.as_str()),
        Some("plan done, review running · just now"),
        "the word beside the change's name says which steps turned"
    );
    let steps: Vec<(&str, &str, Option<&str>, Option<&str>)> = change
        .lines
        .iter()
        .filter(|line| line.key.starts_with("step-"))
        .map(|line| {
            (
                line.key.as_str(),
                line.text.as_str(),
                line.state.as_ref().map(|state| state.text.as_str()),
                line.mark.as_ref().map(|mark| mark.text.as_str()),
            )
        })
        .collect();
    assert_eq!(
        steps,
        [
            (
                "step-0",
                "Step: plan",
                Some(words::STEP_DONE),
                Some("Updated · just now")
            ),
            (
                "step-1",
                "Step: review",
                Some(words::STEP_RUNNING),
                Some("New · just now")
            ),
        ]
    );
    let stones: Vec<(&str, &str, bool, bool)> = scene
        .objects
        .iter()
        .filter(|object| object.kind == crate::domain::SceneKind::Stone)
        .map(|object| {
            (
                object.key.as_str(),
                object.name.as_str(),
                object.done,
                object.running,
            )
        })
        .collect();
    assert_eq!(
        stones,
        [
            ("stone-0", "plan", true, false),
            ("stone-1", "review", false, true)
        ]
    );
}
