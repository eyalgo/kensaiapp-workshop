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

const LEAD = ".parts > .part > .lines > .line";
function stepLine(page: Page, name: string) {
  return page
    .locator(".project-view li.line")
    .filter({ has: page.locator(":scope > .line-text", { hasText: `Step: ${name}` }) });
}

test("live_core_readings_preserve_focus_scroll_and_event_announcements", async ({ desk, page }) => {
  const { instance, server } = macWithProject(desk, 79, 28, "Workshop host");
  await page.setViewportSize({ width: 800, height: 500 });
  await openProject(desk, page);
  const region = await page.locator(".project-status").evaluateHandle((node) => {
    const messages: string[] = [];
    const observer = new MutationObserver(() => {
      const text = node.textContent ?? "";
      if (text !== "") messages.push(text);
    });
    observer.observe(node, { subtree: true, childList: true, characterData: true });
    return { messages, observer };
  });
  for (const kind of ["lead", "copy"]) {
    const target =
      kind === "lead" ? page.locator(LEAD).first() : page.locator(".project-view button").first();
    await target.focus();
    const original = await target.elementHandle();
    await page.evaluate(() => window.scrollTo(0, 100));
    const scroll = await page.evaluate(() => window.scrollY);
    expect(scroll).toBeGreaterThan(0);
    const before = server.calls().length;
    await expect.poll(() => server.calls().length).toBeGreaterThan(before);
    await expect(target).toBeFocused();
    expect(await target.evaluate((node, previous) => node === previous, original)).toBe(true);
    expect(await page.evaluate(() => window.scrollY)).toBe(scroll);
    server.answer("read_change_step", readings(instance, 79, `change-${kind}`).read_change_step);
    await expect(page.locator(".project-view")).toContainText(`Change in flight: change-${kind}`);
    await expect(target).toBeFocused();
    expect(await page.evaluate(() => window.scrollY)).toBe(scroll);
    server.set({ down: true, exit: true });
    await expect(page.locator(".lost")).toContainText('journey server for "Workshop host"');
    await expect(target).toBeFocused();
    expect(await target.evaluate((node, previous) => node === previous, original)).toBe(true);
    expect(await page.evaluate(() => window.scrollY)).toBe(scroll);
    server.set({ down: false, exit: false });
    await expect(page.locator(".reading-again")).toContainText(
      'journey server for "Workshop host" is connected.',
    );
    await expect(target).toBeFocused();
    expect(await page.evaluate(() => window.scrollY)).toBe(scroll);
    await original?.dispose();
  }
  const messages = await region.evaluate(({ messages }) => messages);
  expect(messages.filter((text) => text.includes("can't reach"))).toHaveLength(2);
  expect(messages.filter((text) => text.includes("is connected"))).toHaveLength(2);
  expect(await page.locator(".parts [role=status], .parts [aria-live]").count()).toBe(0);
  await region.evaluate(({ observer }) => observer.disconnect());
  await region.dispose();
  server.set({ refusals: { nope: REFUSAL } });
  await page.locator(".header-instance").click();
  const field = page.getByLabel("Project name");
  await field.fill("nope");
  const refusalEvents = await page.locator(".list-layer .field-status").evaluateHandle((node) => {
    const messages: string[] = [];
    const observer = new MutationObserver(() => messages.push(node.textContent ?? ""));
    observer.observe(node, { subtree: true, childList: true, characterData: true });
    return { messages, observer };
  });
  await field.press("Enter");
  await expect(page.locator(".field-refusal")).toContainText("nope");
  await expect(field).toBeFocused();
  await expect(field).toHaveValue("nope");
  const calls = server.calls().length;
  await expect.poll(() => server.calls().length).toBeGreaterThan(calls + 2);
  expect(
    await refusalEvents.evaluate(({ messages }) =>
      messages.filter((text) => text.includes("No such project: nope.")),
    ),
  ).toHaveLength(1);
  await refusalEvents.evaluate(({ observer }) => observer.disconnect());
  await refusalEvents.dispose();
});

