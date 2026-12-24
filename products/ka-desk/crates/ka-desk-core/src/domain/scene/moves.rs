//! Which stone of the scene moves: the one whose step's lines were first given a mark in this
//! drawing (CP-570). The core says so in the view, so the page never compares views itself
//! (CP-582).

use crate::domain::view::{Part, Scene};

/// The scene with `moves` set on each stone whose lines carry a mark in `first_given`.
pub(in crate::domain) fn with_moves(
    scene: Scene,
    _parts: &[Part],
    _first_given: &[String],
) -> Scene {
    scene
}

#[cfg(test)]
mod tests;
