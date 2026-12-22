import type { Page } from "@playwright/test";
import { PROJECT, macWithProject, readings } from "./support/project-mac";
import { expect, test, type Desk } from "./support/test-build";

const WITHIN_MS = 2000;
const REFUSAL = "No such project: nope. Names it knows: tracker18.";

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
  const changedLine = page.locator(".project-view li").filter({
    has: page.locator(":scope > .line-text", { hasText: "Change in flight: 2026-12-09_second" }),
  });
  await expect(changedLine.locator(":scope > .line-mark")).toHaveText(/ · just now$/, {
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
  const instanceName = "Workshop host";
  const { server } = macWithProject(desk, 14, 0, instanceName);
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
  await expect(page.locator("[role=status] .lost")).toContainText(
    `can't reach KensaiApp's journey server for "${instanceName}".`,
  );
  await expect(page.locator(".header-old")).toContainText("Old");
  await expect(page).toHaveTitle(`${PROJECT} — Walk running · Old`);

  // It comes back: "Reading again" shows, the lost line and the marks clear.
  const startsBefore = server.starts();
  server.set({ down: false, exit: false });
  await expect(page.locator("[role=status] .reading-again")).toHaveText(
    `Reading again. KensaiApp's journey server for "${instanceName}" is connected.`,
  );
  await expect(page.locator(".lost")).toHaveCount(0);
  await expect(page.locator(".header-old")).toHaveCount(0);
  expect(server.starts()).toBeGreaterThan(startsBefore);
});
