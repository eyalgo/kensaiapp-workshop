/** The pause toggle with macOS's reduced-motion setting. Neither is saved or sent anywhere. */
export type MotionState = { readonly paused: boolean; readonly reduced: boolean };

/** Motion runs exactly while neither the toggle nor macOS stops it. */
export function motionRuns({ paused, reduced }: MotionState): boolean {
  return !paused && !reduced;
}

/** The held state; a listener is called at once, then on each change. */
export type MotionStateHolder = {
  readonly runs: () => boolean;
  readonly togglePaused: () => void;
  readonly setReduced: (reduced: boolean) => void;
  readonly onState: (listener: (state: MotionState) => void) => void;
};

/** The state of one page load: the toggle starts off. */
export function createMotionState(): MotionStateHolder {
  let state: MotionState = { paused: false, reduced: false };
  const listeners: ((state: MotionState) => void)[] = [];
  const change = (next: MotionState) => {
    state = next;
    for (const listener of listeners) listener(state);
  };
  return {
    runs: () => motionRuns(state),
    togglePaused: () => change({ ...state, paused: !state.paused }),
    setReduced: (reduced) => {
      if (reduced !== state.reduced) change({ ...state, reduced });
    },
    onState: (listener) => {
      listeners.push(listener);
      listener(state);
    },
  };
}
