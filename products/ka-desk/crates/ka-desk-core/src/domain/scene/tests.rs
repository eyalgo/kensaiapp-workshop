use std::path::PathBuf;
use std::time::Duration;

use super::scene_of;
use crate::domain::SceneKind;
use crate::domain::project::{Arrival, Held, OpenProject};
use crate::ports::{
    Answer, ChangeStatus, ChangeStep, Generation, Journey, Moment, Offers, OpenStation, SeedState,
    SeedStation, StepRun,
};

fn at(seconds: u64) -> Moment {
    Moment {
        since_start: Duration::from_secs(seconds),
        clock_time: "14:05".into(),
    }
}

fn held<T>(value: T) -> Held<T> {
    Held {
        value: Some(value),
        read_at: Some(at(10)),
        old: false,
        generation: Some(Generation(1)),
        unusable: false,
    }
}

fn everything_offered() -> Offers {
    Offers {
        journey: true,
        change_step: true,
        walk_states: true,
    }
}

fn open(name: &str) -> OpenStation {
    OpenStation {
        name: name.into(),
        path: format!("/p/{name}.md"),
        reached_when: None,
    }
}

fn station(name: &str, ticked: bool) -> SeedStation {
    SeedStation {
        name: name.into(),
        ticked,
        path: format!("/p/{name}.md"),
    }
}

fn journey(open_stations: Vec<OpenStation>, stations: Vec<SeedStation>) -> Journey {
    Journey {
        seed: SeedState::Picked {
            path: None,
            stations,
        },
        trail_entries: 0,
        open_stations,
    }
}

fn change(status: ChangeStatus, steps: &[&str]) -> ChangeStep {
    ChangeStep {
        state_file: "/work/inst/state.json".into(),
        status,
        change: Some("2026-12-09_first".into()),
        steps: steps
            .iter()
            .map(|step| StepRun {
                step: (*step).into(),
                run: "run".into(),
            })
            .collect(),
    }
}

fn walked_journey() -> Journey {
    journey(
        vec![open("Walk it")],
        vec![
            station("Route cut", true),
            station("Walk it", false),
            station("Harbour gate", false),
        ],
    )
}

fn project_with(journey: Journey, change_step: ChangeStep) -> OpenProject {
    let mut project = OpenProject::new(1, PathBuf::from("/work/inst"), "tracker18".into());
    project.journey = held(journey);
    project.change_step = held(change_step);
    project
}

fn in_flight() -> OpenProject {
    project_with(
        walked_journey(),
        change(ChangeStatus::Running, &["plan", "review"]),
    )
}

/// Each object as its kind and name, in the order the scene lists them.
fn drawn(project: &OpenProject, offers: Offers) -> Vec<(SceneKind, String)> {
    scene_of(project, offers)
        .objects
        .into_iter()
        .map(|object| (object.kind, object.name))
        .collect()
}

fn objects(list: &[(SceneKind, &str)]) -> Vec<(SceneKind, String)> {
    list.iter()
        .map(|(kind, name)| (*kind, (*name).to_string()))
        .collect()
}

const STONES_GATE_POST: [(SceneKind, &str); 4] = [
    (SceneKind::Stone, "plan"),
    (SceneKind::Stone, "review"),
    (SceneKind::Gate, "Walk it"),
    (SceneKind::Post, "Harbour gate"),
];

#[test]
fn a_change_in_flight_draws_its_steps_then_the_open_station_then_the_station_ahead() {
    let project = in_flight();
    assert_eq!(
        drawn(&project, everything_offered()),
        objects(&STONES_GATE_POST)
    );
    assert!(scene_of(&project, everything_offered()).path);
}

#[test]
fn with_no_journey_reading_the_scene_is_empty_though_a_change_is_running() {
    let not_offered = (
        in_flight(),
        Offers {
            journey: false,
            ..everything_offered()
        },
    );
    let mut unanswered = in_flight();
    unanswered.journey = Held::default();
    let mut returning = in_flight();
    returning.journey_returning = true;
    let mut unusable = in_flight();
    unusable.journey = Held {
        unusable: true,
        ..Held::default()
    };
    let mut unreachable = in_flight();
    unreachable.journey = Held::default();
    unreachable.lost_since = Some(at(20));

    for (project, offers) in [
        not_offered,
        (unanswered, everything_offered()),
        (returning, everything_offered()),
        (unusable, everything_offered()),
        (unreachable, Offers::default()),
    ] {
        let scene = scene_of(&project, offers);
        assert_eq!(scene.objects, vec![]);
        assert!(!scene.path);
    }
}

