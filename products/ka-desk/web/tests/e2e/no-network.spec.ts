import type { Page, Route } from "@playwright/test";
import { expect, test, type Desk } from "./support/test-build";

const TITLES = {
  missingTools: "Missing tools",
  firstUse: "Add a KensaiApp instance",
  coreChoosing: "Choose KensaiApp's folder",
  projectList: "Project list",
} as const;
const FONT_HOSTS = ["fonts.googleapis.com", "fonts.gstatic.com"];
const LOOPBACK_HOSTS = ["127.0.0.1", "localhost", "[::1]"];

/** The commands the page may name (`Command` in the core); a move of KensaiApp is none of them. */
const PAGE_COMMANDS = [
  "read_view",
  "add_instance",
  "choose_instance_core",
  "remove_instance",
  "copy_path",
  "open_kensaiapp_help",
];

/** Words that would tell the owner about the network. */
const NETWORK_WORDS = /network|offline|internet|connection|connect|font|online/i;

type Blocking = "refused" | "unanswered";

/** What the walk of every screen saw and sent. */
interface Walk {
  /** The visible text of the page on each screen. */
  texts: string[];
  /** Each command the page posted to the program, by name. */
  commands: string[];
  /** Every host the page asked for. */
  hosts: Set<string>;
}

/** Blocks both font hosts: each request is refused, or never answered. */
async function blockFontHosts(page: Page, how: Blocking): Promise<void> {
  const handle = (route: Route): Promise<void> =>
    how === "refused" ? route.abort() : new Promise<void>(() => undefined);
  for (const host of FONT_HOSTS) await page.route(`https://${host}/**`, handle);
}

/** Notes what each screen shows, once it has drawn under `title`. */
async function seen(page: Page, walk: Walk, title: string): Promise<void> {
  await expect(page).toHaveTitle(title);
  await expect(page.locator("body")).not.toBeEmpty();
  walk.texts.push(await page.locator("body").innerText());
}

/**
 * Draws every screen of this change on a scratch Mac with both font hosts blocked, and works every
 * control on each: the missing-tools screen, the first-use screen, the core-choosing screen, the
 * project list and the notice of an unreadable setting.
 */
async function walkEveryScreen(desk: Desk, page: Page, how: Blocking): Promise<Walk> {
  const walk: Walk = { texts: [], commands: [], hosts: new Set() };
  page.on("request", (request) => {
    walk.hosts.add(new URL(request.url()).hostname);
    const body = request.postData();
    if (request.method() === "POST" && body !== null) {
      walk.commands.push((JSON.parse(body) as { command: string }).command);
    }
  });
  await blockFontHosts(page, how);
  const instance = desk.instance("omega");
  const core = desk.core(`${desk.scratch}/kensaiapp`);

  // Missing tools: the control checks again and the screen stays, the tools still being missing.
  await page.goto(await desk.start());
  await seen(page, walk, TITLES.missingTools);
  await page.getByRole("button", { name: "Check again" }).click();
  await seen(page, walk, TITLES.missingTools);
  await expect(page.getByRole("button", { name: "Check again" })).toBeVisible();

  // The tools come: checking again moves on to first use, where the folder chooser works.
  desk.putTools();
  await page.getByRole("button", { name: "Check again" }).click();
  await seen(page, walk, TITLES.firstUse);
  desk.answerChooserWith(instance);
  await page.getByRole("button", { name: "Choose an instance folder…" }).click();

  // The folder holds no core: the core-choosing screen, whose chooser works.
  await seen(page, walk, TITLES.coreChoosing);
  desk.answerChooserWith(core);
  await page.getByRole("button", { name: "Choose KensaiApp's folder…" }).click();

  // The project list: copying the path and removing the instance both work.
  await seen(page, walk, TITLES.projectList);
  await page.getByRole("button", { name: /^Copy path/ }).click();
  await expect(page.locator(".instance-row .copy-control")).toHaveText("Copied");
  await page.locator(".removal-open").click();
  await page.locator(".removal-remove").click();
  await seen(page, walk, TITLES.firstUse);

  // A damaged setting: the notice leads the screen, and its control closes it.
  desk.stop();
  desk.writeSettings("this is not json");
  await page.goto(await desk.start());
  await seen(page, walk, TITLES.firstUse);
  await expect(page.locator(".notice")).toBeVisible();
  await page.getByRole("button", { name: "Close notice" }).click();
  await expect(page.locator(".notice")).toHaveCount(0);
  return walk;
}

test("with_the_font_hosts_refusing_every_screen_draws_in_a_computer_typeface_and_every_control_works", async ({
  desk,
  page,
}) => {
  const walk = await walkEveryScreen(desk, page, "refused");

  // Every screen drew (the walk asserted each title), in a typeface the computer holds: no font
  // from the hosts ever loaded, so the page's text fell to the stack's last, local, typeface.
  expect(walk.texts.length).toBeGreaterThanOrEqual(7);
  const fonts = await page.evaluate(async () => {
    await document.fonts.ready;
    return [...document.fonts].filter((face) => face.status === "loaded").length;
  });
  expect(fonts).toBe(0);
});

test("with_the_font_hosts_unanswered_the_same_holds", async ({ desk, page }) => {
  const walk = await walkEveryScreen(desk, page, "unanswered");

  expect(walk.texts.length).toBeGreaterThanOrEqual(7);
  // The first draw never waited on the hosts: the page is drawn while their request is still open.
  await expect(page.locator('link[href*="fonts.googleapis.com"]')).toHaveCount(1);
});

test("no_network_notice_is_ever_shown", async ({ desk, page }) => {
  const walk = await walkEveryScreen(desk, page, "refused");

  for (const text of walk.texts) expect(text).not.toMatch(NETWORK_WORDS);
});

test("no_screen_offers_a_move_so_none_is_made", async ({ desk, page }) => {
  const walk = await walkEveryScreen(desk, page, "unanswered");

  // The page named only the commands it has, none of them a move of KensaiApp.
  expect(walk.commands.length).toBeGreaterThan(0);
  for (const command of walk.commands) expect(PAGE_COMMANDS).toContain(command);
  // No tool ran, and nothing was asked of a host that is neither the program nor a font host.
  expect(desk.toolsRun()).toEqual([]);
  for (const host of walk.hosts) expect([...LOOPBACK_HOSTS, ...FONT_HOSTS]).toContain(host);
});
