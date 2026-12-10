import type { Page, Route } from "@playwright/test";
import { PROJECT, macWithProject } from "./support/project-mac";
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

/** Pauses motion and lets it run again, which the control does on every screen. */
async function pauseWorks(page: Page): Promise<void> {
  const pause = page.getByRole("button", { name: "Pause motion" });
  await pause.click();
  await expect(pause).toHaveAttribute("aria-pressed", "true");
  await pause.click();
  await expect(pause).toHaveAttribute("aria-pressed", "false");
}

/** Notes what each screen shows, once it has drawn under `title`. */
async function seen(page: Page, walk: Walk, title: string): Promise<void> {
  await expect(page).toHaveTitle(title);
  await expect(page.locator("body")).not.toBeEmpty();
  walk.texts.push(await page.locator("body").innerText());
  await pauseWorks(page);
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

/** The reading tools a project's journey is read through; a move of KensaiApp is none of them. */
const READING_TOOLS = ["read_journey", "read_change_step", "read_walk_states"];

/**
 * A Mac with two instances, each with a core of its own that starts a scripted journey server, both
 * already listed. Opening ka-desk shows the project list with a field under each instance.
 */
function macWithTwoCores(desk: Desk) {
  const alpha = macWithProject(desk, 14, 0, "alpha");
  const beta = macWithProject(desk, 14, 0, "beta");
  desk.writeSettings(
    JSON.stringify({ instances: [{ folder: alpha.instance }, { folder: beta.instance }] }),
  );
  return { alpha, beta };
}

/** Opens the project from the first row's field, once the control is there to use. */
async function openFromTheList(page: Page): Promise<void> {
  const row = page.locator(".instance-row").first();
  await row.locator(".field-input").fill(PROJECT);
  await expect(row.getByRole("button", { name: /^Open the project/ })).toBeVisible();
  await row.locator(".field-input").press("Enter");
  await expect(page).toHaveTitle(`${PROJECT} — Walk running`);
  await pauseWorks(page);
}

test("a_session_that_opens_a_project_starts_only_the_login_shell_the_tools_check_and_one_scripted_server_per_core", async ({
  desk,
  page,
}) => {
  const { alpha, beta } = macWithTwoCores(desk);
  await page.goto(await desk.start());
  await expect(page).toHaveTitle(TITLES.projectList);
  await openFromTheList(page);
  await expect(page.locator(".project-view")).toContainText("Change in flight");

  // The login shell ran once, no tool ran, and each core's server started once and was only asked
  // to read: no call names a tool that moves KensaiApp, and none names a project that was not opened.
  expect(desk.shellRuns()).toBe(1);
  expect(desk.toolsRun()).toEqual([]);
  expect(alpha.server.starts()).toBe(1);
  expect(beta.server.starts()).toBe(1);
  const calls = [...alpha.server.calls(), ...beta.server.calls()];
  expect(calls.length).toBeGreaterThan(0);
  for (const call of calls) {
    expect(READING_TOOLS).toContain(call.tool);
    expect(call.arguments.project).toBe(PROJECT);
  }
  expect(beta.server.calls()).toEqual([]);
});

test("a_session_that_opens_a_project_makes_no_network_connection_and_writes_only_the_settings_file", async ({
  desk,
  page,
}) => {
  const { alpha } = macWithTwoCores(desk);
  const before = desk.snapshot(alpha.instance);
  const hosts = new Set<string>();
  page.on("request", (request) => hosts.add(new URL(request.url()).hostname));
  await blockFontHosts(page, "refused");
  await page.goto(await desk.start());
  await openFromTheList(page);

  for (const host of hosts) expect([...LOOPBACK_HOSTS, ...FONT_HOSTS]).toContain(host);
  // The home holds the settings file and nothing else, and the file holds exactly the list and the
  // project that was opened last; the instance's own folder is as it was.
  expect(desk.homeFiles()).toEqual([
    "Library/Application Support/app.kensaiapp.ka-desk/settings.json",
  ]);
  expect(Object.keys(JSON.parse(desk.readSettings()) as object).sort()).toEqual([
    "instances",
    "last_open",
  ]);
  expect(JSON.parse(desk.readSettings())).toMatchObject({
    last_open: { instance: alpha.instance, project: PROJECT },
  });
  expect(desk.snapshot(alpha.instance)).toEqual(before);
});

/** The list with its field and the project view, drawn with both font hosts blocked; each control works. */
async function projectScreensWork(desk: Desk, page: Page, how: Blocking): Promise<void> {
  macWithTwoCores(desk);
  await blockFontHosts(page, how);
  await page.goto(await desk.start());
  await expect(page).toHaveTitle(TITLES.projectList);
  await expect(page.locator(".instance-row .field-input").first()).toBeVisible();
  await openFromTheList(page);

  // The project view's control copies a path it shows, the banner's buttons open the list over it,
  // and Escape closes the list again.
  await page.locator(".project-view .copy-control").first().click();
  await expect(page.locator(".project-view .copy-control").first()).toHaveText("Copied");
  await page.locator(".header-project-name").click();
  await expect(page.locator(".list-layer .field-input").first()).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(page.locator(".list-layer")).toHaveCount(0);

  // No face from the hosts ever loaded, so the text fell to the stack's last, local, typeface.
  const fonts = await page.evaluate(async () => {
    await document.fonts.ready;
    return [...document.fonts].filter((face) => face.status === "loaded").length;
  });
  expect(fonts).toBe(0);
  const family = await page
    .locator(".project-view")
    .evaluate((view) => getComputedStyle(view).fontFamily);
  expect(family.split(",").at(-1)?.trim()).toBe("sans-serif");
}

test("with_both_font_hosts_blocked_the_project_list_with_its_field_and_the_project_view_are_drawn_in_a_system_typeface_and_each_control_works", async ({
  desk,
  page,
}) => {
  await projectScreensWork(desk, page, "refused");
});

test("with_both_font_hosts_unanswered_the_project_list_with_its_field_and_the_project_view_hold_the_same", async ({
  desk,
  page,
}) => {
  await projectScreensWork(desk, page, "unanswered");
});