#[test]
fn only_a_running_change_draws_stones() {
    let without_stones = objects(&STONES_GATE_POST[2..]);
    for status in [
        ChangeStatus::NoStateFile,
        ChangeStatus::Ended,
        ChangeStatus::NothingPending,
        ChangeStatus::Unreadable,
        ChangeStatus::NotAChangeWalk,
    ] {
        let project = project_with(walked_journey(), change(status, &["plan"]));
        assert_eq!(
            drawn(&project, everything_offered()),
            without_stones,
            "{status:?}"
        );
    }
    let not_offered = Offers {
        change_step: false,
        ..everything_offered()
    };
    assert_eq!(drawn(&in_flight(), not_offered), without_stones);
    let mut never_read = in_flight();
    never_read.change_step = Held::default();
    assert_eq!(drawn(&never_read, everything_offered()), without_stones);
}

#[test]
fn an_open_station_with_no_seed_is_one_gate_on_a_path() {
    let mut journey = walked_journey();
    journey.seed = SeedState::NotPicked;
    let project = project_with(journey, change(ChangeStatus::Ended, &[]));
    assert_eq!(
        drawn(&project, everything_offered()),
        objects(&[(SceneKind::Gate, "Walk it")])
    );
    assert!(scene_of(&project, everything_offered()).path);
}

#[test]
fn a_running_change_with_no_steps_draws_no_stone_and_keeps_the_gate() {
    let project = project_with(walked_journey(), change(ChangeStatus::Running, &[]));
    assert_eq!(
        drawn(&project, everything_offered()),
        objects(&STONES_GATE_POST[2..])
    );
}

#[test]
fn with_no_open_station_there_is_no_gate() {
    let project = project_with(
        journey(vec![], vec![station("Harbour gate", false)]),
        change(ChangeStatus::Ended, &[]),
    );
    assert_eq!(
        drawn(&project, everything_offered()),
        objects(&[(SceneKind::Post, "Harbour gate")])
    );
}

#[test]
fn several_open_stations_are_gates_in_the_servers_order() {
    let project = project_with(
        journey(vec![open("Zulu"), open("Alpha")], vec![]),
        change(ChangeStatus::Ended, &[]),
    );
    assert_eq!(
        drawn(&project, everything_offered()),
        objects(&[(SceneKind::Gate, "Zulu"), (SceneKind::Gate, "Alpha")])
    );
}

#[test]
fn an_open_station_is_only_its_gate_and_a_ticked_one_that_is_not_open_is_not_drawn() {
    let project = project_with(
        journey(
            vec![open("Both")],
            vec![station("Both", true), station("Walked", true)],
        ),
        change(ChangeStatus::Ended, &[]),
    );
    assert_eq!(
        drawn(&project, everything_offered()),
        objects(&[(SceneKind::Gate, "Both")])
    );
}

/// CP-445: the posts keep the server's order, and every post is farther than every gate, even a
/// post whose station the seed lists before the open one.
#[test]
fn posts_keep_the_seeds_order_and_stand_past_every_gate() {
    let project = project_with(
        journey(
            vec![open("Walk it")],
            vec![
                station("Zeta", false),
                station("Walk it", false),
                station("Alpha", false),
            ],
        ),
        change(ChangeStatus::Ended, &[]),
    );
    assert_eq!(
        drawn(&project, everything_offered()),
        objects(&[
            (SceneKind::Gate, "Walk it"),
            (SceneKind::Post, "Zeta"),
            (SceneKind::Post, "Alpha"),
        ])
    );
}

#[test]
fn with_no_seed_or_a_seed_with_no_stations_there_is_no_post() {
    for seed in [
        SeedState::NotPicked,
        SeedState::Picked {
            path: None,
            stations: vec![],
        },
    ] {
        let mut journey = walked_journey();
        journey.seed = seed;
        let project = project_with(journey, change(ChangeStatus::Ended, &[]));
        assert_eq!(
            drawn(&project, everything_offered()),
            objects(&[(SceneKind::Gate, "Walk it")])
        );
    }
}

