/**
 * The web package's required architecture test (`testing_doctrine.md` § *The required architecture
 * test*; NFDR QC-47): no import cycle among the modules of `src/`, and the package's public items.
 * Its third part, the forbidden edges of NFDR § 1.2, is held by `imports.test.ts` beside this file.
 */
import { spawnSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { sources } from "./support/source";

const PACKAGE_ROOT = fileURLToPath(new URL("../..", import.meta.url));
const MADGE = `${PACKAGE_ROOT}node_modules/.bin/madge`;
const MADGE_ARGS = ["--extensions", "ts,tsx,mts,cts", "--ts-config", "tsconfig.json"];

/** What the package exposes to another: nothing, since it is an app and no package imports it. */
const PUBLIC_ITEMS: readonly string[] = [];

/** Runs madge over `src/`. A madge that cannot be started fails the test that asked (QC-47). */
function madge(...flags: string[]) {
  const run = spawnSync(MADGE, [...flags, ...MADGE_ARGS, "src"], {
    cwd: PACKAGE_ROOT,
    encoding: "utf8",
  });
  expect(run.error).toBeUndefined();
  return run;
}

describe("the web package's modules", () => {
  it("the_modules_of_web_src_form_no_import_cycle", () => {
    const run = madge("--circular");
    expect(run.status, `${run.stdout}\n${run.stderr}`).toBe(0);
  });

  it("madge_reads_every_production_module_of_web_src_and_skips_none", () => {
    // A run that parsed nothing passes `--circular` too, so the tree is compared with the files.
    const listed = madge("--json");
    expect(listed.status, listed.stderr).toBe(0);
    const tree = JSON.parse(listed.stdout) as Record<string, string[]>;
    const modules = Object.keys(sources).filter((path) => !path.endsWith(".d.ts"));
    expect(Object.keys(tree)).toEqual(expect.arrayContaining(modules));
    // madge leaves its skipped files out of `--json`, so they are asked for in its printed form.
    const printed = madge("--warning");
    expect(`${printed.stdout}\n${printed.stderr}`).not.toMatch(/skipped|\d+ warnings?/i);
  });

  it("the_web_package_exposes_no_public_item", () => {
    const manifest = JSON.parse(readFileSync(`${PACKAGE_ROOT}package.json`, "utf8")) as Record<
      string,
      unknown
    >;
    const exposed = [
      ...["exports", "main"].filter((field) => manifest[field] !== undefined),
      ...["index.ts"].filter((file) => existsSync(`${PACKAGE_ROOT}${file}`)),
    ];
    expect(exposed).toEqual(PUBLIC_ITEMS);
  });
});
