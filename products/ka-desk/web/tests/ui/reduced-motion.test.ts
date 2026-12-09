import { afterEach, describe, expect, it } from "vitest";
import "../../src/style.css";
import { shownElements } from "./support/measure";
import { eachBody } from "./support/screens";

afterEach(() => document.body.replaceChildren());

describe("reduced motion", () => {
  it("with_reduced_motion_emulated_no_css_animation_runs_and_get_animations_holds_none_running_on_each_body", () => {
    expect(window.matchMedia("(prefers-reduced-motion: reduce)").matches).toBe(true);

    eachBody((root) => {
      for (const element of shownElements(root)) {
        const style = getComputedStyle(element);
        expect(style.animationName, element.className).toBe("none");
        expect(style.transitionDuration, element.className).toBe("0s");
      }
      expect(document.getAnimations().filter((a) => a.playState === "running")).toEqual([]);
    });
  });
});