#[test]
fn a_lost_server_keeps_the_objects_it_held() {
    let mut project = in_flight();
    let before = scene_of(&project, everything_offered());
    project.lost_since = Some(at(20));
    project.journey.old = true;
    project.change_step.old = true;
    assert_eq!(scene_of(&project, Offers::default()), before);

    let mut nothing_held = OpenProject::new(1, PathBuf::from("/work/inst"), "tracker18".into());
    nothing_held.lost_since = Some(at(20));
    let scene = scene_of(&nothing_held, Offers::default());
    assert_eq!(scene.objects, vec![]);
    assert!(!scene.path);
}

#[test]
fn a_station_name_holding_markup_is_kept_as_given() {
    let name = "<img src=x onerror=alert(1)>";
    let project = project_with(
        journey(vec![open(name)], vec![]),
        change(ChangeStatus::Ended, &[]),
    );
    assert_eq!(
        drawn(&project, everything_offered()),
        objects(&[(SceneKind::Gate, name)])
    );
}

#[test]
fn each_object_has_a_key_unique_in_the_scene() {
    let keys: Vec<String> = scene_of(&in_flight(), everything_offered())
        .objects
        .into_iter()
        .map(|object| object.key)
        .collect();
    assert_eq!(keys, ["stone-0", "stone-1", "gate-0", "post-0"]);
}

#[test]
fn two_steps_of_one_name_are_two_stones_with_their_own_keys() {
    let project = project_with(
        journey(vec![], vec![]),
        change(ChangeStatus::Running, &["review", "review"]),
    );
    let keys: Vec<String> = scene_of(&project, everything_offered())
        .objects
        .into_iter()
        .map(|object| object.key)
        .collect();
    assert_eq!(keys, ["stone-0", "stone-0-1"]);
}

/// The names of the objects the scene marks running.
fn marked_running(project: &OpenProject) -> Vec<String> {
    scene_of(project, everything_offered())
        .objects
        .into_iter()
        .filter(|object| object.running)
        .map(|object| object.name)
        .collect()
}

#[test]
fn the_stones_of_a_running_change_are_marked_running() {
    assert_eq!(marked_running(&in_flight()), ["plan", "review"]);
}

#[test]
fn gates_and_posts_are_never_marked_running() {
    for status in [ChangeStatus::Running, ChangeStatus::Ended] {
        let project = project_with(walked_journey(), change(status, &["plan"]));
        let scene = scene_of(&project, everything_offered());
        assert!(
            scene
                .objects
                .iter()
                .filter(|object| object.kind != SceneKind::Stone)
                .all(|object| !object.running),
            "{status:?}"
        );
    }
}

/// A project that took each answer in turn as a running change giving the steps named.
fn fed(answers: &[&[&str]]) -> OpenProject {
    let mut project = OpenProject::new(1, PathBuf::from("/work/inst"), "tracker18".into());
    project.journey = held(walked_journey());
    for (index, steps) in answers.iter().enumerate() {
        let answer = Answer::Read {
            generation: Generation(1),
            value: change(ChangeStatus::Running, steps),
        };
        let arrival = Arrival {
            open_serial: 1,
            core_generation: Generation(1),
        };
        project.apply_change_step(&answer, arrival, &at(10 + index as u64));
    }
    project
}

/// Each stone as its key, then whether it is done and whether it is running.
fn stones(project: &OpenProject, offers: Offers) -> Vec<(String, bool, bool)> {
    scene_of(project, offers)
        .objects
        .into_iter()
        .filter(|object| object.kind == SceneKind::Stone)
        .map(|object| (object.key, object.done, object.running))
        .collect()
}

fn stone(key: &str, done: bool, running: bool) -> (String, bool, bool) {
    (key.to_string(), done, running)
}

#[test]
fn an_open_project_fed_plan_then_review_draws_a_done_stone_then_a_running_stone() {
    let project = fed(&[&["plan"], &["review"]]);
    assert_eq!(
        stones(&project, everything_offered()),
        [stone("stone-0", true, false), stone("stone-1", false, true)]
    );
    assert_eq!(
        drawn(&project, everything_offered()),
        objects(&STONES_GATE_POST)
    );
}

#[test]
fn the_done_stone_is_still_drawn_while_the_server_is_lost() {
    let mut project = fed(&[&["plan"], &["review"]]);
    let before = scene_of(&project, everything_offered());
    project.lost_since = Some(at(20));
    project.journey.old = true;
    project.change_step.old = true;
    let after = scene_of(&project, Offers::default());
    assert_eq!(after, before);
    assert!(after.objects.iter().any(|object| object.done));
}

