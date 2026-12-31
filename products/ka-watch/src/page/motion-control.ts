import { make } from "./element";
import type { SceneView } from "./scene";

const SPANS = 2;

/** The button that stills the scene. The computer's own reduced-motion setting stills it first. */
export function createMotionControl(scene: SceneView): HTMLButtonElement {
  const reduced = matchMedia("(prefers-reduced-motion: reduce)");
  const button = make("button", "action");
  button.type = "button";
  let isPaused = false;
  const isStill = () => isPaused || reduced.matches;
  const show = () => {
    document.body.classList.toggle("is-still", isStill());
    button.textContent = isPaused ? "Resume motion" : "Pause motion";
    button.hidden = reduced.matches;
  };
  button.addEventListener("click", () => {
    isPaused = !isPaused;
    show();
  });
  reduced.addEventListener("change", show);
  addEventListener("pointermove", ({ clientX, clientY }) => {
    if (isStill()) return;
    scene.turnToward((clientX * SPANS) / innerWidth - 1, (clientY * SPANS) / innerHeight - 1);
  });
  show();
  return button;
}
