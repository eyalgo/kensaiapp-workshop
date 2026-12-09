import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import type { Desk, ScriptedServer } from "./test-build";

/** The one project every journey run opens. */
export const PROJECT = "tracker18";

/** The three readings of an open project, at a size: how many stations the trail has walked. */
export function readings(instance: string, trail: number, change: string) {
  const state = (name: string) => join(instance, "system", "logs", name);
  return {
    read_journey: {
      journey: join(instance, "system", "projects", PROJECT, "journey"),
      seed_picked: true,
      seed_path: join(instance, "system", "projects", PROJECT, "journey", "nemawashi", "seed.md"),
      stations: [
        { name: "Route cut", ticked: true, path: join(instance, "s1.md") },
        { name: "Walk it", ticked: false, path: join(instance, "s2.md") },
      ],
      trail: Array.from({ length: trail }, (_, index) => ({
        name: `Station ${index + 1}`,
        path: join(instance, "trail", `${index + 1}.md`),
      })),
      open_stations: [{ name: "Walk it", path: join(instance, "s2.md"), reached_when: null }],
    },
    read_change_step: {
      state_file: state("chain-change-state.json"),
      status: "running",
      change,
      steps: [{ step: "plan", run: "run-1" }],
    },
    read_walk_states: {
      walks: [
        {
          kind: "walk",
          state_file: state("chain-walk-state.json"),
          case: "running",
          end: null,
          reason: null,
          steps: [{ step: "go", run: "run-2", move: null }],
        },
      ],
      latest_report: null,
      next_moves: [],
    },
  };
}

/** The seeds nobody picked, on the instance's disk; no reading carries them. */
function unpickedSeeds(instance: string, count: number): void {
  const folder = join(instance, "system", "projects", PROJECT, "journey", "nemawashi", "unpicked");
  mkdirSync(folder, { recursive: true });
  for (let seed = 1; seed <= count; seed += 1) {
    writeFileSync(join(folder, `seed-${seed}.md`), `# An unpicked seed ${seed}\n`);
  }
}

/** A Mac with one instance whose core starts the scripted server, answering at this size. */
export function macWithProject(desk: Desk, trail: number, seeds = 0, name = "alpha") {
  desk.putTools();
  const instance = desk.instance(name, { core: true });
  unpickedSeeds(instance, seeds);
  const server: ScriptedServer = desk.scriptedServer(instance);
  for (const [tool, answer] of Object.entries(readings(instance, trail, "2026-12-09_first"))) {
    server.answer(tool, answer);
  }
  desk.answerChooserWith(instance);
  return { instance, server };
}

