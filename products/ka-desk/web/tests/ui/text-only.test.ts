import { afterEach, describe, expect, it } from "vitest";
import { CORE_CHOOSING, fieldOf, projectViewOf, viewOf } from "./support/fixtures";
import { rowOf } from "./support/fixtures";
import { listView, mountRenderer } from "./support/renderer";

afterEach(() => document.body.replaceChildren());

const MARKUP = "<img src=x onerror=alert(1)>";

describe("the page draws text and never markup", () => {
  it("a_folder_named_as_markup_shows_those_characters_and_adds_no_element", () => {
    const { root, renderer } = mountRenderer();

    renderer.draw(
      listView([rowOf(MARKUP, { id: `/work/${MARKUP}`, path: `/work/${MARKUP}` })], {
        title: MARKUP,
        notice: { message: MARKUP, path: `/work/${MARKUP}` },
      }),
    );

    expect(root.querySelector("img")).toBeNull();
    expect(root.querySelector(".instance-name")?.textContent).toBe(MARKUP);
    expect(root.querySelector(".instance-row code")?.textContent).toBe(`/work/${MARKUP}`);
    expect(root.querySelector(".notice-message")?.textContent).toBe(MARKUP);
    expect(document.title).toBe(MARKUP);
  });

  it("a_core_choosing_message_naming_markup_adds_no_element", () => {
    const { root, renderer } = mountRenderer();

    renderer.draw(
      viewOf({ ...CORE_CHOOSING, message: `ka-desk cannot find KensaiApp for ${MARKUP}.` }),
    );

    expect(root.querySelector("img")).toBeNull();
    expect(root.querySelector(".message")?.textContent).toContain(MARKUP);
  });

  it("a_station_named_as_markup_shows_those_characters_and_adds_no_element", () => {
    const { root, renderer } = mountRenderer();

    renderer.draw(
      projectViewOf({
        project: MARKUP,
        state: MARKUP,
        parts: [
          {
            key: "stands",
            heading: MARKUP,
            lines: [{ key: "s", text: MARKUP, old: MARKUP, path: `/work/${MARKUP}` }],
          },
        ],
      }),
    );

    expect(root.querySelector("img")).toBeNull();
    expect(root.querySelector(".line-text")?.textContent).toBe(MARKUP);
    expect(root.querySelector(".line-old")?.textContent).toBe(MARKUP);
    expect(root.querySelector(".part-heading")?.textContent).toBe(MARKUP);
    expect(root.querySelector(".header-state")?.textContent).toBe(MARKUP);
  });

  it("a_refusal_that_holds_markup_shows_those_characters_and_adds_no_element", () => {
    const { root, renderer } = mountRenderer();

    renderer.draw(
      listView([
        rowOf("alpha", {
          field: fieldOf({ refusal: MARKUP, unusable: MARKUP, reading: MARKUP, withdrawn: MARKUP }),
          open_now: { project: MARKUP, text: MARKUP },
        }),
      ]),
    );

    expect(root.querySelector("img")).toBeNull();
    for (const selector of [
      ".field-refusal",
      ".field-unusable",
      ".field-reading",
      ".field-withdrawn",
      ".open-now",
    ]) {
      expect(root.querySelector(selector)?.textContent, selector).toBe(MARKUP);
    }
  });
});
