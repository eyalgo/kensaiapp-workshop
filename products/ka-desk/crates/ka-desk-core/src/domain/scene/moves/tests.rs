use super::with_moves;
use crate::domain::view::{Line, Mark, Part, PartKey, Scene, SceneKind, SceneObject};

fn marked(key: &str, mark: Option<&str>) -> Line {
    Line {
        key: key.into(),
        text: format!("text of {key}"),
        path: None,
        old: None,
        state: None,
        lines: Vec::new(),
        marks_change: false,
        unseen: false,
        mark: mark.map(|key| Mark {
            key: key.into(),
            text: "Updated · just now".into(),
        }),
    }
}

fn nested(mut line: Line, lines: Vec<Line>) -> Line {
    line.lines = lines;
    line
}

fn running(lines: Vec<Line>) -> Vec<Part> {
    vec![Part {
        key: PartKey::Stands,
        heading: "Where the project stands".into(),
        lines,
    }]
}

fn object(kind: SceneKind, key: &str) -> SceneObject {
    SceneObject {
        key: key.into(),
        kind,
        name: key.into(),
        running: kind == SceneKind::Stone,
        done: false,
        moves: None,
        words: None,
    }
}

fn scene(stones: usize) -> Scene {
    let mut objects: Vec<SceneObject> = (0..stones)
        .map(|index| object(SceneKind::Stone, &format!("stone-{index}")))
        .collect();
    objects.push(object(SceneKind::Gate, "gate-0"));
    objects.push(object(SceneKind::Post, "post-0"));
    Scene {
        path: true,
        objects,
    }
}

fn given(keys: &[&str]) -> Vec<String> {
    keys.iter().map(|key| (*key).to_string()).collect()
}

/// What each object of the scene moves by, in the scene's order.
fn moves_of(scene: &Scene) -> Vec<Option<&str>> {
    scene
        .objects
        .iter()
        .map(|object| object.moves.as_deref())
        .collect()
}

/// A change line over the given step lines.
fn change(mark: Option<&str>, steps: Vec<Line>) -> Line {
    nested(marked("change", mark), steps)
}

#[test]
fn a_changed_step_at_position_zero_moves_stone_zero_keyed_by_the_step_lines_new_mark() {
    let parts = running(vec![change(
        None,
        vec![
            marked("step-0", Some("mark-4")),
            marked("step-1", Some("mark-1")),
        ],
    )]);
    let moved = with_moves(scene(2), &parts, &given(&["mark-4"]));
    assert_eq!(moves_of(&moved), [Some("mark-4"), None, None, None]);
}

#[test]
fn a_step_added_moves_only_the_new_stone() {
    let parts = running(vec![change(
        None,
        vec![
            marked("step-0", Some("mark-1")),
            marked("step-1", Some("mark-7")),
        ],
    )]);
    let moved = with_moves(scene(2), &parts, &given(&["mark-7"]));
    assert_eq!(moves_of(&moved), [None, Some("mark-7"), None, None]);
}

#[test]
fn the_change_replaced_moves_every_stone() {
    let parts = running(vec![change(
        Some("mark-9"),
        vec![marked("step-0", None), marked("step-1", None)],
    )]);
    let moved = with_moves(scene(2), &parts, &given(&["mark-9"]));
    assert_eq!(
        moves_of(&moved),
        [Some("mark-9"), Some("mark-9"), None, None]
    );
}

#[test]
fn the_step_word_on_the_change_moves_only_the_stones_whose_steps_changed() {
    let parts = running(vec![change(
        Some("mark-9"),
        vec![marked("step-0", Some("mark-8")), marked("step-1", None)],
    )]);
    let moved = with_moves(scene(2), &parts, &given(&["mark-8", "mark-9"]));
    assert_eq!(
        moves_of(&moved),
        [Some("mark-8"), None, None, None],
        "the change's own mark moves a stone only when no step line holds a new mark"
    );
}

#[test]
fn a_run_name_nested_under_a_step_changing_moves_that_stone() {
    let steps = vec![
        nested(
            marked("step-0", None),
            vec![marked("run", Some("mark-5")), marked("place", None)],
        ),
        nested(marked("step-1", None), vec![marked("run", Some("mark-2"))]),
    ];
    let parts = running(vec![change(None, steps)]);
    let moved = with_moves(scene(2), &parts, &given(&["mark-5"]));
    assert_eq!(moves_of(&moved), [Some("mark-5"), None, None, None]);
}

#[test]
fn standing_marks_alone_move_no_stone() {
    let parts = running(vec![change(
        Some("mark-1"),
        vec![marked("step-0", Some("mark-2"))],
    )]);
    let none_given = with_moves(scene(1), &parts, &[]);
    assert_eq!(moves_of(&none_given), [None, None, None]);
    let others_given = with_moves(scene(1), &parts, &given(&["mark-3"]));
    assert_eq!(moves_of(&others_given), [None, None, None]);
}

#[test]
fn gates_and_posts_never_carry_moves() {
    let parts = running(vec![change(
        Some("mark-9"),
        vec![marked("step-0", Some("mark-10"))],
    )]);
    let moved = with_moves(scene(1), &parts, &given(&["mark-9", "mark-10"]));
    assert_eq!(moves_of(&moved), [Some("mark-10"), None, None]);
    assert_eq!(moved.objects[1].kind, SceneKind::Gate);
    assert_eq!(moved.objects[2].kind, SceneKind::Post);
}

#[test]
fn a_stone_whose_step_line_is_not_drawn_carries_none() {
    let parts = running(vec![change(Some("mark-9"), vec![marked("step-0", None)])]);
    let moved = with_moves(scene(2), &parts, &given(&["mark-9"]));
    assert_eq!(moves_of(&moved), [Some("mark-9"), None, None, None]);
    let no_change_line = with_moves(scene(1), &running(Vec::new()), &given(&["mark-9"]));
    assert_eq!(moves_of(&no_change_line), [None, None, None]);
}

#[test]
fn a_done_stone_whose_line_carries_a_first_given_mark_gets_no_movement_while_a_running_stone_beside_it_does()
 {
    let mut stones = scene(2);
    stones.objects[0].done = true;
    stones.objects[0].running = false;
    let parts = running(vec![change(
        Some("mark-9"),
        vec![
            marked("step-0", Some("mark-4")),
            marked("step-1", Some("mark-5")),
        ],
    )]);

    let moved = with_moves(stones, &parts, &given(&["mark-9", "mark-4", "mark-5"]));

    assert_eq!(moves_of(&moved), [None, Some("mark-5"), None, None]);
}
