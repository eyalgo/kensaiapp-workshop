import { afterEach, describe, expect, it } from "vitest";
import { CHECKING, projectViewOf, viewOf } from "./support/fixtures";
import { mountRenderer } from "./support/renderer";

afterEach(() => document.body.replaceChildren());

function banner(root: HTMLElement): HTMLElement {
  const found = root.querySelector<HTMLElement>(":scope > header");
  if (found === null) throw new Error("no banner");
  return found;
}

describe("the header", () => {
  it("the_header_draws_its_two_buttons_only_on_the_project_view", () => {
    const { root, renderer } = mountRenderer();

    renderer.draw(viewOf(CHECKING));
    expect(banner(root).querySelectorAll("button")).toHaveLength(0);

    renderer.draw(projectViewOf({ old: "Old: read 12 s ago" }, { revision: 2 }));
    const buttons = [...banner(root).querySelectorAll("button")];
    expect(buttons.map((button) => button.textContent)).toEqual(["alpha", "tracker18"]);
    expect(banner(root).querySelector(".header-state")?.textContent).toBe("Walk running");
    expect(banner(root).querySelector(".header-old")?.textContent).toBe("Old: read 12 s ago");
    expect(banner(root).querySelector("h1")?.textContent).toBe("KensaiApp");

    renderer.draw(viewOf(CHECKING, { revision: 3 }));
    expect(banner(root).querySelectorAll("button")).toHaveLength(0);
    expect(banner(root).querySelector(".header-state")).toBeNull();
  });

  it("the_state_has_no_old_mark_while_the_view_gives_none", () => {
    const { root, renderer } = mountRenderer();

    renderer.draw(projectViewOf());

    expect(banner(root).querySelector(".header-old")).toBeNull();
  });

  it("a_newer_view_keeps_the_two_buttons_and_takes_the_new_words", () => {
    const { root, renderer } = mountRenderer();
    renderer.draw(projectViewOf());
    const [instance] = banner(root).querySelectorAll("button");
    instance?.focus();

    renderer.draw(projectViewOf({ state: "State cannot be shown yet" }, { revision: 2 }));

    expect(banner(root).querySelector("button")).toBe(instance);
    expect(document.activeElement).toBe(instance);
    expect(banner(root).querySelector(".header-state")?.textContent).toBe(
      "State cannot be shown yet",
    );
  });
});
