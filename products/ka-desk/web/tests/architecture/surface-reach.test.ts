import { describe, expect, it } from "vitest";
import { dependencyNames, filesUnder, sources } from "./support/source";

/** Where the console and every animation live (QC-13). */
const OWNERS = (path: string): boolean => path.startsWith("motion/") || path === "logger.ts";

const FRAMEWORKS = [
  "react",
  "react-dom",
  "preact",
  "vue",
  "svelte",
  "solid-js",
  "lit",
  "@angular/core",
  "three",
  "@babylonjs/core",
  "pixi.js",
];

function filesNaming(pattern: RegExp, among: string[]): string[] {
  return among.filter((path) => pattern.test(sources[path] ?? ""));
}

const everyFile = Object.keys(sources);

describe("the surface's reach", () => {
  it("holds the product's modules, so no check below passes by scanning nothing", () => {
    expect(filesUnder("view/").length).toBeGreaterThan(0);
  });

  it("no_component_framework_no_3d_engine_no_webgl_context", () => {
    const named = dependencyNames();
    expect(named.filter((name) => FRAMEWORKS.includes(name))).toEqual([]);
    expect(filesNaming(/\bgetContext\(\s*["'](experimental-)?webgl2?["']/, everyFile)).toEqual([]);
    expect(filesNaming(/["'](react|vue|svelte|three|lit|preact)["']\s*;?\s*$/m, everyFile)).toEqual(
      [],
    );
  });

  it("animate_and_console_are_named_only_in_motion_and_the_logger", () => {
    const others = everyFile.filter((path) => !OWNERS(path));
    expect(filesNaming(/\banimate\(/, others)).toEqual([]);
    expect(filesNaming(/\bconsole\./, others)).toEqual([]);
  });

  it("no_markup_sink_appears_in_web_src", () => {
    const sinks = /\b(innerHTML|outerHTML|insertAdjacentHTML)\b|\bdocument\.write\b|\beval\(/;
    expect(filesNaming(sinks, everyFile)).toEqual([]);
  });
});
