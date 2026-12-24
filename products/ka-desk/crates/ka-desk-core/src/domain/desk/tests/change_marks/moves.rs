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
    assert_eq!(scene_moves(&desk), [Some(key.clone())]);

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
        Some("Updated · 2 min ago")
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
    assert_eq!(scene_moves(&desk), [Some(key)]);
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