for (const stopped of ["pause", "reduced"]) {
  test(`each_core_difference_keeps_its_own_first_shown_age_${stopped}`, async ({ desk, page }) => {
    const { instance, server } = macWithProject(desk, 14);
    await page.setViewportSize({ width: 800, height: 500 });
    if (stopped === "reduced") desk.setReducedMotion(true);
    await openProject(desk, page);
    if (stopped === "pause") await page.getByRole("button", { name: "Pause motion" }).click();
    const statusEvents = await page.locator(".project-status").evaluateHandle((node) => {
      const messages: string[] = [];
      const observer = new MutationObserver(() => {
        if (node.textContent) messages.push(node.textContent);
      });
      observer.observe(node, { subtree: true, childList: true, characterData: true });
      return { messages, observer };
    });
    const target =
      stopped === "pause"
        ? page.locator(LEAD).first()
        : page.locator(".project-view button").first();
    await target.focus();
    await page.evaluate(() => window.scrollTo(0, 100));
    const scroll = await page.evaluate(() => window.scrollY);
    expect(scroll).toBeGreaterThan(0);
    const changed = readings(instance, 14, "2026-12-09_first").read_change_step;
    const step = (name: string) => ({ step: name, run: name });
    server.answer("read_change_step", { ...changed, steps: [step("plan"), step("review")] });
    const a = stepLine(page, "review").locator(":scope > .line-mark");
    await expect(a).toHaveText(/ · just now$/);
    const originalA = await a.elementHandle();
    const originalItemA = await stepLine(page, "review").elementHandle();
    // Observe the real core clock reaching the threshold, with only the suite hang limit.
    await expect(a).toHaveText(/ · 1 min ago$/, { timeout: 0 });
    server.answer("read_change_step", {
      ...changed,
      steps: [step("plan"), step("review"), step("close")],
    });
    const b = stepLine(page, "close").locator(":scope > .line-mark");
    await expect(b).toHaveText(/ · just now$/);
    await expect(a).toHaveText(/ · 1 min ago$/);
    expect(await a.evaluate((node, previous) => node === previous, originalA)).toBe(true);
    const before = server.calls().length;
    await expect.poll(() => server.calls().length).toBeGreaterThan(before + 2);
    await expect(a).toHaveText(/ · 1 min ago$/);
    await expect(b).toHaveText(/ · just now$/);
    server.answer("read_change_step", {
      ...changed,
      steps: [step("plan"), step("review"), step("close-again")],
    });
    const newerB = stepLine(page, "close-again").locator(":scope > .line-mark");
    await expect(newerB).toHaveText(/ · just now$/);
    await expect(a).toHaveText(/ · 1 min ago$/);
    expect(await statusEvents.evaluate(({ messages }) => messages)).toEqual([]);
    await expect(target).toBeFocused();
    expect(await page.evaluate(() => window.scrollY)).toBe(scroll);
    server.set({ down: true, exit: true });
    await expect(page.locator(".lost")).toBeVisible();
    await expect(target).toBeFocused();
    expect(await page.evaluate(() => window.scrollY)).toBe(scroll);
    await expect(page.locator(".project-view .line-mark")).toHaveCount(0);
    await expect(stepLine(page, "review")).toBeVisible();
    server.set({ down: false, exit: false });
    await expect(page.locator(".reading-again")).toBeVisible();
    await expect(a).toHaveText(/ · 1 min ago$/);
    await expect(newerB).toHaveText(/ · just now$/);
    await expect(target).toBeFocused();
    expect(await page.evaluate(() => window.scrollY)).toBe(scroll);
    expect(
      await stepLine(page, "review").evaluate((node, previous) => node === previous, originalItemA),
    ).toBe(true);
    const announcements = await statusEvents.evaluate(({ messages }) => messages);
    expect(announcements.filter((text) => text.includes("can't reach"))).toHaveLength(1);
    expect(announcements.filter((text) => text.includes("is connected"))).toHaveLength(1);
    await statusEvents.evaluate(({ observer }) => observer.disconnect());
    await statusEvents.dispose();
    await originalItemA?.dispose();
    expect(await a.evaluate((node, previous) => node === previous, originalA)).toBe(true);
    expect(
      await page
        .locator(".project-view")
        .evaluate(
          (root) =>
            root
              .getAnimations({ subtree: true })
              .filter((animation) => animation.playState === "running").length,
        ),
    ).toBe(0);
    await originalA?.dispose();
  });
}
