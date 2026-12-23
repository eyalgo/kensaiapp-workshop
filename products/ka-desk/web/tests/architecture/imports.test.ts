import { describe, expect, it } from "vitest";
import { filesUnder, importsOf, sources } from "./support/source";

/** The two bridge adapters: the only modules of `src/` that `main.ts` alone may import (QC-10). */
const ADAPTERS = ["bridge/tauri", "bridge/loopback"];

/** The bridge's own port declarations, which `view/` may import as types (QC-8). */
const BRIDGE_TYPES = ["bridge", "bridge/index", "bridge/port"];

/**
 * `view/` draws failures through `logger.ts`, which QC-13 names the console's owner. QC-8 admits the
 * logger for every view module; this check still holds it to `view/shared-controls.ts`, the one view
 * module that imports it (CP-468). `motion/` may import it.
 */
const LOGGER = "logger";
const VIEW_LOGGING_MODULE = "view/shared-controls.ts";

describe("the source tree the checks read", () => {
  it("holds the product's modules, so no check below passes by scanning nothing", () => {
    expect(filesUnder("view/").length).toBeGreaterThan(0);
    expect(filesUnder("bridge/").length).toBeGreaterThan(0);
    expect(Object.keys(sources)).toContain("main.ts");
  });
});

describe("the import graph of NFDR 1.2", () => {
  it("logger_imports_no_product_module", () => {
    expect(sources["logger.ts"]).toBeDefined();
    const productModules = new Set(
      Object.keys(sources).flatMap((file) => {
        const module = file.replace(/\.ts$/, "");
        return [module, module.replace(/\/index$/, "")];
      }),
    );
    const forbidden = importsOf("logger.ts")
      .filter(({ target }) => productModules.has(target))
      .map(({ target }) => `logger.ts → ${target}`);
    expect(forbidden).toEqual([]);
  });

  it("view_imports_only_motion_and_bridge_types", () => {
    const outside: string[] = [];
    for (const file of filesUnder("view/")) {
      for (const { target, typeOnly } of importsOf(file)) {
        const inView = target.startsWith("view/");
        const inMotion = target.startsWith("motion/");
        const bridgeType = BRIDGE_TYPES.includes(target) && typeOnly;
        const allowedLog = target === LOGGER && file === VIEW_LOGGING_MODULE;
        if (!inView && !inMotion && !bridgeType && !allowedLog) outside.push(`${file} → ${target}`);
      }
    }
    expect(outside).toEqual([]);
  });

  it("motion_imports_only_the_logger", () => {
    const outside: string[] = [];
    for (const file of filesUnder("motion/")) {
      for (const { target } of importsOf(file)) {
        if (target !== LOGGER && !target.startsWith("motion/")) outside.push(`${file} → ${target}`);
      }
    }
    expect(outside).toEqual([]);
  });

  it("only_the_tauri_adapter_imports_the_tauri_api_and_only_main_imports_an_adapter", () => {
    const tauriImporters: string[] = [];
    const adapterImporters: string[] = [];
    for (const file of Object.keys(sources)) {
      for (const { target } of importsOf(file)) {
        if (target.startsWith("@tauri-apps/")) tauriImporters.push(file);
        if (ADAPTERS.includes(target)) adapterImporters.push(file);
      }
    }
    expect(tauriImporters).toEqual(["bridge/tauri.ts"]);
    expect(adapterImporters).toEqual(["main.ts", "main.ts"]);
  });

  it("bridge_imports_neither_view_nor_motion", () => {
    const outside: string[] = [];
    for (const file of filesUnder("bridge/")) {
      for (const { target } of importsOf(file)) {
        if (target.startsWith("view/") || target.startsWith("motion/"))
          outside.push(`${file} → ${target}`);
      }
    }
    expect(outside).toEqual([]);
  });

  it("the view reaches no tauri package, no adapter and no main", () => {
    const forbidden: string[] = [];
    for (const file of filesUnder("view/")) {
      for (const { target } of importsOf(file)) {
        if (target.startsWith("@tauri-apps/") || ADAPTERS.includes(target) || target === "main") {
          forbidden.push(`${file} → ${target}`);
        }
      }
    }
    expect(forbidden).toEqual([]);
  });
});
