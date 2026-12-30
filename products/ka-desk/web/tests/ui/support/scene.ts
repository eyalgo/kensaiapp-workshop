/** Reads of the drawn scene that the scene's layer-4 test files share. */

import { expect } from "vitest";
import type { Scene } from "../../../src/bridge";
import { projectViewOf, sceneOf } from "./fixtures";
import { mountRenderer } from "./renderer";

/** The scene of a change in flight: two steps, the open station and a station still ahead. */
export const IN_FLIGHT = sceneOf({
  stones: ["plan", "review"],
  gates: ["Walk it"],
  posts: ["Harbour gate"],
});

/** The project view on screen with the given scene. */
export function drawScene(scene: Scene) {
  const mounted = mountRenderer();
  mounted.renderer.draw(projectViewOf({ scene }));
  return mounted;
}

export function sceneElement(root: HTMLElement): HTMLElement {
  const found = root.querySelectorAll<HTMLElement>("[data-scene]");
  expect(found).toHaveLength(1);
  return found[0] as HTMLElement;
}

/** The degrees the element is turned about each axis, from a `rotateX() rotateY()` transform. */
export function turnOf(element: Element): { x: number; y: number } {
  const matrix = new DOMMatrix(getComputedStyle(element).transform);
  const degrees = 180 / Math.PI;
  return {
    x: Math.atan2(matrix.m23, matrix.m22) * degrees,
    y: Math.atan2(matrix.m31, matrix.m11) * degrees,
  };
}

export function one(root: HTMLElement, kind: string): HTMLElement {
  const found = root.querySelectorAll<HTMLElement>(`[data-scene-object="${kind}"]`);
  expect(found, kind).toHaveLength(1);
  return found[0] as HTMLElement;
}

/** The stones, gates and posts, in page order. */
export function objects(root: HTMLElement): HTMLElement[] {
  const kinds = ["stone", "gate", "post"].map((kind) => `[data-scene-object="${kind}"]`);
  return [...root.querySelectorAll<HTMLElement>(`[data-scene] :is(${kinds.join(",")})`)];
}

/** The words elements of the stones, in page order. */
export function stoneWords(root: HTMLElement): HTMLElement[] {
  return [
    ...root.querySelectorAll<HTMLElement>(
      '[data-scene] [data-scene-object="stone"] > .scene-stone-words',
    ),
  ];
}

export function plane(root: HTMLElement): HTMLElement | null {
  return root.querySelector<HTMLElement>("[data-scene] > .scene-plane");
}

export function plates(root: HTMLElement): HTMLElement[] {
  return [...root.querySelectorAll<HTMLElement>('[data-scene] [data-scene-object="plate"]')];
}

export function marks(root: HTMLElement, mark: "ball" | "lantern"): HTMLElement[] {
  return [...root.querySelectorAll<HTMLElement>(`[data-scene] [data-scene-mark="${mark}"]`)];
}

/** The scene with the named stones marked as running. */
export function running(scene: Scene, ...names: string[]): Scene {
  const objects = scene.objects.map((object) =>
    names.includes(object.name) ? { ...object, running: true } : object,
  );
  return { ...scene, objects };
}

/** The stones, gates and posts' bottom edges, in the order the scene lists them. */
export function bottoms(root: HTMLElement): number[] {
  return objects(root).map((element) => element.getBoundingClientRect().bottom);
}

export function expectStrictlyRising(edges: readonly number[]): void {
  edges.slice(1).forEach((edge, index) => expect(edge).toBeLessThan(edges[index] as number));
}
