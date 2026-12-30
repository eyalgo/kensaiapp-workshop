/** Reads of the drawn scene that the scene's layer-4 test files share. */

import { expect } from "vitest";
import type { Scene, SceneObject } from "../../../src/bridge";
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

/** The twelve steps a change walk finishes before its audits, in the chain's order, with their plain words. */
const DONE_STEPS = [
  ["specs", "Specs"],
  ["spec-review", "Spec Review"],
  ["spec-fold", "Spec Fold"],
  ["red-behaviour", "Red Behaviour"],
  ["design", "Design"],
  ["plan", "Plan"],
  ["content", "Content"],
  ["implementation", "Implementation"],
  ["changelog", "Changelog"],
  ["code-integrity", "Code Integrity"],
  ["code-quality", "Code Quality"],
  ["security", "Security"],
] as const;

/** The five audits that run together at the end of the fullest path, with their plain words. */
const RUNNING_AUDITS = [
  "Specs Audit",
  "Design Audit",
  "Plan Audit",
  "Content Audit",
  "Implementation Audit",
] as const;

function stonesOf(
  entries: readonly { name: string; words: string; state: "done" | "running" }[],
): Scene {
  const objects: SceneObject[] = entries.map(({ name, words, state }, index) => ({
    key: `stone-${index}`,
    kind: "stone",
    name,
    words,
    ...(state === "done" ? { done: true } : { running: true }),
  }));
  return { path: true, objects };
}

/** The fullest path a change walk gives: 12 done steps, then the five audits running together (CP-709). */
export const FULLEST_PATH: Scene = stonesOf([
  ...DONE_STEPS.map(([name, words]) => ({ name, words, state: "done" as const })),
  ...RUNNING_AUDITS.map((words) => ({ name: "audit", words, state: "running" as const })),
]);

/** 17 stones of the longest words in turn, all done or all running (CP-709). */
export function longestWordsPath(state: "done" | "running"): Scene {
  const longest = ["Implementation Audit", "Implementation", "Code Integrity"] as const;
  return stonesOf(
    Array.from({ length: 17 }, (_, index) => {
      const words = longest[index % longest.length] as string;
      return { name: words.toLowerCase().replaceAll(" ", "-"), words, state };
    }),
  );
}
