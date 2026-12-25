import type { Page } from "@playwright/test";
import { execFileSync } from "node:child_process";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { PROJECT, macWithProject, readings } from "./support/project-mac";
import { READING_TOOLS, expect, test, type Desk } from "./support/test-build";

const CANNOT_BE_SHOWN = "Which stations are open and which seed is picked can't be shown yet.";

/**
 * Opens a project whose change waits on `plan` and `review`, and whose picked seed has walked
 * "Route cut", has "Walk it" open and has "Harbour gate" ahead.
 */
async function openTheProject(
  desk: Desk,
  page: Page,
  options: { pointer?: boolean; keepViewport?: boolean; openingOnly?: boolean } = {},
) {
  const { instance, server } = macWithProject(desk, 14);
  const { read_journey, read_change_step } = readings(instance, 14, "2026-12-09_first");
  server.answer("read_journey", {
    ...read_journey,
    stations: [
      ...read_journey.stations,
      { name: "Harbour gate", ticked: false, path: join(instance, "s3.md") },
    ],
  });
  server.answer("read_change_step", {
    ...read_change_step,
    steps: [
      { step: "plan", run: "run-1" },
      { step: "review", run: "run-3" },
    ],
  });
  if (!options.keepViewport) await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto(await desk.start());
  await page.getByRole("button", { name: "Choose an instance folder…" }).click();
  await page.getByLabel("Project name").fill(PROJECT);
  await expect(page.getByRole("button", { name: "Open the project" })).toBeVisible();
  if (options.pointer) await page.getByRole("button", { name: "Open the project" }).click();
  else await page.getByLabel("Project name").press("Enter");
  if (options.openingOnly) return { server };
  // The readings land one by one: wait for the journey's, then for the change's.
  await expect(page.locator('[data-part="stands"]')).toContainText("Walk it");
  await expect(page.locator(".project-view")).toContainText("Change in flight: 2026-12-09_first");
  return { server };
}

/** Each stone, gate and post drawn, in the document's order, with where its bottom edge is. */
function objectsOnTheWater(page: Page) {
  const standing =
    "[data-scene] [data-scene-for]:not([data-scene-mark]):not([data-scene-object='plate'])";
  return page.locator(standing).evaluateAll((elements) =>
    elements.map((element) => ({
      kind: element.getAttribute("data-scene-object"),
      name: element.getAttribute("data-scene-for"),
      bottom: element.getBoundingClientRect().bottom,
    })),
  );
}

/** The kinds of every object of the scene that is drawn, the marks on its objects left out. */
function kindsDrawn(page: Page) {
  return page
    .locator("[data-scene] [data-scene-object]:not([data-scene-mark])")
    .evaluateAll((elements) =>
      elements
        .filter((element) => element.checkVisibility())
        .map((element) => element.getAttribute("data-scene-object")),
    );
}

test("the_scene_draws_the_change_in_flight_from_near_to_far", async ({ desk, page }) => {
  await openTheProject(desk, page);

  const objects = await objectsOnTheWater(page);
  expect(objects.map(({ kind, name }) => [kind, name])).toEqual([
    ["stone", "plan"],
    ["stone", "review"],
    ["gate", "Walk it"],
    ["post", "Harbour gate"],
  ]);
  // Near to far: each bottom edge is higher on the screen than the one before it.
  const bottoms = objects.map(({ bottom }) => bottom);
  expect(bottoms).toEqual([...bottoms].sort((a, b) => b - a));
  expect(new Set(bottoms).size).toBe(bottoms.length);
  expect(await kindsDrawn(page)).toEqual([
    "sky",
    "rays",
    "ring",
    "sun",
    "water",
    "horizon",
    "stone",
    "stone",
    "gate",
    "plate",
    "post",
  ]);
});

test("with_read_journey_withdrawn_the_scene_is_water_sky_and_horizon_only", async ({
  desk,
  page,
}) => {
  const { server } = await openTheProject(desk, page);
  const stands = page.locator('[data-part="stands"]');

  server.offer(READING_TOOLS.filter((tool) => tool !== "read_journey"));

  await expect(stands).toContainText(CANNOT_BE_SHOWN);
  expect(await kindsDrawn(page)).toEqual(["sky", "water", "horizon"]);

  server.offer(READING_TOOLS);

  await expect(stands).toContainText("Walk it");
  await expect(stands).not.toContainText(CANNOT_BE_SHOWN);
  expect((await objectsOnTheWater(page)).map(({ name }) => name)).toEqual([
    "plan",
    "review",
    "Walk it",
    "Harbour gate",
  ]);
});

