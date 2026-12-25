import { afterEach, describe, expect, it } from "vitest";
import { page } from "vitest/browser";
import "../../src/style.css";
import { FIRST_USE, projectViewOf, rowOf, viewOf } from "./support/fixtures";
import { shownElements } from "./support/measure";
import { listView, mountRenderer } from "./support/renderer";
import { eachBody } from "./support/screens";

afterEach(async () => {
  document.body.replaceChildren();
  await page.viewport(414, 896);
});

const WAITING = /d2330f|b32a0c|rgb\(210, 51, 15\)|rgb\(179, 42, 12\)/i;

// The one rule that may draw a waiting colour, besides `:root` declaring it as `--waiting`.
const WAITING_CHIP = '.header-state[data-kind="waiting_count"]';
const WAITING_PROPERTY = /var\(\s*--waiting/;

/** Where a stylesheet rule says a waiting colour, written out or read through a custom property. */
function waitingIn(rule: CSSRule): string[] {
  if (rule instanceof CSSGroupingRule) return [...rule.cssRules].flatMap(waitingIn);
  if (!(rule instanceof CSSStyleRule)) return WAITING.test(rule.cssText) ? [rule.cssText] : [];
  if (rule.selectorText === WAITING_CHIP) return [];
  return [...rule.style]
    .filter((name) => !(rule.selectorText === ":root" && name === "--waiting"))
    .filter((name) => {
      const value = rule.style.getPropertyValue(name);
      return WAITING.test(value) || WAITING_PROPERTY.test(value);
    })
    .map((name) => `${rule.selectorText} { ${name} }`);
}

function actionable(root: HTMLElement): HTMLElement[] {
  return shownElements(root).filter((element) => element.matches("button, a[href]"));
}

describe("targets", () => {
  it("every_actionable_target_is_at_least_44_by_44_css_pixels_on_every_body", () => {
    let seen = 0;
    eachBody((root) => {
      // The checking body offers no control at all (CP-12), so only the bodies together must hold some.
      const targets = actionable(root);
      seen += targets.length;
      for (const target of targets) {
        const { width, height } = target.getBoundingClientRect();
        expect(width, target.textContent ?? "").toBeGreaterThanOrEqual(44);
        expect(height, target.textContent ?? "").toBeGreaterThanOrEqual(44);
      }
    });
    expect(seen).toBeGreaterThan(0);
  });

  it("a_long_label_wraps_and_makes_its_target_taller", async () => {
    await page.viewport(320, 700);
    const { root, renderer } = mountRenderer();
    const long =
      "Choose an instance folder somewhere on this computer where a KensaiApp instance lives…";
    renderer.draw(viewOf({ ...FIRST_USE, choose: long }));

    const button = root.querySelector<HTMLElement>(".choose-instance");
    const rect = button?.getBoundingClientRect();
    expect(rect?.height ?? 0).toBeGreaterThan(44);
    expect(button?.scrollWidth ?? 0).toBeLessThanOrEqual((button?.clientWidth ?? 0) + 1);
    expect(getComputedStyle(button as Element).whiteSpace).not.toBe("nowrap");
  });
});

describe("a closed removal confirmation", () => {
  it("a_closed_removal_confirmation_draws_nothing_and_none_of_its_choices_has_a_box", () => {
    const { root, renderer } = mountRenderer();
    renderer.draw(listView([rowOf("alpha")]));

    const confirmation = root.querySelector<HTMLElement>(".removal-confirmation");
    expect(confirmation?.hidden).toBe(true);
    expect(getComputedStyle(confirmation as Element).display).toBe("none");
    for (const choice of confirmation?.querySelectorAll("button") ?? []) {
      expect(choice.getClientRects().length).toBe(0);
    }
  });
});

describe("layout", () => {
  it("each_setup_panel_is_at_most_560px_wide_and_centred_below_the_header", async () => {
    await page.viewport(1200, 800);
    eachBody((root) => {
      const header = root.querySelector("h1")?.getBoundingClientRect();
      for (const panel of root.querySelectorAll<HTMLElement>(".setup-panel")) {
        const rect = panel.getBoundingClientRect();
        expect(rect.width).toBeLessThanOrEqual(560);
        expect(Math.abs(rect.left - (window.innerWidth - rect.right))).toBeLessThanOrEqual(1);
        expect(rect.top).toBeGreaterThanOrEqual(header?.bottom ?? Infinity);
      }
    });
  });
});

describe("fonts", () => {
  it("every_font_stack_ends_in_a_typeface_on_the_computer", () => {
    const stacks = [...document.styleSheets]
      .flatMap((sheet) => [...sheet.cssRules])
      .flatMap((rule) => (rule instanceof CSSStyleRule ? [rule.style] : []))
      .flatMap((style) => [style.fontFamily, style.getPropertyValue("--font")])
      .filter((value) => value !== "");

    expect(stacks.length).toBeGreaterThan(0);
    for (const stack of stacks) {
      const last = stack.split(",").at(-1)?.trim();
      expect(["sans-serif", "serif", "monospace"]).toContain(last);
    }
  });
});

describe("colour", () => {
  it("no_screen_draws_in_either_waiting_colour_including_the_removal_confirmation_buttons", () => {
    // The waiting colours are allowed in `:root`'s `--waiting` and in the header's waiting-count
    // chip rule, and in no other rule, whether written out or read through a custom property.
    for (const sheet of document.styleSheets) {
      for (const rule of sheet.cssRules) expect(waitingIn(rule)).toEqual([]);
    }
    eachBody((root) => {
      for (const element of shownElements(root)) {
        const style = getComputedStyle(element);
        for (const value of [
          style.color,
          style.backgroundColor,
          style.borderTopColor,
          style.outlineColor,
          style.boxShadow,
        ]) {
          expect(value).not.toMatch(WAITING);
        }
      }
    });
  });

  it("no_project_view_element_uses_the_waiting_colours", () => {
    const { root, renderer } = mountRenderer();
    renderer.draw(
      projectViewOf({
        old: "Old: read 12 s ago",
        lost: "The server cannot be reached",
        reading_again: "Reading again",
      }),
    );

    const elements = shownElements(root);
    expect(elements.some((element) => element.matches(".project-view, .project-view *"))).toBe(
      true,
    );
    for (const element of elements) {
      const style = getComputedStyle(element);
      for (const value of [
        style.color,
        style.backgroundColor,
        style.borderTopColor,
        style.outlineColor,
        style.boxShadow,
      ]) {
        expect(value).not.toMatch(WAITING);
      }
    }
  });

  it("missing_is_never_conveyed_by_colour_alone", () => {
    const { root, renderer } = mountRenderer();
    renderer.draw(listView([rowOf("alpha", { missing: "Missing" }), rowOf("beta")]));

    const missing = root.querySelector<HTMLElement>(".missing");
    expect(missing?.textContent).toBe("Missing");
    expect(missing?.getBoundingClientRect().height ?? 0).toBeGreaterThan(0);
    expect(getComputedStyle(missing as Element).borderTopWidth).not.toBe("0px");
  });
});
