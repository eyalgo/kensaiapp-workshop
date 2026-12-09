import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import type { Page } from "@playwright/test";
import { expect, test, type Desk, type ScriptedServer } from "./support/test-build";

const PROJECT = "tracker18";
const WITHIN_MS = 2000;
const REFUSAL = "No such project: nope. Names it knows: tracker18.";

/** The three readings of an open project, at a size: how many stations the trail has walked. */
function readings(instance: string, trail: number, change: string) {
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
function macWithProject(desk: Desk, trail: number, seeds = 0) {
  desk.putTools();
  const instance = desk.instance("alpha", { core: true });
  unpickedSeeds(instance, seeds);
  const server: ScriptedServer = desk.scriptedServer(instance);
  for (const [tool, answer] of Object.entries(readings(instance, trail, "2026-12-09_first"))) {
    server.answer(tool, answer);
  }
  desk.answerChooserWith(instance);
  return { instance, server };
}

/** Opens ka-desk, adds the instance, and opens the project from the list. */
async function openProject(desk: Desk, page: Page): Promise<void> {
  await page.goto(await desk.start());
  await page.getByRole("button", { name: "Choose an instance folder…" }).click();
  await expect(page).toHaveTitle("Project list");
  const field = page.getByLabel("Project name");
  await field.fill(PROJECT);
  // The control shows once the core's server has answered (CP-63); Enter before then does nothing.
  await expect(page.getByRole("button", { name: "Open the project" })).toBeVisible();
  await field.press("Enter");
  await expect(page).toHaveTitle(`${PROJECT} — Walk running`);
}

/** The timing test: the server changes its answer at a known moment and the page follows. */
async function showsAChangeWithin(desk: Desk, page: Page, trail: number, seeds: number) {
  const { instance, server } = macWithProject(desk, trail, seeds);
  await openProject(desk, page);
  await expect(page.locator(".project-view")).toContainText("Change in flight: 2026-12-09_first");

  // The layer's field holds a half-typed name and has focus while the page changes under it.
  await page.locator(".header-instance").click();
  const field = page.getByLabel("Project name");
  await field.fill("a half-typed name");
  const changedAt = server.answer(
    "read_change_step",
    readings(instance, trail, "2026-12-09_second").read_change_step,
  );

  await expect(page.locator(".project-view")).toContainText("Change in flight: 2026-12-09_second", {
    timeout: WITHIN_MS,
  });
  expect(Date.now() - changedAt).toBeLessThanOrEqual(WITHIN_MS);
  await expect(field).toHaveValue("a half-typed name");
  await expect(field).toBeFocused();
}

test("a_change_on_disk_shows_within_two_seconds_at_trackers_size", async ({ desk, page }) => {
  await showsAChangeWithin(desk, page, 14, 0);
});

test("a_change_on_disk_shows_within_two_seconds_with_seventy_nine_trail_stations_and_twenty_eight_unpicked_seeds_on_its_disk", async ({
  desk,
  page,
}) => {
  await showsAChangeWithin(desk, page, 79, 28);
  await expect(page.locator(".project-view")).toContainText("79 stations");
});

test("the_golden_path_opens_a_project_shows_a_refusal_loses_the_server_and_recovers", async ({
  desk,
  page,
}) => {
  const { server } = macWithProject(desk, 14);
  server.set({ refusals: { nope: REFUSAL } });
  await openProject(desk, page);
  await expect(page.locator(".project-view")).toContainText("Change in flight: 2026-12-09_first");

  // A refusal shows in the server's own words, and the field keeps what was typed.
  await page.locator(".header-instance").click();
  const field = page.getByLabel("Project name");
  await field.fill("nope");
  await expect(page.getByRole("button", { name: "Open the project" })).toBeVisible();
  await field.press("Enter");
  // The server's own words show exactly, inside the line that says whose they are.
  await expect(page.locator(".field-refusal")).toContainText(REFUSAL);
  await expect(field).toHaveValue("nope");
  await expect(field).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(page.locator(".list-layer")).toHaveCount(0);
  await expect(page).toHaveTitle(`${PROJECT} — Walk running`);

  // The server goes: the lost line shows, and every reading is marked old.
  server.set({ down: true, exit: true });
  await expect(page.locator("[role=status] .lost")).toContainText("can't reach KensaiApp's journey server");
  await expect(page.locator(".header-old")).toContainText("Old");
  await expect(page).toHaveTitle(`${PROJECT} — Walk running · Old`);

  // It comes back: "Reading again" shows, the lost line and the marks clear.
  const startsBefore = server.starts();
  server.set({ down: false, exit: false });
  await expect(page.locator("[role=status] .reading-again")).toHaveText("Reading again");
  await expect(page.locator(".lost")).toHaveCount(0);
  await expect(page.locator(".header-old")).toHaveCount(0);
  expect(server.starts()).toBeGreaterThan(startsBefore);
});