test("the_scene_is_hidden_unfocusable_and_never_a_tab_stop", async ({ desk, page }) => {
  await openTheProject(desk, page);
  const scene = page.locator("[data-scene]");

  await expect(scene).toHaveAttribute("aria-hidden", "true");
  const focused = await scene.evaluate((root) =>
    [root, ...root.querySelectorAll<HTMLElement>("*")].filter((element) => {
      (element as HTMLElement).focus();
      return document.activeElement === element;
    }),
  );
  expect(focused).toHaveLength(0);

  // Twice round every control of the view.
  const controls = await page.locator("button:visible, input:visible, a[href]:visible").count();
  expect(controls).toBeGreaterThan(0);
  for (let step = 0; step < controls * 2; step += 1) {
    await page.keyboard.press("Tab");
    expect(await page.evaluate(() => document.activeElement?.closest("[data-scene]"))).toBeNull();
  }
});

test("the_parts_stand_in_two_columns_turned_toward_the_centre_with_the_trail_band_below", async ({
  desk,
  page,
}) => {
  await openTheProject(desk, page);

  const parts = await page.locator("[data-part]").evaluateAll((elements) =>
    elements.map((element) => {
      const box = element.getBoundingClientRect();
      const { transform } = getComputedStyle(element);
      const turn = new DOMMatrix(transform === "none" ? undefined : transform);
      return {
        key: element.getAttribute("data-part") ?? "",
        left: box.left,
        right: box.right,
        top: box.top,
        bottom: box.bottom,
        // Which way the face points across the window: above zero is to the right.
        faces: turn.m12 * turn.m23 - turn.m13 * turn.m22,
      };
    }),
  );
  const part = (key: string) => {
    const found = parts.find((each) => each.key === key);
    if (found === undefined) throw new Error(`no part ${key}`);
    return found;
  };
  const [waits, running, stands, next, walked] = [
    part("waits"),
    part("running"),
    part("stands"),
    part("next"),
    part("walked"),
  ];

  for (const left of [waits, running, next]) {
    expect(left.right).toBeLessThan(720);
    expect(left.faces).toBeGreaterThan(0.02);
  }
  expect(running.top).toBeGreaterThan(waits.bottom);
  expect(next.top).toBeGreaterThan(running.bottom);
  expect(stands.left).toBeGreaterThan(720);
  expect(Math.abs(stands.faces)).toBeLessThan(0.001);

  expect(Math.abs((walked.left + walked.right) / 2 - 720)).toBeLessThanOrEqual(1);
  expect(walked.top).toBeGreaterThan(450);
  expect(walked.left).toBeGreaterThan(next.right);
  expect(walked.right).toBeLessThan(stands.left);
  expect(Math.abs(walked.faces)).toBeLessThan(0.001);
});

const LEADING = "Nothing waits on you that ka-desk can show.";
const LEAD = ".parts > .part > .lines > .line";

declare global {
  interface Window {
    kaDeskOpeningFrames: {
      text: string;
      tag: string;
      tabIndex: number;
      outline: string;
      offset: string;
      shadow: string;
      opacity: string;
      running: boolean;
    }[];
  }
}

async function observeOpening(page: Page): Promise<void> {
  await page.addInitScript(() => {
    window.kaDeskOpeningFrames = [];
    document.addEventListener("focusin", (event) => {
      const target = event.target;
      if (!(target instanceof HTMLElement) || !target.matches(".parts > .part > .lines > .line"))
        return;
      requestAnimationFrame(() => {
        const style = getComputedStyle(target);
        const panel = target.closest(".part");
        window.kaDeskOpeningFrames.push({
          text: target.querySelector(".line-text")?.textContent ?? "",
          tag: target.tagName,
          tabIndex: target.tabIndex,
          outline: style.outlineWidth,
          offset: style.outlineOffset,
          shadow: style.boxShadow,
          opacity: panel === null ? "" : getComputedStyle(panel).opacity,
          running:
            panel?.getAnimations().some((animation) => animation.playState === "running") ?? false,
        });
      });
    });
  });
}

