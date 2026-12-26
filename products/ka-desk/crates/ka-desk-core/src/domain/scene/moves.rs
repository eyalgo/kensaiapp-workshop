//! Which stone of the scene moves: the one whose step's lines were first given a mark in this
//! drawing (CP-570). The core says so in the view, so the page never compares views itself
//! (CP-582).

use crate::domain::view::{Line, Mark, Part, PartKey, Scene, SceneKind, SceneObject};

/// The scene with `moves` set on each stone whose lines carry a mark in `first_given`.
///
/// A stone's lines are *Running now*'s line keyed `change`, its nested line keyed `step-{suffix}` for
/// the stone keyed `stone-{suffix}`, and every line nested under that step line. The value is the key
/// of the first of those marks that is in `first_given`, taking the change line first. A walk's
/// lines are no part of it, and a gate, a post or a done stone never moves (CP-681).
pub(in crate::domain) fn with_moves(
    mut scene: Scene,
    parts: &[Part],
    first_given: &[String],
) -> Scene {
    let Some(change) = change_line(parts) else {
        return scene;
    };
    for object in &mut scene.objects {
        if object.kind == SceneKind::Stone {
            object.moves = moves_of(object, change, first_given);
        }
    }
    scene
}

/// The running change's line, drawn by the `read_change_step` answer.
fn change_line(parts: &[Part]) -> Option<&Line> {
    parts
        .iter()
        .find(|part| part.key == PartKey::Running)?
        .lines
        .iter()
        .find(|line| line.key == "change")
}

fn moves_of(stone: &SceneObject, change: &Line, first_given: &[String]) -> Option<String> {
    if stone.done {
        return None;
    }
    let suffix = stone.key.strip_prefix("stone-")?;
    let step_key = format!("step-{suffix}");
    let step = change.lines.iter().find(|line| line.key == step_key)?;
    given(change.mark.as_ref(), first_given)
        .or_else(|| given_mark(std::slice::from_ref(step), first_given))
        .map(str::to_owned)
}

/// The mark's key, when the mark was given for the first time.
fn given<'a>(mark: Option<&'a Mark>, first_given: &[String]) -> Option<&'a str> {
    mark.map(|mark| mark.key.as_str())
        .filter(|key| first_given.iter().any(|given| given == key))
}

/// The key of the first mark in `lines`, each line before the lines nested under it, that was
/// given for the first time.
fn given_mark<'a>(lines: &'a [Line], first_given: &[String]) -> Option<&'a str> {
    lines.iter().find_map(|line| {
        given(line.mark.as_ref(), first_given).or_else(|| given_mark(&line.lines, first_given))
    })
}

#[cfg(test)]
mod tests;
