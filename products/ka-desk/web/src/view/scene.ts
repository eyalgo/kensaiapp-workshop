import type { Scene, SceneObject } from "../bridge";
import { arrange, makeElement } from "./element";

/** The scene on screen, which takes each newer view's scene in place. */
export type SceneControl = { element: HTMLElement; update: (scene: Scene) => void };

/** An element of the scene, carrying what kind of object it is. */
function makeObject(doc: Document, kind: string): HTMLElement {
  const element = makeElement(doc, "div", `scene-${kind}`);
  element.dataset["sceneObject"] = kind;
  return element;
}

/**
 * Draws the scene behind the project view: sky, horizon, water, the path when the view says there
 * is one, and the view's objects in the order given, each told its place in that order so the
 * stylesheet can set its depth. It sorts, filters and derives nothing. It shows no word, takes no
 * input and is hidden from assistive technology, because the parts say all it draws.
 */
export function createScene(doc: Document, scene: Scene): SceneControl {
  const element = makeElement(doc, "div", "scene");
  element.dataset["scene"] = "";
  element.setAttribute("aria-hidden", "true");
  element.setAttribute("inert", "");
  const path = makeObject(doc, "path");
  const fixed = [
    makeObject(doc, "sky"),
    makeObject(doc, "horizon"),
    makeObject(doc, "water"),
    path,
  ];
  const kept = new Map<string, HTMLElement>();

  const drawObject = (object: SceneObject, place: number, count: number): HTMLElement => {
    const drawn = kept.get(object.key) ?? makeObject(doc, object.kind);
    // Through `dataset`, so a name holding markup stays an attribute's text.
    drawn.dataset["sceneFor"] = object.name;
    // Through the CSSOM: the content security policy allows no `style` attribute written as text.
    drawn.style.setProperty("--scene-place", String(place));
    drawn.style.setProperty("--scene-count", String(count));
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
    arrange(element, [...fixed, ...objects]);
  };
  update(scene);
  return { element, update };
}
