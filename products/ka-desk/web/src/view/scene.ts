import type { Scene, SceneObject } from "../bridge";
import type { Motion } from "../motion/index";
import { arrange, makeElement } from "./element";

/** Clouds stand for nothing, so their number is the drawing's own; their places are the stylesheet's. */
const CLOUD_COUNT = 2;

/** Lanterns hang as a pair, one at each side of a gate. */
const LANTERNS_PER_GATE = 2;

type Mark = "lantern" | "ball";

const MARK_MOTION = { lantern: "swing", ball: "hop" } as const satisfies Record<Mark, string>;

/** The scene on screen, which takes each newer view's scene in place. */
export type SceneControl = { element: HTMLElement; update: (scene: Scene) => void };

/** An element of the scene, carrying what kind of object it is. */
function makeObject(doc: Document, kind: string): HTMLElement {
  const element = makeElement(doc, "div", `scene-${kind}`);
  element.dataset["sceneObject"] = kind;
  return element;
}

/** The part of an object that motion moves, inside it, so the object itself keeps its place. */
function makeMoving(doc: Document, className: string, motion: string): HTMLElement {
  const element = makeElement(doc, "div", className);
  element.dataset["motion"] = motion;
  return element;
}

function makeCloud(doc: Document): HTMLElement {
  const cloud = makeObject(doc, "cloud");
  cloud.append(makeMoving(doc, "scene-cloud-shape", "drift"));
  return cloud;
}

function makeWater(doc: Document): HTMLElement {
  const water = makeObject(doc, "water");
  water.append(makeMoving(doc, "scene-water-lines", "travel"));
  return water;
}

function makeMark(doc: Document, mark: Mark): HTMLElement {
  const element = makeObject(doc, "mark");
  element.classList.add(`scene-${mark}`);
  element.dataset["sceneMark"] = mark;
  element.append(makeMoving(doc, `scene-${mark}-shape`, MARK_MOTION[mark]));
  return element;
}

function marksOf(object: SceneObject): readonly Mark[] {
  if (object.kind === "gate") return Array<Mark>(LANTERNS_PER_GATE).fill("lantern");
  return object.running === true ? ["ball"] : [];
}

/** Gives the drawn object the marks the view calls for, keeping the ones already there. */
function drawMarks(doc: Document, drawn: HTMLElement, object: SceneObject): void {
  const wanted = marksOf(object);
  let marks = [...drawn.querySelectorAll<HTMLElement>("[data-scene-mark]")];
  if (marks.length !== wanted.length) {
    for (const mark of marks) mark.remove();
    marks = wanted.map((mark) => makeMark(doc, mark));
    drawn.append(...marks);
  }
  for (const mark of marks) mark.dataset["sceneFor"] = object.name;
}

/**
 * Draws the scene behind the project view: sky, horizon, water, the path when the view says there
 * is one, the view's objects in the order given, each told its place in that order so the
 * stylesheet can set its depth, and the clouds. A gate carries lanterns and a stone the view marks
 * running carries a ball. Everything is drawn still, with what motion may move marked
 * `data-motion`. It sorts, filters and derives nothing. It shows no word, takes no input and is
 * hidden from assistive technology, because the parts say all it draws.
 */
export function createScene(doc: Document, scene: Scene, motion: Motion): SceneControl {
  const element = makeElement(doc, "div", "scene");
  element.dataset["scene"] = "";
  element.dataset["motion"] = "turn";
  element.setAttribute("aria-hidden", "true");
  element.setAttribute("inert", "");
  const path = makeObject(doc, "path");
  const fixed = [makeObject(doc, "sky"), makeObject(doc, "horizon"), makeWater(doc), path];
  // Drawn after the objects, whose places among the scene's children set their side in the CSS.
  const clouds = Array.from({ length: CLOUD_COUNT }, () => makeCloud(doc));
  const kept = new Map<string, HTMLElement>();

  const drawObject = (object: SceneObject, place: number, count: number): HTMLElement => {
    const drawn = kept.get(object.key) ?? makeObject(doc, object.kind);
    // Through `dataset`, so a name holding markup stays an attribute's text.
    drawn.dataset["sceneFor"] = object.name;
    // Through the CSSOM: the content security policy allows no `style` attribute written as text.
    drawn.style.setProperty("--scene-place", String(place));
    drawn.style.setProperty("--scene-count", String(count));
    drawMarks(doc, drawn, object);
    kept.set(object.key, drawn);
    return drawn;
  };

  const update = (next: Scene): void => {
    const present = new Set(next.objects.map((object) => object.key));
    for (const [key, drawn] of kept) {
      if (present.has(key)) continue;
      drawn.remove();
      kept.delete(key);
    }
    path.hidden = !next.path;
    const objects = next.objects.map((object, place) =>
      drawObject(object, place, next.objects.length),
    );
    arrange(element, [...fixed, ...objects, ...clouds]);
    motion.attachScene(element);
  };
  update(scene);
  return { element, update };
}
