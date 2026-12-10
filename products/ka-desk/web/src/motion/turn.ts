/** The scene's turn toward the pointer. The scene element alone turns. */

import type { Effects } from "./effects";
import { TURN } from "./timings";

/** The parts of the window the turn follows the pointer on. */
export type TurnPage = Pick<Window, "addEventListener" | "innerWidth" | "innerHeight" | "document">;

export type Turn = { readonly attach: (scene: HTMLElement) => void };

function turned(x: number, y: number): string {
  return `perspective(${TURN.perspectivePx}px) rotateX(${x}deg) rotateY(${y}deg)`;
}

const UNTURNED = turned(0, 0);

/** The pointer's offset from the middle as a share of half the span, held within -1 to 1. */
function offset(position: number, span: number): number {
  return Math.max(-1, Math.min(1, (position * 2) / span - 1));
}

export function createTurn(page: TurnPage, effects: Effects, runs: () => boolean): Turn {
  let scene: HTMLElement | undefined;
  let turn: Animation | undefined;

  const turnTo = (element: HTMLElement, target: string): Animation => {
    // Read before the cancel, so a turn under way carries on from where it is drawn.
    const drawn = getComputedStyle(element).transform;
    turn?.cancel();
    turn = effects.start(
      element,
      [{ transform: drawn === "none" ? UNTURNED : drawn }, { transform: target }],
      {
        duration: TURN.durationMs,
        easing: "ease-out",
        fill: "forwards",
      },
    );
    return turn;
  };

  page.addEventListener("pointermove", ({ clientX, clientY }) => {
    if (!runs() || scene?.isConnected !== true) return;
    const x = -offset(clientY, page.innerHeight) * TURN.maxDegrees;
    const y = offset(clientX, page.innerWidth) * TURN.maxDegrees;
    turnTo(scene, turned(x, y));
  });

  const rest = () => {
    if (!runs() || scene?.isConnected !== true) return;
    // A scene never turned, or one a stop cancelled the turn of, is already at rest.
    if (turn === undefined || turn.playState === "idle") return;
    const back = turnTo(scene, UNTURNED);
    // The resting scene holds no animation.
    back.addEventListener("finish", () => back.cancel());
  };

  const { document } = page;
  document.documentElement.addEventListener("pointerleave", rest);
  document.documentElement.addEventListener("mouseleave", rest);
  document.addEventListener("mouseleave", rest);
  document.addEventListener("mouseout", (event) => {
    if (event.relatedTarget === null) rest();
  });

  return {
    attach: (element) => {
      scene = element;
    },
  };
}
