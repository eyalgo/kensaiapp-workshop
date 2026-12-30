import type { Scene, SceneObject } from "../bridge";
import type { Motion } from "../motion/index";
import { arrange, makeElement } from "./element";
import { placeOf } from "./scene-place";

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

function makeWater(doc: Document): HTMLElement {
  const water = makeObject(doc, "water");
  water.append(makeMoving(doc, "scene-water-lines", "travel"));
  return water;
}

/** The sun, its rays or its ring: an object holding the one element that motion turns or swells. */
function makeSky(doc: Document, kind: string, motion: string): HTMLElement {
  const element = makeObject(doc, kind);
  element.append(makeMoving(doc, `scene-${kind}-shape`, motion));
  return element;
}

/** The parts a gate and a post are built of, which the view's record does not vary. */
function makeFurniture(doc: Document, kind: string): HTMLElement[] {
  const part = (className: string) => makeElement(doc, "div", className);
  if (kind === "post") return [part("scene-post-cap")];
  if (kind !== "gate") return [];
  const plate = makeObject(doc, "plate");
  return [
    part("scene-gate-leg"),
    part("scene-gate-leg"),
    part("scene-gate-beam"),
    part("scene-gate-bar"),
    plate,
  ];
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

/** The gate's plate, which shows the gate's name as text and nothing else. */
function drawPlate(drawn: HTMLElement, object: SceneObject): void {
  const plate = drawn.querySelector<HTMLElement>('[data-scene-object="plate"]');
  if (plate === null) return;
  plate.dataset["sceneFor"] = object.name;
  if (plate.textContent !== object.name) plate.textContent = object.name;
}

/**
 * A stone's words, one element inside the stone so the stone's movement and removal carry it. It
 * carries no scene mark, so the readers that list the scene's objects do not count it, and its text
 * goes through `textContent`, so words holding markup stay text. A stone the view gives no words
 * draws none: the page derives no word of its own.
 */
function drawWords(doc: Document, drawn: HTMLElement, object: SceneObject): void {
  let words = drawn.querySelector<HTMLElement>(":scope > .scene-stone-words");
  if (object.kind !== "stone" || object.words === undefined) {
    words?.remove();
    return;
  }
  if (words === null) {
    words = makeElement(doc, "div", "scene-stone-words");
    drawn.append(words);
  }
  if (words.textContent !== object.words) words.textContent = object.words;
}

/** Draws, or redraws in place, the object at `position` among the view's objects of its kind. */
function drawObject(
  doc: Document,
  kept: Map<string, HTMLElement>,
  object: SceneObject,
  position: number,
): HTMLElement {
  const drawn = kept.get(object.key) ?? makeObject(doc, object.kind);
  if (!kept.has(object.key)) drawn.append(...makeFurniture(doc, object.kind));
  // Through `dataset`, so a name holding markup stays an attribute's text.
  drawn.dataset["sceneFor"] = object.name;
  drawn.classList.toggle("scene-stone-running", object.kind === "stone" && object.running === true);
  drawn.classList.toggle("scene-stone-done", object.kind === "stone" && object.done === true);
  // Through the CSSOM: the content security policy allows no `style` attribute written as text.
  const place = placeOf(object.kind, position);
  drawn.style.setProperty("--scene-x", String(place.x));
  drawn.style.setProperty("--scene-y", String(place.y));
  drawPlate(drawn, object);
  drawWords(doc, drawn, object);
  drawMarks(doc, drawn, object);
  kept.set(object.key, drawn);
  return drawn;
}

/** Draws each object of the view in the order given, counting its position among its own kind. */
function drawObjects(
  doc: Document,
  kept: Map<string, HTMLElement>,
  objects: readonly SceneObject[],
): HTMLElement[] {
  const present = new Set(objects.map((object) => object.key));
  for (const [key, drawn] of kept) {
    if (present.has(key)) continue;
    drawn.remove();
    kept.delete(key);
  }
  const seen = new Map<string, number>();
  return objects.map((object) => {
    const position = seen.get(object.kind) ?? 0;
    seen.set(object.kind, position + 1);
    return drawObject(doc, kept, object, position);
  });
}

/** Hands motion each drawn stone whose record the view gives a movement key. */
function handMoves(
  motion: Motion,
  objects: readonly SceneObject[],
  drawn: readonly HTMLElement[],
): void {
  for (const [index, object] of objects.entries()) {
    const element = drawn[index];
    if (element !== undefined && object.kind === "stone" && object.moves !== undefined) {
      motion.move(element, object.moves);
    }
  }
}

/**
 * Draws the scene behind the project view, back to front: sky; while the view holds an object, the
 * sun's rays, its ring and the sun; water; the horizon; and then, in one tilted water plane, the
 * view's objects in the order given. Each object is placed by its kind and its position among the
 * objects of that kind alone, so one coming or going moves no other. A gate carries lanterns and
 * one plate with its name, a post its cap, and a stone its words and, where the view marks it
 * running, a ball; a stone the view marks done takes the done look and no ball. Everything is
 * drawn still, with what motion may move marked `data-motion`. It sorts, filters and derives
 * nothing, shows no word but each gate's name on its plate and each stone's words on its stone,
 * takes no input and is hidden from assistive
 * technology, because the parts say all it draws. A newer view's stone that the core gives a
 * movement key is handed to motion once the objects are in the page, and the first drawing hands
 * none; the scene starts no animation itself.
 */
export function createScene(doc: Document, scene: Scene, motion: Motion): SceneControl {
  const element = makeElement(doc, "div", "scene");
  element.dataset["scene"] = "";
  element.dataset["motion"] = "turn";
  element.setAttribute("aria-hidden", "true");
  element.setAttribute("inert", "");
  const sky = makeObject(doc, "sky");
  const sunGroup = [
    makeSky(doc, "rays", "sweep"),
    makeSky(doc, "ring", "spin"),
    makeSky(doc, "sun", "swell"),
  ];
  const behind = [makeWater(doc), makeObject(doc, "horizon")];
  const plane = makeElement(doc, "div", "scene-plane");
  const kept = new Map<string, HTMLElement>();
  let drawnOnce = false;

  const update = (next: Scene): void => {
    const objects = drawObjects(doc, kept, next.objects);
    // `arrange` moves children into place and takes none out, so what the scene no longer draws
    // is removed here.
    const holdsObject = objects.length > 0;
    if (!holdsObject) for (const gone of [...sunGroup, plane]) gone.remove();
    arrange(plane, objects);
    const group = holdsObject ? sunGroup : [];
    arrange(element, [sky, ...group, ...behind, ...(holdsObject ? [plane] : [])]);
    motion.attachScene(element);
    if (drawnOnce) handMoves(motion, next.objects, objects);
    drawnOnce = true;
  };
  update(scene);
  return { element, update };
}
