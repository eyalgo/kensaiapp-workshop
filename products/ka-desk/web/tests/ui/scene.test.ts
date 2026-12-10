import { afterEach, describe, expect, it } from "vitest";
import type { Scene } from "../../src/bridge";
import { FIRST_USE, projectViewOf, rowOf, sceneOf, viewOf } from "./support/fixtures";
import { listView, mountRenderer } from "./support/renderer";

/** The scene of a change in flight: two steps, the open station and a station still ahead. */
const IN_FLIGHT = sceneOf({
  stones: ["plan", "review"],
  gates: ["Walk it"],
  posts: ["Harbour gate"],
});

const FIXED = ["sky", "horizon", "water", "path"] as const;

afterEach(() => document.body.replaceChildren());

/** The project view on screen with the given scene. */
function drawScene(scene: Scene) {
  const mounted = mountRenderer();
  mounted.renderer.draw(projectViewOf({ scene }));
  return mounted;
}

function sceneElement(root: HTMLElement): HTMLElement {
  const found = root.querySelectorAll<HTMLElement>("[data-scene]");
  expect(found).toHaveLength(1);
  return found[0] as HTMLElement;
}

function one(root: HTMLElement, kind: string): HTMLElement {
  const found = root.querySelectorAll<HTMLElement>(`[data-scene-object="${kind}"]`);
  expect(found, kind).toHaveLength(1);
  return found[0] as HTMLElement;
}

/** The stones, gates and posts, in page order. */
function objects(root: HTMLElement): HTMLElement[] {
  return [...root.querySelectorAll<HTMLElement>("[data-scene] [data-scene-for]")];
}

function described(root: HTMLElement) {
  return objects(root).map((element) => [
    element.dataset["sceneObject"],
    element.dataset["sceneFor"],
    element.style.getPropertyValue("--scene-place"),
    element.style.getPropertyValue("--scene-count"),
  ]);
}

describe("the scene the project view draws", () => {
  it("the_project_view_draws_one_scene_with_sky_horizon_and_water", () => {
    const { root } = drawScene(IN_FLIGHT);
    const scene = sceneElement(root);
    for (const kind of ["sky", "horizon", "water"]) {
      expect(scene.contains(one(root, kind)), kind).toBe(true);
    }
    const view = root.querySelector(".project-view");
    expect(scene.parentElement).toBe(view);
    expect(view?.firstElementChild).toBe(scene);
  });

  it("the_first_use_body_and_the_project_list_draw_no_scene", () => {
    const { root, renderer } = mountRenderer();
    renderer.draw(viewOf(FIRST_USE));
    expect(root.querySelector("[data-scene]")).toBeNull();
    renderer.draw({ ...listView([rowOf("alpha")]), revision: 2 });
    expect(root.querySelector("[data-scene]")).toBeNull();
    renderer.draw({ ...projectViewOf({ scene: IN_FLIGHT }), revision: 3 });
    expect(root.querySelector("[data-scene]")).not.toBeNull();
    renderer.draw({ ...listView([rowOf("alpha")]), revision: 4 });
    expect(root.querySelector("[data-scene]")).toBeNull();
  });

  it("the_objects_come_in_the_given_order_with_their_kind_name_place_and_count", () => {
    expect(described(drawScene(IN_FLIGHT).root)).toEqual([
      ["stone", "plan", "0", "4"],
      ["stone", "review", "1", "4"],
      ["gate", "Walk it", "2", "4"],
      ["post", "Harbour gate", "3", "4"],
    ]);
    // The page sorts nothing: an order the core would not send is drawn as it came.
    const reversed = { path: true, objects: [...IN_FLIGHT.objects].reverse() };
    expect(described(drawScene(reversed).root).map(([, name]) => name)).toEqual([
      "Harbour gate",
      "Walk it",
      "review",
      "plan",
    ]);
  });

  it("the_path_element_is_hidden_unless_the_view_says_there_is_a_path", () => {
    const { root, renderer } = drawScene({ path: false, objects: IN_FLIGHT.objects });
    expect(one(root, "path").hidden).toBe(true);
    renderer.draw({ ...projectViewOf({ scene: IN_FLIGHT }), revision: 2 });
    expect(one(root, "path").hidden).toBe(false);
    renderer.draw({ ...projectViewOf({ scene: sceneOf() }), revision: 3 });
    expect(one(root, "path").hidden).toBe(true);
  });

  it("an_empty_scene_holds_no_stone_gate_or_post", () => {
    const { root } = drawScene(sceneOf());
    expect(objects(root)).toEqual([]);
    expect(
      [...sceneElement(root).querySelectorAll<HTMLElement>("[data-scene-object]")].map(
        (element) => element.dataset["sceneObject"],
      ),
    ).toEqual([...FIXED]);
  });

  it("a_newer_view_updates_the_objects_in_place_by_key", () => {
    const { root, renderer } = drawScene(IN_FLIGHT);
    const fixed = FIXED.map((kind) => one(root, kind));
    const [plan, , gate, post] = objects(root);
    const next = sceneOf({ stones: ["build"], gates: ["Walk it", "Lantern bridge"] });
    renderer.draw({ ...projectViewOf({ scene: next }), revision: 2 });
    const after = objects(root);
    expect(described(root)).toEqual([
      ["stone", "build", "0", "3"],
      ["gate", "Walk it", "1", "3"],
      ["gate", "Lantern bridge", "2", "3"],
    ]);
    // `stone-0` and `gate-0` are kept keys, so their nodes stay; the post's key is gone.
    expect(after[0]).toBe(plan);
    expect(after[1]).toBe(gate);
    expect(post?.isConnected).toBe(false);
    FIXED.forEach((kind, index) => expect(one(root, kind)).toBe(fixed[index]));

    const drawn = sceneElement(root).innerHTML;
    renderer.draw({ ...projectViewOf({ scene: next }), revision: 3 });
    expect(sceneElement(root).innerHTML).toBe(drawn);
    objects(root).forEach((element, index) => expect(element).toBe(after[index]));
  });

  it("the_scene_is_hidden_from_assistive_technology_and_holds_nothing_focusable", () => {
    const scene = sceneElement(drawScene(IN_FLIGHT).root);
    expect(scene.getAttribute("aria-hidden")).toBe("true");
    expect(scene.hasAttribute("inert")).toBe(true);
    for (const element of [scene, ...scene.querySelectorAll<HTMLElement>("*")]) {
      expect(element.matches("button, a, input, select, textarea, [tabindex]")).toBe(false);
    }
  });

  it("the_scene_shows_no_text", () => {
    const scene = sceneElement(drawScene(IN_FLIGHT).root);
    expect(scene.textContent).toBe("");
  });

  it("a_station_name_holding_markup_adds_no_element", () => {
    const name = "<img src=x onerror=alert(1)>";
    const { root } = drawScene(sceneOf({ gates: [name] }));
    expect(root.querySelector("img")).toBeNull();
    expect(objects(root).map((element) => element.dataset["sceneFor"])).toEqual([name]);
  });
});
