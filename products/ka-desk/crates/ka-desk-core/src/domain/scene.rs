//! The scene behind the project view, built from the open project's held readings (CP-443 to
//! CP-448). It reads the same status the parts read, so the two cannot disagree. Only what the
//! readings give is drawn: with no journey reading shown there is nothing on the water.

use super::project::OpenProject;
use super::reading_view::{Status, change_status, is_open, journey_status};
use super::view::{Scene, SceneKind, SceneObject};
use crate::ports::{Journey, Offers, SeedState};
use stone_words::stone_words;

/// The scene's objects from near to far: a stone for each kept step the held answer draws, a
/// gate for each open station, then a post for each station still ahead on the picked seed.
pub(super) fn scene_of(project: &OpenProject, offers: Offers) -> Scene {
    let objects = match journey_status(project, offers) {
        Status::Value(journey) => {
            let mut objects = running_stones(project, offers);
            objects.extend(objects_of(SceneKind::Gate, gates(journey)));
            objects.extend(objects_of(SceneKind::Post, posts(journey)));
            objects
        }
        Status::Unread | Status::CannotBeShown | Status::Unreachable => Vec::new(),
    };
    Scene {
        path: !objects.is_empty(),
        objects,
    }
}

/// The stones of the kept steps the held answer draws, nearest first: a running entry is marked
/// running, and a done step is one stone marked done (CP-678 to CP-680).
fn running_stones(project: &OpenProject, offers: Offers) -> Vec<SceneObject> {
    let Status::Value(change) = change_status(project, offers) else {
        return Vec::new();
    };
    let mut stones = Vec::new();
    for step in project.kept_steps.shown(change) {
        for entry in step.entries {
            stones.push(SceneObject {
                key: format!("stone-{}", entry.suffix),
                kind: SceneKind::Stone,
                name: step.name.into(),
                running: !step.done,
                done: step.done,
                moves: None,
                words: Some(stone_words(step.name, entry.run)),
            });
        }
    }
    stones
}

fn gates(journey: &Journey) -> Vec<&str> {
    journey
        .open_stations
        .iter()
        .map(|station| station.name.as_str())
        .collect()
}

/// The stations ahead: an open one is already its gate, and a ticked one is walked.
fn posts(journey: &Journey) -> Vec<&str> {
    let SeedState::Picked { stations, .. } = &journey.seed else {
        return Vec::new();
    };
    stations
        .iter()
        .filter(|station| !station.ticked && !is_open(station, &journey.open_stations))
        .map(|station| station.name.as_str())
        .collect()
}

/// One object per name, keyed by its kind and its place among that kind.
fn objects_of(kind: SceneKind, names: Vec<&str>) -> Vec<SceneObject> {
    let prefix = match kind {
        SceneKind::Stone => "stone",
        SceneKind::Gate => "gate",
        SceneKind::Post => "post",
    };
    names
        .into_iter()
        .enumerate()
        .map(|(index, name)| SceneObject {
            key: format!("{prefix}-{index}"),
            kind,
            name: name.into(),
            running: false,
            done: false,
            moves: None,
            words: None,
        })
        .collect()
}

mod moves;
mod stone_words;

pub(in crate::domain) use moves::with_moves;
pub(in crate::domain) use stone_words::AUDIT_STEP;

#[cfg(test)]
mod tests;
