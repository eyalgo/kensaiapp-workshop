import type { Page } from "@playwright/test";
import { join } from "node:path";
import { PROJECT, macWithProject, readings } from "./support/project-mac";
import { READING_TOOLS, expect, test, type Desk } from "./support/test-build";

const CANNOT_BE_SHOWN = "Which stations are open and which seed is picked can't be shown yet.";

/**
 * Opens a project whose change waits on `plan` and `review`, and whose picked seed has walked
 * "Route cut", has "Walk it" open and has "Harbour gate" ahead.
 */
async function openTheProject(desk: Desk, page: Page) {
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
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto(await desk.start());
  await page.getByRole("button", { name: "Choose an instance folder…" }).click();
  await page.getByLabel("Project name").fill(PROJECT);
  await expect(page.getByRole("button", { name: "Open the project" })).toBeVisible();
  await page.getByLabel("Project name").press("Enter");
  // The readings land one by one: wait for the journey's, then for the change's.
  await expect(page.locator('[data-part="stands"]')).toContainText("Walk it");
  await expect(page.locator(".project-view")).toContainText("Change in flight: 2026-12-09_first");
  return { server };
}

/** Each stone, gate and post drawn, in the document's order, with where its bottom edge is. */
function objectsOnTheWater(page: Page) {
  const standing = "[data-scene] [data-scene-for]:not([data-scene-mark])";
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
    "horizon",
    "water",
    "path",
    "stone",
    "stone",
    "gate",
    "post",
    "cloud",
    "cloud",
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
  expect(await kindsDrawn(page)).toEqual(["sky", "horizon", "water", "cloud", "cloud"]);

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
  expect(stands.faces).toBeLessThan(-0.02);

  expect(Math.abs((walked.left + walked.right) / 2 - 720)).toBeLessThanOrEqual(1);
  expect(walked.top).toBeGreaterThan(450);
  expect(walked.left).toBeGreaterThan(next.right);
  expect(walked.right).toBeLessThan(stands.left);
  expect(Math.abs(walked.faces)).toBeLessThan(0.001);
});
