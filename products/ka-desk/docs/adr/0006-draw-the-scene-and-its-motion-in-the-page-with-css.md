# ADR-0006: Draw the scene and its motion as page elements, with CSS and the Web Animations API

**Status:** Accepted
**Date:** 2026-11-24

## Context

The owner wants "the craziest app we can create. moving, depth, visuals" (the brief § *The app is built
to move and to have depth*), and the approved look is the statement of the experience (`fdr.md` PD-7).
That look is a flat scene with depth: a water plane tilted 64 degrees, upright labels, a scene that
turns toward the pointer, and a table of motions (`material/README.md` § *Depth*, § *Motion*). The
screen also has hard rules: every move and answer by keyboard (`fdr.md` R-64, R-65), colour never alone
and 4.5 to 1 contrast (R-62, R-63), one control that stops all motion and the reduced-motion setting
honoured (R-59, R-60), and a change still marked with motion stopped (R-61). The look's reference
screens are HTML and CSS, but they are "pictures of the look, not code to ship" (`material/README.md`).

## Decision

The web surface draws the scene, its depth and its motion as page elements: CSS 3D transforms for the
depth, CSS animations and the Web Animations API for the motion. It uses no WebGL canvas and no 3D
engine. Every animation runs under one motion module, which the pause control and the reduced-motion
setting stop together.

## Alternatives ruled out

- **A WebGL scene, such as three.js** — real 3D and lighting, but the words, the controls and the focus
  order would sit in a layer over a canvas the keyboard and contrast rules cannot see, and the look is
  flat by its own rule 3, "no soft glow, no blur and no colour fade", so the engine's strengths are the
  ones the look refuses.
- **Pre-rendered video or image sequences** — cannot follow the journey's live state.

## Consequences

- The approved look's own techniques carry over, and text stays text, reachable by keyboard and by
  contrast checks.
- Depth is bounded by what CSS 3D can draw in the system web view; a later wish for lit 3D would be a
  new decision.
- Stopping all motion is one switch on one module, testable in the page.
- Undoing this means redrawing the scene.

## Traces to

- `architecture_decisions.md` D-4 (this decision, not stated by any document read).
- `fdr.md` PD-7, R-57 to R-65.
- `docs/proposals/2026-11-19_kensaiapp-management-app/material/README.md` § *The idea in six rules*,
  § *Depth*, § *Motion*.
- The owner confirmed this record (`trail/architecture/cycle-1.md` § 2.6, the owner's answer).

## Binds

QC-4, QC-9, QC-13
