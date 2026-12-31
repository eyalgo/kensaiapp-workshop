import type { Session, SessionState } from "../fleet";
import { make } from "./element";

const STATE_WORDS: { readonly [State in SessionState]: string } = {
  waiting: "Waiting for you",
  working: "Working",
  background: "Watching a run",
  idle: "Idle",
  unknown: "State not known",
};

const MINUTE = 60_000;
const HOUR = 60 * MINUTE;
const DAY = 24 * HOUR;

export function ageWords(since: number, now: number): string {
  const age = Math.max(0, now - since);
  if (age < MINUTE) return "just now";
  if (age < HOUR) return `${Math.floor(age / MINUTE)} min`;
  if (age < DAY) return `${Math.floor(age / HOUR)} h`;
  return `${Math.floor(age / DAY)} d`;
}

export function stateChip({ state, stateSince }: Session, now: number): HTMLElement {
  const age = stateSince === null ? "" : ` · ${ageWords(stateSince, now)}`;
  const chip = make("span", "chip", `${STATE_WORDS[state]}${age}`);
  chip.dataset["state"] = state;
  return chip;
}