for (const pointer of [true, false]) {
  test(`the_opening_target_and_keyboard_route_survive_the_built_page_${pointer ? "pointer" : "enter"}`, async ({
    desk,
    page,
  }) => {
    await observeOpening(page);
    const { server } = await openTheProject(desk, page, {
      pointer,
      keepViewport: true,
      openingOnly: true,
    });
    const lead = page.locator(LEAD).first();
    await expect(lead).toBeFocused();
    await expect
      .poll(() => page.evaluate(() => window.kaDeskOpeningFrames.length))
      .toBeGreaterThan(0);
    const frame = await page.evaluate(() => window.kaDeskOpeningFrames[0]);
    expect(frame).toMatchObject({
      text: LEADING,
      tag: "LI",
      tabIndex: -1,
      outline: "3px",
      offset: "2px",
      opacity: "1",
      running: true,
    });
    expect(frame?.shadow).toContain("0px 0px 0px 2px");
    const copies = page.locator(".project-view button");
    const entrances = await page
      .locator(".part")
      .evaluateAll(
        (parts) =>
          parts
            .flatMap((part) => part.getAnimations())
            .filter((animation) => animation.playState === "running").length,
      );
    expect(entrances).toBeGreaterThan(0);
    await page.keyboard.press("Tab");
    await expect(copies.first()).toBeFocused();
    expect(
      await page
        .locator(".part")
        .evaluateAll(
          (parts) =>
            parts
              .flatMap((part) => part.getAnimations())
              .filter((animation) => animation.playState === "running").length,
        ),
    ).toBe(0);
    await page.keyboard.press("Enter");
    await expect(copies.first()).toHaveText("Copied");
    await expect(page.locator(".project-view")).toContainText("Change in flight: 2026-12-09_first");
    const controls = page.locator(".project-view button, .banner button");
    const count = await controls.count();
    for (let index = 1; index < count; index++) {
      await page.keyboard.press("Tab");
      await expect(controls.nth(index)).toBeFocused();
    }
    for (let index = count - 2; index >= 0; index--) {
      await page.keyboard.press("Shift+Tab");
      await expect(controls.nth(index)).toBeFocused();
    }
    for (const project of [PROJECT, "tracker19"]) {
      await page.locator(".header-project-name").click();
      const field = page.getByLabel("Project name");
      await field.fill(project);
      await page.getByRole("button", { name: "Open the project", exact: true }).click();
      await expect(page.locator(".list-layer")).toHaveCount(0);
      await expect(lead).toBeFocused();
      await expect(page).toHaveTitle(`${project} — Walk running`);
    }
    server.set({ refusals: { nope: "No such project: nope." } });
    const opener = page.locator(".header-project-name");
    await opener.click();
    const field = page.getByLabel("Project name");
    await field.fill("nope");
    await field.press("Enter");
    await expect(page.locator(".field-refusal")).toContainText("nope");
    await expect(field).toHaveValue("nope");
    await expect(field).toBeFocused();
    await page.keyboard.press("Escape");
    await expect(opener).toBeFocused();
    const pause = page.getByRole("button", { name: "Pause motion" });
    await pause.focus();
    await page.keyboard.press(" ");
    await expect(pause).toHaveAttribute("aria-pressed", "true");
  });
}

