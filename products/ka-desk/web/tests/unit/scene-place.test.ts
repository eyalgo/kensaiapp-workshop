/** Layer 1: where a scene object stands on the water plane, from its kind and position alone. */

import { describe, expect, it } from "vitest";

import type { SceneKind } from "../../src/bridge";
import { placeOf } from "../../src/view/scene-place";

const PLANE_WIDTH = 1400;
const PLANE_DEPTH = 1600;
const KINDS = ["stone", "gate", "post"] as const satisfies readonly SceneKind[];
const REFERENCE_STONES = [
  [500, 1560],
  [560, 1460],
  [610, 1340],
  [670, 1258],
  [740, 1176],
  [800, 1094],
  [820, 1012],
  [780, 930],
  [710, 848],
  [640, 766],
  [600, 684],
  [640, 602],
  [710, 520],
] as const;
const REFERENCE_GATE = [740, 430] as const;
const REFERENCE_POSTS = [
  [670, 330],
  [630, 250],
  [660, 170],
  [710, 90],
] as const;

function positions(count: number): number[] {
  return Array.from({ length: count }, (_, position) => position);
}

function depths(kind: SceneKind, count: number): number[] {
  return positions(count).map((position) => placeOf(kind, position).y);
}

describe("scene place", () => {
  it("the_reference_places_come_back_as_the_reference_fractions", () => {
    REFERENCE_STONES.forEach(([left, top], position) => {
      expect(placeOf("stone", position)).toEqual({ x: left / PLANE_WIDTH, y: top / PLANE_DEPTH });
    });
    expect(placeOf("gate", 0)).toEqual({
      x: REFERENCE_GATE[0] / PLANE_WIDTH,
      y: REFERENCE_GATE[1] / PLANE_DEPTH,
    });
    REFERENCE_POSTS.forEach(([left, top], position) => {
      expect(placeOf("post", position)).toEqual({ x: left / PLANE_WIDTH, y: top / PLANE_DEPTH });
    });
  });

  it("the_same_kind_and_position_give_the_same_place_every_time", () => {
    const first = KINDS.map((kind) => placeOf(kind, 7));
    const other = placeOf("post", 20);
    const again = [...KINDS].reverse().map((kind) => placeOf(kind, 7));

    expect(placeOf("post", 20)).toEqual(other);
    expect(again.reverse()).toEqual(first);
  });

  it("within_a_kind_each_position_stands_strictly_farther_than_the_one_before", () => {
    for (const kind of KINDS) {
      const ys = depths(kind, 60);
      ys.slice(1).forEach((y, index) => {
        expect(y, `${kind} ${index + 1}`).toBeLessThan(ys[index] ?? Number.NEGATIVE_INFINITY);
      });
    }
  });

  it("the_kinds_are_banded_by_depth_with_every_foot_below_the_far_edge", () => {
    const stones = depths("stone", 60);
    const gates = depths("gate", 60);
    const posts = depths("post", 60);

    expect(Math.min(...stones)).toBeGreaterThan(Math.max(...gates));
    expect(Math.min(...gates)).toBeGreaterThan(Math.max(...posts));
    expect(Math.min(...posts)).toBeGreaterThan(0);
  });

  it("the_bands_hold_however_far_a_position_runs", () => {
    const far = 100_000;

    expect(placeOf("stone", far).y).toBeGreaterThan(placeOf("gate", 0).y);
    expect(placeOf("gate", far).y).toBeGreaterThan(placeOf("post", 0).y);
    expect(placeOf("post", far).y).toBeGreaterThan(0);
  });

  it("every_place_lies_strictly_between_the_left_and_right_edges", () => {
    for (const kind of KINDS) {
      for (const position of positions(60)) {
        const { x } = placeOf(kind, position);
        expect(x, `${kind} ${position}`).toBeGreaterThan(0);
        expect(x, `${kind} ${position}`).toBeLessThan(1);
      }
    }
  });

  it("a_second_and_a_third_gate_stand_on_opposite_sides_of_the_first", () => {
    const first = placeOf("gate", 0).x;

    expect(placeOf("gate", 1).x).toBeLessThan(first);
    expect(placeOf("gate", 2).x).toBeGreaterThan(first);
  });
});
