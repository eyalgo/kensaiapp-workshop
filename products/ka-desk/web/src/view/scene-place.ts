import type { SceneKind } from "../bridge";

/**
 * Where an object stands on the water plane, as shares of it: `x` across its width from the left
 * edge, and `y` down its depth from the far edge, so 0 is the far edge and 1 the near edge. A
 * stone's place is its centre; a gate's or a post's is its foot.
 */
export type ScenePlace = { readonly x: number; readonly y: number };

const REFERENCE_WIDTH = 1400;
const REFERENCE_DEPTH = 1600;

/** How slowly a further object closes on its kind's limit: the m-th one has covered m / (m + 12). */
const EASE_SPAN = 12;

/** A further gate stands this share of the width to one side of the first, so plates do not overlap. */
const GATE_SIDE_STEP = 0.2;

const onPlane = ([left, top]: readonly [number, number]): ScenePlace => ({
  x: left / REFERENCE_WIDTH,
  y: top / REFERENCE_DEPTH,
});

/**
 * The places, nearest first, as their left and their top or foot. A gate and a post keep the
 * running reference's. The first 17 stones stand in rows of about three across the plane, each
 * position strictly farther than the one before even inside a row, so a row is a slant, and the
 * rows' columns shift from row to row so that no stone's words, ball or hop stand over another
 * stone's words, which is what a stone's words need to be read whole (CP-707 to CP-709).
 */
const REFERENCE_PLACES: Record<SceneKind, readonly ScenePlace[]> = {
  stone: (
    [
      [769, 1568],
      [1245, 1525],
      [196, 1481],
      [612, 1387],
      [1089, 1331],
      [299, 1239],
      [783, 1182],
      [1260, 1135],
      [140, 1041],
      [607, 1001],
      [1104, 944],
      [293, 853],
      [790, 796],
      [1260, 753],
      [140, 665],
      [459, 520],
      [1094, 480],
    ] as const
  ).map(onPlane),
  gate: ([[740, 430]] as const).map(onPlane),
  post: (
    [
      [670, 330],
      [630, 250],
      [660, 170],
      [710, 90],
    ] as const
  ).map(onPlane),
};

/**
 * Where each kind's further objects head. A stone's depth lies between the last reference stone
 * and the gate, a gate's between the gate and the first post, and a post's just inside the far
 * edge, so the bands keep their order for any count. A gate's `x` is the first gate's, moved to the
 * side its position names, and not a limit it closes on.
 */
const LIMITS: Record<SceneKind, ScenePlace> = {
  stone: { x: 0.529, y: 0.29 },
  gate: { x: 0.529, y: 0.225 },
  post: { x: 0.507, y: 0.015 },
};

const toward = (from: number, to: number, share: number): number => from + (to - from) * share;

function furtherPlace(kind: SceneKind, last: ScenePlace, further: number): ScenePlace {
  const share = further / (further + EASE_SPAN);
  const limit = LIMITS[kind];
  const side = further % 2 === 1 ? -GATE_SIDE_STEP : GATE_SIDE_STEP;
  return {
    x: kind === "gate" ? limit.x + side : toward(last.x, limit.x, share),
    y: toward(last.y, limit.y, share),
  };
}

/**
 * The place of the object at `position` among the view's objects of `kind`, counted from 0. It
 * depends on the two alone, so no object's place changes when another appears or goes. Within a
 * kind each position is strictly farther than the one before, every stone is nearer than every
 * gate and every gate nearer than every post, and every place lies inside the plane.
 */
export function placeOf(kind: SceneKind, position: number): ScenePlace {
  const places = REFERENCE_PLACES[kind];
  const reference = places[position];
  if (reference !== undefined) return reference;
  // `reduce` with no start value gives the last place of a list that is never empty, where
  // `at(-1)` would give `undefined` and need a guard for a case that cannot happen.
  const last = places.reduce((_, place) => place);
  return furtherPlace(kind, last, position - (places.length - 1));
}
