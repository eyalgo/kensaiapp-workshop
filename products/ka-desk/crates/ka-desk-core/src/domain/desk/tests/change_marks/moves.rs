//! The stone each published view moves: given once, in the view that first gives a mark to its
//! step's lines, and in no other (CP-570, CP-582).

use super::*;

/// What each object of the published scene moves by, in the scene's order.
fn scene_moves(desk: &Desk) -> Vec<Option<String>> {
    let Body::ProjectView { scene, .. } = desk.wait_for_view(None).body else {
        panic!("expected the project view");
    };
    scene
        .objects
        .into_iter()
        .map(|object| object.moves)
        .collect()
}

fn no_stone_moves(desk: &Desk) -> bool {
    scene_moves(desk).iter().all(Option::is_none)
}

#[test]
fn a_step_change_gives_the_published_stone_moves_and_the_next_view_has_none() {
    let script = Script::new();
    let desk = showing_the_project(&script);
    assert!(no_stone_moves(&desk));

    script.step_is("review");
    script.time_is(20);
    desk.follow_once();
    let key = mark_record(&desk, "Step: review")
        .expect("the step is marked")
        .key;
    assert_eq!(
        scene_moves(&desk),
        [None, Some(key.clone())],
        "plan's done stone does not move, review's stone moves by its mark"
    );

    script.time_is(80);
    desk.follow_once();
    assert_eq!(
        mark_record(&desk, "Step: review")
            .expect("still marked")
            .key,
        key
    );
    assert!(no_stone_moves(&desk), "the movement is given once");
}

#[test]
fn a_mark_that_ages_to_two_minutes_gives_no_moves() {
    let script = Script::new();
    let desk = with_a_marked_step(&script);

    script.time_is(140);
    desk.follow_once();

    assert_eq!(
        mark_on(&desk, "Step: review").as_deref(),
        Some("New · 2 min ago")
    );
    assert!(no_stone_moves(&desk));
}

#[test]
fn the_same_project_named_again_draws_its_marks_with_no_moves() {
    let script = Script::new();
    let desk = with_a_marked_step(&script);

    script.time_is(140);
    open_by_name(&desk);

    assert!(mark_on(&desk, "Step: review").is_some());
    assert!(no_stone_moves(&desk));
}

#[test]
fn the_first_opening_since_start_has_no_mark_and_no_moves() {
    let script = Script::new();
    let desk = showing_the_project(&script);

    assert_eq!(mark_on(&desk, "Step: plan"), None);
    assert!(no_stone_moves(&desk));
}

fn lost_script(script: &Script) -> Mocks {
    let mut mocks = serving(script);
    mocks.logs(Failure::JourneyServerLost {
        core: PathBuf::from("/core"),
        instance: None,
        project: None,
        reading: None,
        cause: LossCause::NoAnswer,
    });
    mocks
}

#[test]
fn lost_while_plan_runs_and_answering_with_review_gives_moves_in_the_first_view_after() {
    let script = Script::new();
    let desk = showing_with(lost_script(&script));

    script.reachable.store(false, Ordering::SeqCst);
    script.time_is(30);
    desk.follow_once();
    assert!(
        no_stone_moves(&desk),
        "nothing moves while the server is lost"
    );

    script.step_is("review");
    script.reachable.store(true, Ordering::SeqCst);
    script.time_is(40);
    desk.follow_once();

    let key = mark_record(&desk, "Step: review").expect("marked").key;
    assert_eq!(
        scene_moves(&desk),
        [None, Some(key)],
        "plan's done stone does not move, review's stone moves by its mark"
    );
}

#[test]
fn lost_and_answering_with_the_same_steps_gives_none() {
    let script = Script::new();
    let desk = showing_with(lost_script(&script));

    script.reachable.store(false, Ordering::SeqCst);
    script.time_is(30);
    desk.follow_once();
    script.reachable.store(true, Ordering::SeqCst);
    script.time_is(40);
    desk.follow_once();

    assert_eq!(mark_on(&desk, "Step: plan"), None);
    assert!(no_stone_moves(&desk));
}

#[test]
fn coming_back_from_another_screen_with_no_new_mark_gives_none() {
    let script = Script::new();
    let desk = with_a_marked_step(&script);

    desk.update(|session| session.missing_tools = vec![Tool::Git]);
    script.time_is(60);
    desk.follow_once();
    desk.update(|session| session.missing_tools = Vec::new());

    assert!(mark_on(&desk, "Step: review").is_some());
    assert!(no_stone_moves(&desk));
}

#[test]
fn a_step_added_after_plan_is_marked_new_and_moves_only_its_own_stone() {
    let script = Script::new();
    let desk = showing_the_project(&script);

    *script.steps.lock().unwrap() = vec!["plan", "review"];
    script.time_is(20);
    desk.follow_once();

    let added = mark_record(&desk, "Step: review").expect("the added step is marked");
    assert_eq!(added.text, "New · just now");
    assert_eq!(mark_on(&desk, "Step: plan"), None);
    assert_eq!(scene_moves(&desk), [None, Some(added.key)]);
}

#[test]
fn the_change_in_flight_replaced_moves_every_stone_by_the_change_lines_mark() {
    let script = Script::new();
    *script.change.lock().unwrap() = "2026-12-09_a";
    *script.steps.lock().unwrap() = vec!["plan", "review"];
    let desk = showing_the_project(&script);
    assert!(no_stone_moves(&desk));

    *script.change.lock().unwrap() = "2026-12-09_b";
    script.time_is(20);
    desk.follow_once();

    let replaced = mark_record(&desk, "Change in flight: 2026-12-09_b")
        .expect("the change line is marked")
        .key;
    assert_eq!(
        scene_moves(&desk),
        [Some(replaced.clone()), Some(replaced)],
        "every stone of the new change moves"
    );
}

#[test]
fn a_running_walks_step_changing_draws_no_line_and_moves_no_stone() {
    let script = Script::new();
    script.walking.store(true, Ordering::SeqCst);
    *script.walk_step.lock().unwrap() = Some("draft");
    let desk = showing_the_project(&script);

    *script.walk_step.lock().unwrap() = Some("review");
    script.time_is(20);
    desk.follow_once();

    let Body::ProjectView { parts, .. } = desk.wait_for_view(None).body else {
        panic!("expected the project view");
    };
    let drawn = format!("{parts:?}");
    assert!(!drawn.contains("walk-0"), "a walk has no line of its own");
    assert!(no_stone_moves(&desk), "a walk's step moves no stone");
}

#[test]
fn lost_with_a_standing_mark_and_answering_with_the_same_steps_draws_it_again_and_moves_nothing() {
    let script = Script::new();
    let desk = showing_with(lost_script(&script));
    script.step_is("review");
    script.time_is(20);
    desk.follow_once();
    let standing = mark_record(&desk, "Step: review").expect("the step is marked");

    script.reachable.store(false, Ordering::SeqCst);
    script.time_is(30);
    desk.follow_once();
    script.reachable.store(true, Ordering::SeqCst);
    script.time_is(140);
    desk.follow_once();

    let again = mark_record(&desk, "Step: review").expect("the mark is drawn again");
    assert_eq!(again.key, standing.key);
    assert_eq!(again.text, "New · 2 min ago");
    assert!(no_stone_moves(&desk));
}
