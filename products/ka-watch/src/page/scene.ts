import type { Session } from "../fleet";
import { make } from "./element";

const MOST_TURN_DEGREES = 7;

/** Where stones stand on the water, as shares of its width and depth, nearest first. */
const STONE_PLACES = [
  [0.42, 0.97],
  [0.64, 0.84],
  [0.36, 0.72],
  [0.62, 0.6],
  [0.38, 0.48],
  [0.66, 0.38],
] as const;
const GATE_PLACE = [0.529, 0.24] as const;

export type SceneView = {
  readonly element: HTMLElement;
  readonly update: (sessions: readonly Session[]) => void;
  readonly turnToward: (x: number, y: number) => void;
};

function place(element: HTMLElement, [x, y]: readonly [number, number]): HTMLElement {
  element.style.setProperty("--scene-x", String(x));
  element.style.setProperty("--scene-y", String(y));
  return element;
}

function makeGate(): HTMLElement {
  const lantern = () => make("div", "scene-mark scene-lantern", make("div", "scene-lantern-shape"));
  const gate = make(
    "div",
    "scene-gate",
    ...["scene-gate-leg", "scene-gate-leg", "scene-gate-beam", "scene-gate-bar"].map((part) =>
      make("div", part),
    ),
    make("div", "scene-plate", "On call"),
    lantern(),
    lantern(),
  );
  return place(gate, GATE_PLACE);
}

function makeStone({ name, state }: Session, position: readonly [number, number]): HTMLElement {
  const stone = make("div", "scene-stone", make("div", "scene-stone-words", name));
  if (state === "waiting") stone.classList.add("scene-stone-waiting");
  if (state === "working" || state === "background") stone.classList.add("scene-stone-running");
  if (state === "working") {
    stone.append(make("div", "scene-mark scene-ball", make("div", "scene-ball-shape")));
  }
  return place(stone, position);
}

/** The landscape, with one stone for each session. The list says all it shows, so it is not read out. */
export function createScene(): SceneView {
  const plane = make("div", "scene-plane");
  const sky = (kind: string) => make("div", `scene-${kind}`, make("div", `scene-${kind}-shape`));
  const turning = make(
    "div",
    "scene-turning",
    make("div", "scene-sky"),
    sky("rays"),
    sky("ring"),
    sky("sun"),
    make("div", "scene-water", make("div", "scene-water-lines")),
    make("div", "scene-horizon"),
    plane,
  );
  const element = make("div", "scene", turning);
  element.setAttribute("aria-hidden", "true");
  let shown = "";

  return {
    element,
    update: (sessions) => {
      const next = JSON.stringify(sessions.map(({ name, state }) => [name, state]));
      if (next === shown) return;
      shown = next;
      const stones = STONE_PLACES.flatMap((position, index) => {
        const session = sessions[index];
        return session ? [makeStone(session, position)] : [];
      });
      plane.replaceChildren(makeGate(), ...stones);
    },
    turnToward: (x, y) => {
      turning.style.setProperty("--turn-x", `${-y * MOST_TURN_DEGREES}deg`);
      turning.style.setProperty("--turn-y", `${x * MOST_TURN_DEGREES}deg`);
    },
  };
}
