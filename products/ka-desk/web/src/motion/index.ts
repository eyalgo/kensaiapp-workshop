/** The motion controller: the one place every animation on the page starts. */

import { createAmbient } from "./ambient";
import { createEffects } from "./effects";
import { createEntrance, type EntrancePage } from "./entrance";
import { createMove } from "./move";
import { createRise } from "./rise";
import { createMotionState, motionRuns, type MotionState } from "./state";
import { createTurn, type TurnPage } from "./turn";

export type { MotionState } from "./state";

/** The parts of the window motion listens on. */
export type MotionPage = TurnPage & EntrancePage;

export type Motion = {
  readonly togglePaused: () => void;
  /** macOS's reduced-motion setting as the latest view gives it. */
  readonly setReduced: (reduced: boolean) => void;
  /** The listener is called at once, then on each change. */
  readonly onState: (listener: (state: MotionState) => void) => void;
  /**
   * Called after every draw of the scene. The element given is the one that turns; the recurring
   * motions are the elements inside it marked `data-motion` = `travel`, `swell`, `sweep`, `spin`, `hop` or `swing`.
   */
  readonly attachScene: (scene: HTMLElement) => void;
  /** A screen opened; its panels in reading order. */
  readonly enter: (panels: readonly HTMLElement[]) => void;
  /** A change line appeared in a newer view of the same screen. */
  readonly rise: (line: HTMLElement) => void;
  /** The view gave a stone this movement key; a key already seen on the stone plays nothing. */
  readonly move: (object: HTMLElement, key: string) => void;
};

/** The controller of one page load. The pause toggle starts off. */
export function createMotion(page: MotionPage): Motion {
  const state = createMotionState();
  const effects = createEffects();
  const ambient = createAmbient(effects, state.runs);
  const turn = createTurn(page, effects, state.runs);
  const entrance = createEntrance(page, effects, state.runs);
  const { rise } = createRise(effects, state.runs, entrance.isEntering);
  const { move } = createMove(effects, state.runs);

  let wasRunning = state.runs();
  state.onState((next) => {
    const runs = motionRuns(next);
    if (runs === wasRunning) return;
    wasRunning = runs;
    if (runs) {
      ambient.resume();
    } else {
      effects.cancelAll();
      ambient.halt();
    }
  });

  return {
    togglePaused: state.togglePaused,
    setReduced: state.setReduced,
    onState: state.onState,
    attachScene: (scene) => {
      ambient.attach(scene);
      turn.attach(scene);
    },
    enter: entrance.enter,
    rise,
    move,
  };
}
