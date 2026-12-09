import type { Page } from "@playwright/test";
import { expect, test, type Desk } from "./support/test-build";

const FIRST_USE_TITLE = "Add a KensaiApp instance";
const CORE_CHOOSING_TITLE = "Choose KensaiApp's folder";
const PROJECT_LIST_TITLE = "Project list";
const KENSAIAPP_ADDRESS = "https://github.com/eyalgo/kensaiapp";
const FONT_HOSTS = ["fonts.googleapis.com", "fonts.gstatic.com"];
const LOOPBACK_HOSTS = ["127.0.0.1", "localhost", "[::1]"];

/** Opens ka-desk on the scratch Mac and returns its page, the font hosts refused and every request noted. */
async function open(desk: Desk, page: Page): Promise<string[]> {
  const requested: string[] = [];
  page.on("request", (request) => requested.push(request.url()));
  for (const host of FONT_HOSTS) await page.route(`https://${host}/**`, (route) => route.abort());
  await page.goto(await desk.start());
  return requested;
}

/** A Mac with the three tools on the login shell's `PATH`, so the first screen is the first-use one. */
function macWithTools(desk: Desk): void {
  desk.putTools();
}

test("adding_an_instance_on_first_use_lists_it_and_asks_nothing_when_a_core_is_found", async ({
  desk,
  page,
}) => {
  macWithTools(desk);
  const instance = desk.instance("alpha", { core: true });
  desk.answerChooserWith(instance);
  await open(desk, page);

  await expect(page).toHaveTitle(FIRST_USE_TITLE);
  await page.getByRole("button", { name: "Choose an instance folder…" }).click();

  // KensaiApp's own core is found with no question (CP-15 to CP-17): the list is the next screen.
  await expect(page).toHaveTitle(PROJECT_LIST_TITLE);
  await expect(page.locator(".instance-name")).toHaveText("alpha");
  await expect(page.locator(".instance-row .path")).toHaveText(instance);
  await expect(page.getByRole("button", { name: /^Copy path/ })).toBeVisible();
  expect(JSON.parse(desk.readSettings())).toEqual({ instances: [{ folder: instance }] });
});

test("a_folder_with_no_core_gets_the_core_choosing_screen_and_a_chosen_core_is_kept_after_a_restart", async ({
  desk,
  page,
}) => {
  macWithTools(desk);
  const instance = desk.instance("beta");
  const core = desk.core(`${desk.scratch}/kensaiapp`);
  desk.answerChooserWith(instance);
  await open(desk, page);
  await page.getByRole("button", { name: "Choose an instance folder…" }).click();

  await expect(page).toHaveTitle(CORE_CHOOSING_TITLE);
  desk.answerChooserWith(core);
  await page.getByRole("button", { name: "Choose KensaiApp's folder…" }).click();
  await expect(page).toHaveTitle(PROJECT_LIST_TITLE);
  expect(JSON.parse(desk.readSettings())).toEqual({ instances: [{ folder: instance, core }] });

  // Started again on the same home, ka-desk lists the instance and keeps the chosen core (CP-22).
  desk.stop();
  await page.goto(await desk.start());
  await expect(page).toHaveTitle(PROJECT_LIST_TITLE);
  await expect(page.locator(".instance-name")).toHaveText("beta");
  expect(JSON.parse(desk.readSettings())).toEqual({ instances: [{ folder: instance, core }] });
});

test("removing_the_instance_leaves_its_folder_byte_for_byte_and_the_setting_without_it", async ({
  desk,
  page,
}) => {
  macWithTools(desk);
  const instance = desk.instance("gamma", { core: true });
  const before = desk.snapshot(instance);
  desk.answerChooserWith(instance);
  await open(desk, page);
  await page.getByRole("button", { name: "Choose an instance folder…" }).click();
  await expect(page).toHaveTitle(PROJECT_LIST_TITLE);

  await page.locator(".removal-open").click();
  await page.locator(".removal-remove").click();

  await expect(page).toHaveTitle(FIRST_USE_TITLE);
  await expect(page.getByRole("button", { name: "Choose an instance folder…" })).toBeFocused();
  expect(desk.snapshot(instance)).toEqual(before);
  expect(JSON.parse(desk.readSettings())).toEqual({ instances: [] });
});

test("opening_help_hands_the_fixed_address_to_the_fake_help_service", async ({ desk, page }) => {
  macWithTools(desk);
  await open(desk, page);
  await expect(page).toHaveTitle(FIRST_USE_TITLE);

  await page.locator(".address-link").click();

  await expect.poll(() => desk.helpAddresses()).toEqual([KENSAIAPP_ADDRESS]);
});

test("the_shell_record_shows_one_run_and_no_tool_ran_and_no_network_beyond_loopback_and_the_font_hosts", async ({
  desk,
  page,
}) => {
  macWithTools(desk);
  const instance = desk.instance("delta", { core: true });
  desk.answerChooserWith(instance);
  const requested = await open(desk, page);
  await page.getByRole("button", { name: "Choose an instance folder…" }).click();
  await expect(page).toHaveTitle(PROJECT_LIST_TITLE);

  expect(desk.shellRuns()).toBe(1);
  expect(desk.toolsRun()).toEqual([]);
  const hosts = new Set(requested.map((url) => new URL(url).hostname));
  for (const host of hosts) expect([...LOOPBACK_HOSTS, ...FONT_HOSTS]).toContain(host);
});

test("the_temporary_home_holds_only_the_settings_file_and_a_set_aside_copy_of_it", async ({
  desk,
  page,
}) => {
  macWithTools(desk);
  const instance = desk.instance("epsilon", { core: true });
  desk.writeSettings("this is not json");
  desk.answerChooserWith(instance);
  await open(desk, page);
  await page.getByRole("button", { name: "Choose an instance folder…" }).click();
  await expect(page).toHaveTitle(PROJECT_LIST_TITLE);

  const folder = "Library/Application Support/app.kensaiapp.ka-desk";
  expect(desk.homeFiles()).toEqual([
    `${folder}/settings.json`,
    `${folder}/settings.unreadable-1.json`,
  ]);
});

test("a_damaged_settings_file_shows_the_notice_with_the_set_aside_path", async ({ desk, page }) => {
  macWithTools(desk);
  desk.writeSettings("this is not json");
  await open(desk, page);

  await expect(page).toHaveTitle(FIRST_USE_TITLE);
  await expect(page.locator(".notice .path")).toHaveText(
    desk.settingsFile("settings.unreadable-1.json"),
  );
  expect(desk.readSettings("settings.unreadable-1.json")).toBe("this is not json");
});