test("the_leading_ring_stays_reachable_at_each_reading_size", async ({ desk, page }) => {
  await openTheProject(desk, page, { keepViewport: true });
  const initial = page.viewportSize();
  if (initial === null) throw new Error("no initial viewport");
  for (const size of [
    { ...initial, text: "100%" },
    { width: 320, height: initial.height, text: "100%" },
    { ...initial, text: "200%" },
  ]) {
    await page.setViewportSize({ width: size.width, height: size.height });
    await page.evaluate((text) => {
      document.documentElement.style.fontSize = text;
    }, size.text);
    await page.locator(".header-project-name").click();
    await page.getByLabel("Project name").fill(PROJECT);
    await page.getByLabel("Project name").press("Enter");
    const lead = page.locator(LEAD).first();
    await expect(lead).toBeFocused();
    const geometry = await lead.evaluate((node) => {
      const rect = node.getBoundingClientRect();
      const panel = node.closest(".part");
      const style = getComputedStyle(node);
      return {
        left: rect.left,
        right: rect.right,
        top: rect.top,
        bottom: rect.bottom,
        width: innerWidth,
        height: innerHeight,
        outline: style.outlineWidth,
        offset: style.outlineOffset,
        clip: panel === null ? "" : getComputedStyle(panel).overflow,
      };
    });
    expect(geometry.outline).toBe("3px");
    expect(geometry.offset).toBe("2px");
    expect(geometry.left - 5).toBeGreaterThanOrEqual(0);
    expect(geometry.right + 5).toBeLessThanOrEqual(geometry.width);
    expect(geometry.top - 5).toBeGreaterThanOrEqual(0);
    expect(geometry.bottom + 5).toBeLessThanOrEqual(geometry.height);
    expect(geometry.clip).toBe("visible");
    await page.keyboard.press("Tab");
    await expect(page.locator(".project-view button").first()).toBeFocused();
    await page.keyboard.press("Shift+Tab");
    expect(
      await page.evaluate(() => document.activeElement?.closest("[data-scene]") !== null),
    ).toBe(false);
  }
});

for (const stopped of ["pause", "reduced"] as const) {
  test(`stopped_motion_keeps_the_built_page_opening_route_${stopped}`, async ({ desk, page }) => {
    await observeOpening(page);
    if (stopped === "reduced") desk.setReducedMotion(true);
    // Pause before a project opens, using the real header control on the initial screen.
    if (stopped === "pause") {
      macWithProject(desk, 14);
      await page.goto(await desk.start());
      const pause = page.getByRole("button", { name: "Pause motion" });
      await pause.focus();
      await page.keyboard.press(" ");
      await expect(pause).toHaveAttribute("aria-pressed", "true");
      await page.getByRole("button", { name: "Choose an instance folder…" }).click();
      await page.getByLabel("Project name").fill(PROJECT);
      await expect(page.getByRole("button", { name: "Open the project" })).toBeVisible();
      await page.getByLabel("Project name").press("Enter");
    } else await openTheProject(desk, page, { keepViewport: true });
    const lead = page.locator(LEAD).first();
    await expect(lead).toBeFocused();
    await expect
      .poll(() => page.evaluate(() => window.kaDeskOpeningFrames.length))
      .toBeGreaterThan(0);
    expect(await page.evaluate(() => window.kaDeskOpeningFrames[0])).toMatchObject({
      text: LEADING,
      outline: "3px",
      offset: "2px",
      opacity: "1",
      running: false,
    });
    await page.keyboard.press("Tab");
    await expect(page.locator(".project-view button").first()).toBeFocused();
    desk.setReducedMotion(true);
    await expect(
      page.locator(".motion-word").filter({ hasText: "Motion reduced by macOS" }),
    ).toHaveText("Motion reduced by macOS");
    const pause = page.getByRole("button", { name: "Pause motion" });
    await pause.focus();
    if (stopped === "reduced") await page.keyboard.press(" ");
    await page.keyboard.press(" ");
    await expect(pause).toHaveAttribute("aria-pressed", "false");
    await expect(pause).toBeFocused();
    expect(
      await page
        .locator(".part")
        .evaluateAll(
          (parts) =>
            parts
              .flatMap((part) => part.getAnimations())
              .filter((animation) => animation.playState === "running").length,
        ),
    ).toBe(0);
  });
}

test("another_cargo_build_cannot_replace_the_browser_fixture_program", async ({ desk, page }) => {
  await openTheProject(desk, page, { keepViewport: true });
  execFileSync("cargo", ["build", "--locked", "-p", "ka-desk-app"], {
    cwd: fileURLToPath(new URL("../../../", import.meta.url)),
    encoding: "utf8",
    maxBuffer: 256 * 1024 * 1024,
  });
  desk.stop();
  await page.goto(await desk.start());
  await expect(page).toHaveTitle(`${PROJECT} — Walk running`);
  await expect(page.locator(LEAD).first()).toBeFocused();
  await expect(page.locator(".project-view")).toContainText("Walk it");
});
