import { basename, dirname, join } from "node:path";
import { listOf, parseObject, textOf } from "./json.ts";
import type { Machine } from "./machine.ts";

/** Where an on-call session writes its record, inside its instance. */
const DUTY_FOLDER = "system/logs/on-call";

const SATELLITE_ROW = /^\|\s*`([^`]+)`\s*\|\s*`?([^`|]+?)`?\s*\|\s*$/;
const SECTION = /^##\s+(.+?)\s*$/;
const SATELLITE_SECTION = /consumer|producer/i;

type Instance = { readonly name: string; readonly root: string };

/** One on-call session as its own record states it, whether or not it still runs. */
export type Duty = {
  readonly name: string;
  readonly pid: number;
  readonly startedAt: number;
  readonly instance: string;
  readonly projects: readonly string[];
  readonly keepsQueue: boolean;
};

/** The instances a core's `satellites.md` lists. Its other tables do not name instances. */
export function satellitesIn(text: string, home: string): readonly Instance[] {
  const found: Instance[] = [];
  let isListing = false;
  for (const line of text.split("\n")) {
    const section = SECTION.exec(line)?.[1];
    if (section !== undefined) isListing = SATELLITE_SECTION.test(section);
    const [, name, path] = (isListing && SATELLITE_ROW.exec(line)) || [];
    if (name && path) found.push({ name, root: path.trim().replace(/^~/, home) });
  }
  return found;
}

export function dutyIn(text: string, instance: string): Duty | undefined {
  const record = parseObject(text);
  const name = textOf(record?.["name"]);
  const pid = record?.["pid"];
  const startedAt = Date.parse(textOf(record?.["started_at"]) ?? "");
  if (!record || name === undefined || typeof pid !== "number" || Number.isNaN(startedAt)) {
    return undefined;
  }
  const projects = listOf(record["projects"]).filter((project) => typeof project === "string");
  return { name, pid, startedAt, instance, projects, keepsQueue: record["keeps_queue"] === true };
}

/** Every duty record in every instance that shares the core, the core's own instance first. */
export async function readRoster(
  machine: Machine,
  core: string,
  home: string,
): Promise<readonly Duty[]> {
  const holder = dirname(core);
  const satellites = (await machine.readText(join(holder, "system/satellites.md"))) ?? "";
  const instances = [{ name: basename(holder), root: holder }, ...satellitesIn(satellites, home)];
  const read = instances.map(async ({ name, root }) => {
    const folder = join(root, DUTY_FOLDER);
    const files = (await machine.listFolder(folder)).filter((file) => file.endsWith(".json"));
    const texts = await Promise.all(files.map((file) => machine.readText(join(folder, file))));
    return texts
      .flatMap((text) => (text === undefined ? [] : (dutyIn(text, name) ?? [])))
      .toSorted((one, other) => one.name.localeCompare(other.name));
  });
  return (await Promise.all(read)).flat();
}
