/** Layer 4: the turned scene covers every edge of the window, with a still backstop behind it. */

import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { page } from "vitest/browser";
import "../../src/style.css";
import { projectViewOf, sceneOf } from "./support/fixtures";
import { elementIn } from "./support/dom";
import { mountRenderer } from "./support/renderer";
import { sceneElement, turnOf } from "./support/scene";

const SKY = "rgb(220, 229, 251)";
const WATER = "rgb(191, 227, 208)";

type Point = { x: number; y: number };

/** The project view with a scene on screen, motion running, and the scene element. */
function open() {
  const mounted = mountRenderer();
  mounted.renderer.draw(
    projectViewOf({ scene: sceneOf({ gates: ["Walk it"] }) }, { reduced_motion: false }),
  );
  return { ...mounted, scene: sceneElement(mounted.root) };
}

/** Move the pointer and let the turn it starts finish. */
function turnTo(scene: HTMLElement, x: number, y: number): void {
  window.dispatchEvent(new PointerEvent("pointermove", { clientX: x, clientY: y }));
  for (const animation of scene.getAnimations()) animation.finish();
}

/**
 * Where the layer's four layout corners land once the scene's computed transform is applied about
 * its transform origin, as the page paints them. The layer's own box is read unturned, from its offsets.
 */
function projected(scene: HTMLElement, layer: HTMLElement): Point[] {
  const matrix = new DOMMatrix(getComputedStyle(scene).transform);
  const [originX = 0, originY = 0] = getComputedStyle(scene)
    .transformOrigin.split(" ")
    .map(Number.parseFloat);
  const { offsetLeft: left, offsetTop: top, offsetWidth: width, offsetHeight: height } = layer;
  return [
    [left, top],
    [left + width, top],
    [left + width, top + height],
    [left, top + height],
  ].map(([x = 0, y = 0]) => {
    const at = matrix.transformPoint(new DOMPoint(x - originX, y - originY, 0, 1));
    return { x: at.x / at.w + originX, y: at.y / at.w + originY };
  });
}

/** How far inside a convex quad (clockwise on screen) the point lies, the nearest edge's distance. */
function depth(quad: Point[], point: Point): number {
  return Math.min(
    ...quad.map((from, index) => {
      const to = quad[(index + 1) % quad.length];
      if (to === undefined) throw new Error("a quad has four corners");
      const length = Math.hypot(to.x - from.x, to.y - from.y);
      return ((to.x - from.x) * (point.y - from.y) - (to.y - from.y) * (point.x - from.x)) / length;
    }),
  );
}

/** Sample points along the four window edges, the corners included. */
function edgePoints(width: number, height: number): Point[] {
  const steps = 40;
  const along = (span: number) => Array.from({ length: steps + 1 }, (_, i) => (span * i) / steps);
  return [
    ...along(width).flatMap((x) => [
      { x, y: 0 },
      { x, y: height },
    ]),
    ...along(height).flatMap((y) => [
      { x: 0, y },
      { x: width, y },
    ]),
  ];
}

describe.each([
  [1440, 900],
  [320, 700],
])("the scene in a %i by %i window", (width, height) => {
  beforeEach(async () => {
    await page.viewport(width, height);
  });

  afterEach(async () => {
    await page.viewport(414, 896);
    document.body.replaceChildren();
  });

  it.each([
    ["at rest", null],
    ["turned toward the top left", [0, 0]],
    ["turned toward the top right", [1, 0]],
    ["turned toward the bottom left", [0, 1]],
    ["turned toward the bottom right", [1, 1]],
  ] as const)("the_turned_scene_covers_every_edge_of_the_window %s", (_how, corner) => {
    const { scene } = open();
    if (corner !== null) {
      turnTo(scene, corner[0] * window.innerWidth, corner[1] * window.innerHeight);
      // The full 7-degree turn on both axes, so a scene that never turned cannot pass at rest.
      const turned = turnOf(scene);
      expect(Math.abs(turned.x)).toBeCloseTo(7, 1);
      expect(Math.abs(turned.y)).toBeCloseTo(7, 1);
    }
    const quads = [
      projected(scene, elementIn(scene, ".scene-sky")),
      projected(scene, elementIn(scene, ".scene-water")),
    ];
    const uncovered = edgePoints(window.innerWidth, window.innerHeight).filter(
      (point) => Math.max(...quads.map((quad) => depth(quad, point))) < -0.5,
    );
    expect(uncovered).toEqual([]);
  });

  it("behind_the_scene_a_still_backstop_paints_sky_above_the_horizon_and_water_below", () => {
    const { root, scene } = open();
    const back = getComputedStyle(elementIn(root, ".project-view"), "::before");
    expect(back.position).toBe("fixed");
    expect([back.left, back.top]).toEqual(["0px", "0px"]);
    expect(Number.parseFloat(back.width)).toBeCloseTo(window.innerWidth, 0);
    expect(Number.parseFloat(back.height)).toBeCloseTo(window.innerHeight, 0);
    expect(back.transform).toBe("none");
    expect(back.pointerEvents).toBe("none");
    expect(Number(back.zIndex)).toBeLessThan(Number(getComputedStyle(scene).zIndex));
    expect(back.backgroundImage).toContain("linear-gradient");
    expect(back.backgroundImage.indexOf(SKY)).toBeGreaterThanOrEqual(0);
    expect(back.backgroundImage.indexOf(SKY)).toBeLessThan(back.backgroundImage.indexOf(WATER));
    // A hard edge: the sky ends and the water starts at the same 30% line.
    expect(back.backgroundImage.match(/30%/g)).toHaveLength(2);
  });
});