#[test]
fn no_kept_stone_is_drawn_for_a_nameless_held_answer_an_ended_one_or_a_reading_not_offered() {
    let mut nameless = fed(&[&["plan"], &["review"]]);
    let mut value = change(ChangeStatus::Running, &["close"]);
    value.change = None;
    nameless.change_step = held(value);
    assert_eq!(
        stones(&nameless, everything_offered()),
        [stone("stone-unnamed-0", false, true)]
    );

    let mut ended = fed(&[&["plan"], &["review"]]);
    ended.change_step = held(change(ChangeStatus::Ended, &[]));
    assert_eq!(stones(&ended, everything_offered()), []);

    let kept = fed(&[&["plan"], &["review"]]);
    let not_offered = Offers {
        change_step: false,
        ..everything_offered()
    };
    assert_eq!(stones(&kept, not_offered), []);
}

#[test]
fn gates_and_posts_are_never_done() {
    let scene = scene_of(&fed(&[&["plan"], &["review"]]), everything_offered());
    assert!(scene.objects.iter().any(|object| object.done));
    assert!(
        scene
            .objects
            .iter()
            .filter(|object| object.kind != SceneKind::Stone)
            .all(|object| !object.done)
    );
}

/// A project that took each answer in turn as a running change whose steps each carry the run
/// given beside them.
fn fed_runs(answers: &[&[(&str, &str)]]) -> OpenProject {
    let mut project = OpenProject::new(1, PathBuf::from("/work/inst"), "tracker18".into());
    project.journey = held(walked_journey());
    for (index, steps) in answers.iter().enumerate() {
        let mut value = change(ChangeStatus::Running, &[]);
        value.steps = steps
            .iter()
            .map(|(step, run)| StepRun {
                step: (*step).into(),
                run: (*run).into(),
            })
            .collect();
        let answer = Answer::Read {
            generation: Generation(1),
            value,
        };
        let arrival = Arrival {
            open_serial: 1,
            core_generation: Generation(1),
        };
        project.apply_change_step(&answer, arrival, &at(10 + index as u64));
    }
    project
}

/// Each stone as its name, then its words.
fn stone_words_of(project: &OpenProject) -> Vec<(String, Option<String>)> {
    scene_of(project, everything_offered())
        .objects
        .into_iter()
        .filter(|object| object.kind == SceneKind::Stone)
        .map(|object| (object.name, object.words))
        .collect()
}

fn named(name: &str, words: &str) -> (String, Option<String>) {
    (name.to_string(), Some(words.to_string()))
}

#[test]
fn each_done_stone_carries_its_steps_plain_words_beside_its_name() {
    let project = fed(&[&["code-integrity"], &["plan"]]);
    assert_eq!(
        stone_words_of(&project),
        [
            named("code-integrity", "Code Integrity"),
            named("plan", "Plan")
        ]
    );
}

#[test]
fn each_running_audit_stone_says_which_audit_and_keeps_its_name() {
    let two = fed_runs(&[&[
        ("audit", "audit-development-design"),
        ("audit", "audit-development-plan"),
    ]]);
    assert_eq!(
        stone_words_of(&two),
        [named("audit", "Design Audit"), named("audit", "Plan Audit")]
    );
    let alone = fed_runs(&[&[("audit", "audit-development-design")]]);
    assert_eq!(stone_words_of(&alone), [named("audit", "Design Audit")]);
}

#[test]
fn a_done_audit_stone_says_audit() {
    let project = fed_runs(&[
        &[("audit", "audit-development-design")],
        &[("merge", "m-1")],
    ]);
    assert_eq!(
        stone_words_of(&project),
        [named("audit", "Audit"), named("merge", "Merge")]
    );
}

#[test]
fn two_running_stones_of_another_step_each_carry_its_words() {
    let project = fed_runs(&[&[("design", "run-a"), ("design", "run-b")]]);
    assert_eq!(
        stone_words_of(&project),
        [named("design", "Design"), named("design", "Design")]
    );
}

#[test]
fn a_gate_and_a_post_carry_no_words() {
    let scene = scene_of(&in_flight(), everything_offered());
    let others: Vec<_> = scene
        .objects
        .iter()
        .filter(|object| object.kind != SceneKind::Stone)
        .collect();
    assert_eq!(others.len(), 2);
    assert!(others.iter().all(|object| object.words.is_none()));
}
