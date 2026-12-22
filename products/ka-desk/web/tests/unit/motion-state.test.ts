/** Layer 1: whether motion runs, from the pause toggle with macOS's reduced-motion setting. */

import { describe, expect, it, vi } from "vitest";

import { createMotionState, motionRuns, type MotionState } from "../../src/motion/state";

function heard() {
  const state = createMotionState();
  const listener = vi.fn<(state: MotionState) => void>();
  state.onState(listener);
  return { state, listener, latest: () => listener.mock.calls.at(-1)?.[0] };
}

describe("motion state", () => {
  it("starts_with_the_control_off", () => {
    const { state, latest } = heard();

    expect(latest()).toEqual({ paused: false, reduced: false });
    expect(state.runs()).toBe(true);
  });

  it("runs_only_while_neither_is_on", () => {
    expect(motionRuns({ paused: false, reduced: false })).toBe(true);
    expect(motionRuns({ paused: true, reduced: false })).toBe(false);
    expect(motionRuns({ paused: false, reduced: true })).toBe(false);
    expect(motionRuns({ paused: true, reduced: true })).toBe(false);
  });

  it("toggling_flips_paused_only", () => {
    const { state, latest } = heard();

    state.togglePaused();
    expect(latest()).toEqual({ paused: true, reduced: false });
    state.togglePaused();
    expect(latest()).toEqual({ paused: false, reduced: false });
  });

  it("reduced_on_keeps_motion_stopped_whatever_the_toggle_says", () => {
    const { state, latest } = heard();

    state.setReduced(true);
    expect(state.runs()).toBe(false);
    state.togglePaused();
    expect(state.runs()).toBe(false);
    state.togglePaused();
    expect(state.runs()).toBe(false);
    expect(latest()).toEqual({ paused: false, reduced: true });
  });

  it("a_listener_hears_the_state_at_once_and_on_each_change_only", () => {
    const { state, listener } = heard();
    expect(listener).toHaveBeenCalledTimes(1);

    state.setReduced(false);
    expect(listener).toHaveBeenCalledTimes(1);
    state.setReduced(true);
    state.setReduced(true);
    expect(listener).toHaveBeenCalledTimes(2);
    state.togglePaused();
    expect(listener).toHaveBeenCalledTimes(3);
  });
});
