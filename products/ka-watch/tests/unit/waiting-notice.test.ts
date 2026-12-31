import { expect, test } from "vitest";
import type { Session, SessionState } from "../../src/fleet";
import { newlyWaiting } from "../../src/page/waiting-notice";

const session = (pid: number, state: SessionState): Session => ({
  pid,
  name: `session ${pid}`,
  instance: "shop",
  projects: [],
  keepsQueue: false,
  state,
  stateSince: null,
  latest: null,
});
const announced = (before: readonly Session[], now: readonly Session[]) =>
  newlyWaiting(before, now).map(({ pid }) => pid);

test("a session is announced when it starts waiting, and not again while it waits", () => {
  const working = [session(1, "working"), session(2, "waiting")];
  const waiting = [session(1, "waiting"), session(2, "waiting")];
  expect(announced(working, waiting)).toEqual([1]);
  expect(announced(waiting, waiting)).toEqual([]);
});

test("a session that waits a second time is announced a second time", () => {
  expect(announced([session(1, "idle")], [session(1, "waiting")])).toEqual([1]);
  expect(announced([session(1, "waiting")], [session(1, "working")])).toEqual([]);
});

test("a session that comes on call already waiting is announced", () => {
  expect(announced([], [session(3, "waiting")])).toEqual([3]);
});
