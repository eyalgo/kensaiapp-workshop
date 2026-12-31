/**
 * Layer 4: every stone's words can be read whole (CP-707 to CP-709). Each measure runs in both wide
 * windows, on the fullest path a change walk gives and on 17 stones of the longest words, done and
 * running. A reading panel in front of the scene is left out of every measure (CP-710).
 */

import { afterEach, describe, expect, it } from "vitest";
import { page } from "vitest/browser";
import "../../src/style.css";
import type { Scene } from "../../src/bridge";
import { BALL_HOP, MOVE, TURN } from "../../src/motion/timings";
import { buttonLabelled, press } from "./support/dom";
import { projectViewOf, sceneOf } from "./support/fixtures";
import { mountRenderer } from "./support/renderer";
import { groundOf, readColour } from "./support/measure";
import { FULLEST_PATH, longestWordsPath, marks, sceneElement, stoneWords } from "./support/scene";

/** The smallest text size `docs/DESIGN.md` gives. */
const SMALLEST_TEXT_PX = 11;
const WINDOWS = [1440, 960] as const;
const HEIGHT = 900;
/**
 * A change walk runs inside an open station, so a real scene of its stones also draws that
 * station's gate, with its name on its plate, and the posts of the stations still ahead. Each path
 * carries them, so that a gate, a post or a plate covering a stone's words is seen (CP-707). The
 * gate's name is long enough to fill its plate's whole width, on two lines.
 */
function withTheStationsAround(scene: Scene): Scene {
  const around = sceneOf({
    gates: ["Write the step name on each stone of the scene"],
    posts: ["Harbour gate", "Read the trail", "Keep the panel", "Finish the desk"],
  }).objects;
  return { path: true, objects: [...scene.objects, ...around] };
}

const PATHS: readonly (readonly [string, Scene])[] = [
  ["the fullest path", withTheStationsAround(FULLEST_PATH)],
  ["the longest words, done", withTheStationsAround(longestWordsPath("done"))],
  ["the longest words, running", withTheStationsAround(longestWordsPath("running"))],
];

type Box = { left: number; right: number; top: number; bottom: number };
type Ellipse = { x: number; y: number; across: number; down: number };

afterEach(async () => {
  document.body.replaceChildren();
  await page.viewport(414, 896);
});

const boxOf = (element: Element): Box => {
  const { left, right, top, bottom } = element.getBoundingClientRect();
  return { left, right, top, bottom };
};

const apart = (a: Box, b: Box): boolean =>
  a.right <= b.left || a.left >= b.right || a.bottom <= b.top || a.top >= b.bottom;

/** The ellipse inscribed in a stone's box on the screen. */
function ellipseOf(stone: Element): Ellipse {
  const box = boxOf(stone);
  return {
    x: (box.left + box.right) / 2,
    y: (box.top + box.bottom) / 2,
    across: (box.right - box.left) / 2,
    down: (box.bottom - box.top) / 2,
  };
}

const holds = (ellipse: Ellipse, x: number, y: number): boolean =>
  ((x - ellipse.x) / ellipse.across) ** 2 + ((y - ellipse.y) / ellipse.down) ** 2 <= 1;

/** Whether any part of the box lies inside the ellipse: the box's point nearest its middle is. */
function touches(ellipse: Ellipse, box: Box): boolean {
  const x = Math.min(Math.max(ellipse.x, box.left), box.right);
  const y = Math.min(Math.max(ellipse.y, box.top), box.bottom);
  return ((x - ellipse.x) / ellipse.across) ** 2 + ((y - ellipse.y) / ellipse.down) ** 2 < 1;
}

type Drawn = {
  label: (index: number) => string;
  stones: HTMLElement[];
  words: HTMLElement[];
};

function drawnOf(root: HTMLElement, name: string): Drawn {
  const stones = [
    ...root.querySelectorAll<HTMLElement>('[data-scene] [data-scene-object="stone"]'),
  ];
  const words = stoneWords(root);
  expect(words, name).toHaveLength(stones.length);
  return {
    label: (index) => `${name}, stone ${index} "${words[index]?.textContent}"`,
    stones,
    words,
  };
}

/** The drawn size of each words element is its font size times its on-screen over its own height. */
function tooSmall({ label, words }: Drawn): string[] {
  return words.flatMap((element, index) => {
    const size =
      (Number.parseFloat(getComputedStyle(element).fontSize) *
        element.getBoundingClientRect().height) /
      element.offsetHeight;
    return size >= SMALLEST_TEXT_PX ? [] : [`${label(index)} is drawn at ${size.toFixed(2)}px`];
  });
}

function outsideTheirStone({ label, stones, words }: Drawn): string[] {
  return words.flatMap((element, index) => {
    const ellipse = ellipseOf(stones[index] as HTMLElement);
    const box = boxOf(element);
    const corners = [
      [box.left, box.top],
      [box.right, box.top],
      [box.left, box.bottom],
      [box.right, box.bottom],
    ] as const;
    const out = corners.filter(([x, y]) => !holds(ellipse, x, y));
    return out.length === 0 ? [] : [`${label(index)} has ${out.length} corners outside its stone`];
  });
}

/**
 * What lies over a stone's words: another stone, a ball or words, in the box's way. A gate, a post
 * and a plate stand farther than every stone, so the nearer stone is drawn over them where their
 * boxes meet its words; what they paint over the words is read by `paintedOver`.
 */
function covered(root: HTMLElement, drawn: Drawn, hop = 0): string[] {
  const { label, stones, words } = drawn;
  const balls = marks(root, "ball").map((ball) => {
    const box = boxOf(ball);
    // The hop is 36px in the ball's own frame, which the scene's distance shrinks like the ball.
    return { ...box, top: box.top - (hop * (box.bottom - box.top)) / ball.offsetHeight };
  });
  return words.flatMap((element, index) => {
    const box = boxOf(element);
    const hits: string[] = [];
    stones.forEach((stone, other) => {
      if (other !== index && touches(ellipseOf(stone), box)) hits.push(`stone ${other}`);
    });
    words.forEach((each, other) => {
      if (other !== index && !apart(box, boxOf(each))) hits.push(`the words of stone ${other}`);
    });
    balls.forEach((each, other) => {
      if (!apart(box, each)) hits.push(`the ball of stone ${other}`);
    });
    return hits.length === 0 ? [] : [`${label(index)} is covered by ${hits.join(", ")}`];
  });
}

/** Draws each path in each wide window, and gives `check` what is drawn. */
async function inEachCase(
  check: (root: HTMLElement, drawn: Drawn, name: string) => void | Promise<void>,
  view: { reduced_motion: boolean } = { reduced_motion: true },
): Promise<void> {
  for (const width of WINDOWS) {
    await page.viewport(width, HEIGHT);
    for (const [path, scene] of PATHS) {
      const { root, renderer } = mountRenderer();
      renderer.draw(projectViewOf({ scene }, view));
      const name = `${width} by ${HEIGHT}, ${path}`;
      await check(root, drawnOf(root, name), name);
    }
  }
}

describe("every stone's words are read whole", () => {
  it("at_rest_every_stones_words_are_drawn_at_eleven_px_or_more", async () => {
    await inEachCase((_, drawn) => expect(tooSmall(drawn)).toEqual([]));
  });

  it("at_rest_every_stones_words_lie_inside_their_stone", async () => {
    await inEachCase((_, drawn) => expect(outsideTheirStone(drawn)).toEqual([]));
  });

  it("at_rest_nothing_in_the_scene_overlaps_a_stones_words", async () => {
    await inEachCase(async (root, drawn) => {
      expect(covered(root, drawn)).toEqual([]);
      expect(await paintedOver(root, drawn)).toEqual([]);
    });
  });

  it("no_ball_at_the_top_of_its_hop_overlaps_any_stones_words", async () => {
    await inEachCase((root, drawn) => expect(covered(root, drawn, BALL_HOP.heightPx)).toEqual([]));
  });

  it("with_a_stone_at_the_top_of_its_lift_no_words_are_covered", async () => {
    await inEachCase(async (root, drawn) => {
      for (const [index, stone] of drawn.stones.entries()) {
        stone.style.setProperty("translate", `0px -${MOVE.liftPx}px`);
        expect(covered(root, drawn), `stone ${index} lifted`).toEqual([]);
        expect(await paintedOver(root, drawn), `stone ${index} lifted`).toEqual([]);
        expect(outsideTheirStone(drawn), `stone ${index} lifted`).toEqual([]);
        stone.style.removeProperty("translate");
      }
    });
  });

  it("turned_its_full_seven_degrees_toward_each_corner_every_stones_words_are_still_read_whole", async () => {
    expect(TURN.maxDegrees).toBe(7);
    for (const width of WINDOWS) {
      await page.viewport(width, HEIGHT);
      for (const [path, scene] of PATHS) {
        const { root, renderer } = mountRenderer();
        renderer.draw(projectViewOf({ scene }, { reduced_motion: false }));
        const scenic = sceneElement(root);
        for (const [x, y] of [
          [0, 0],
          [width, 0],
          [0, HEIGHT],
          [width, HEIGHT],
        ] as const) {
          window.dispatchEvent(new PointerEvent("pointermove", { clientX: x, clientY: y }));
          for (const animation of scenic.getAnimations()) animation.finish();
          const name = `${width} by ${HEIGHT}, ${path}, turned toward ${x},${y}`;
          const drawn = drawnOf(root, name);
          expect(tooSmall(drawn)).toEqual([]);
          expect(outsideTheirStone(drawn)).toEqual([]);
          expect(covered(root, drawn)).toEqual([]);
          expect(await paintedOver(root, drawn), name).toEqual([]);
          expect(covered(root, drawn, BALL_HOP.heightPx)).toEqual([]);
        }
      }
    }
  });

  it("with_motion_stopped_every_stones_words_are_kept_and_read_whole", async () => {
    for (const paused of [true, false]) {
      await inEachCase(
        async (root, drawn, name) => {
          if (paused) press(buttonLabelled(root, "Pause motion"));
          const kept = drawn.words.map((element) => element.textContent);
          expect(kept, name).toEqual(
            (PATHS.find(([path]) => name.endsWith(path))?.[1].objects ?? [])
              .filter((object) => object.kind === "stone")
              .map((object) => object.words),
          );
          expect(document.getAnimations().filter((each) => each.playState === "running")).toEqual(
            [],
          );
          expect(tooSmall(drawn)).toEqual([]);
          expect(outsideTheirStone(drawn)).toEqual([]);
          expect(covered(root, drawn)).toEqual([]);
          expect(await paintedOver(root, drawn)).toEqual([]);
        },
        { reduced_motion: !paused },
      );
    }
  });
});

/** The pixels of a screenshot of the scene, with the scale from CSS pixels to them. */
async function paintOf(scene: HTMLElement) {
  const shot = new Image();
  shot.src = `data:image/png;base64,${await page.screenshot({ element: scene, save: false })}`;
  await shot.decode();
  const canvas = document.createElement("canvas");
  [canvas.width, canvas.height] = [shot.width, shot.height];
  const context = canvas.getContext("2d");
  if (context === null) throw new Error("no 2d canvas to read the screenshot");
  context.drawImage(shot, 0, 0);
  const frame = scene.getBoundingClientRect();
  return { context, frame, scale: shot.width / frame.width };
}

/**
 * The words a gate, a post or a plate is painted over, in part, read from what is drawn (CP-708).
 * The scene is shot with its gates and posts and again with them hidden, every running animation
 * held still for both shots, and a pixel inside a words box that differs between the two shots
 * is one of theirs. Only words whose box meets a gate's or a post's box are shot.
 */
async function paintedOver(root: HTMLElement, { label, words }: Drawn): Promise<string[]> {
  const standing = [
    ...root.querySelectorAll<HTMLElement>(
      '[data-scene] :is([data-scene-object="gate"], [data-scene-object="post"])',
    ),
  ];
  const near = words.flatMap((element, index) => {
    const box = boxOf(element);
    return standing.some((each) => !apart(box, boxOf(each))) ? [{ index, box }] : [];
  });
  if (near.length === 0) return [];
  const held = document.getAnimations().filter((each) => each.playState === "running");
  for (const animation of held) animation.pause();
  try {
    const scene = sceneElement(root);
    const shown = await paintOf(scene);
    for (const each of standing) each.style.setProperty("visibility", "hidden");
    const hidden = await paintOf(scene);
    for (const each of standing) each.style.removeProperty("visibility");
    return near.flatMap(({ index, box }) => {
      const x = Math.max(0, Math.round((box.left - shown.frame.left) * shown.scale));
      const y = Math.max(0, Math.round((box.top - shown.frame.top) * shown.scale));
      const width = Math.max(1, Math.round((box.right - box.left) * shown.scale));
      const height = Math.max(1, Math.round((box.bottom - box.top) * shown.scale));
      const a = shown.context.getImageData(x, y, width, height).data;
      const b = hidden.context.getImageData(x, y, width, height).data;
      let differing = 0;
      for (let at = 0; at < a.length; at += 4) {
        const gap = [0, 1, 2].some(
          (channel) => Math.abs((a[at + channel] ?? 0) - (b[at + channel] ?? 0)) > 8,
        );
        if (gap) differing += 1;
      }
      return differing === 0
        ? []
        : [`${label(index)} has ${differing} pixels painted by a gate, post or plate`];
    });
  } finally {
    for (const animation of held) animation.play();
  }
}

/** Whether a reading panel or the header is drawn over any part of the words' box (CP-710). */
function underAPanel(root: HTMLElement, box: Box): boolean {
  const reading = [...root.querySelectorAll<HTMLElement>("[data-part], .banner")];
  expect(reading.length).toBeGreaterThan(0);
  return reading.some((panel) => !apart(box, boxOf(panel)));
}

/**
 * The words whose colour is missing from the upper or the lower half of their box in the painted
 * scene. Words a reading panel covers are left out: the panels say the same facts (CP-710).
 */
async function unpainted(root: HTMLElement, { label, words }: Drawn): Promise<string[]> {
  const { context, frame, scale } = await paintOf(sceneElement(root));
  const found: string[] = [];
  words.forEach((element, index) => {
    if (underAPanel(root, boxOf(element))) return;
    const colour = readColour(getComputedStyle(element).color);
    const ground = groundOf(element);
    const gap = (r: number, g: number, b: number, of: typeof colour) =>
      Math.hypot(r - of.r, g - of.g, b - of.b);
    const box = boxOf(element);
    const middle = (box.top + box.bottom) / 2;
    const halves = [
      ["upper", box.top, middle],
      // A tenth of the box below its middle: a sunken name still paints the rows at the middle itself.
      ["lower", middle + (box.bottom - box.top) / 10, box.bottom],
    ] as const;
    for (const [half, top, bottom] of halves) {
      const x = Math.max(0, Math.round((box.left - frame.left) * scale));
      const y = Math.max(0, Math.round((top - frame.top) * scale));
      const width = Math.max(1, Math.round((box.right - box.left) * scale));
      const height = Math.max(1, Math.round((bottom - top) * scale));
      const pixels = context.getImageData(x, y, width, height).data;
      let painted = 0;
      for (let at = 0; at < pixels.length; at += 4) {
        const [r = 0, g = 0, b = 0] = [pixels[at], pixels[at + 1], pixels[at + 2]];
        // A glyph's edge is blended with the stone, so a pixel counts as the words' when it lies
        // within two thirds of the distance between their colour and the stone's of the words' colour.
        const toWords = gap(r, g, b, colour);
        if (toWords <= (gap(ground.r, ground.g, ground.b, colour) * 2) / 3) painted += 1;
      }
      if (painted < 3) found.push(`${label(index)} paints none of its ${half} half`);
    }
  });
  return found;
}

describe("every stone's words are painted", () => {
  it("every_stones_words_are_painted_whole", async () => {
    await inEachCase(async (root, drawn) => expect(await unpainted(root, drawn)).toEqual([]));
  });

  it("the_painted_proof_fails_on_sunken_words", async () => {
    await page.viewport(1440, HEIGHT);
    const { root, renderer } = mountRenderer();
    renderer.draw(projectViewOf({ scene: FULLEST_PATH }, { reduced_motion: true }));
    const drawn = drawnOf(root, "the fullest path");
    expect(await unpainted(root, drawn)).toEqual([]);
    // Every stone whose words no panel covers, since a panel's words are left out of the proof.
    const read = drawn.words.flatMap((words, index) =>
      underAPanel(root, boxOf(words)) ? [] : [{ words, index }],
    );
    expect(read.length).toBeGreaterThan(0);
    for (const { words, index } of read) {
      // Upright about its own middle, with no lift: the lower half goes under the stone's surface.
      words.style.setProperty("transform", "rotateX(-64deg)");
      // On the farthest stones the sunken words also slide onto the rim, whose ink reads as paint:
      // there the words leave their stone, which the at-rest case sees.
      const found = [...(await unpainted(root, drawn)), ...outsideTheirStone(drawn)];
      expect(found.length, drawn.label(index)).toBeGreaterThan(0);
      for (const line of found) expect(line).toContain(drawn.label(index));
      words.style.removeProperty("transform");
    }
  });

  it("the_painted_check_of_gates_and_posts_fails_on_a_gate_standing_before_words", async () => {
    await page.viewport(1440, HEIGHT);
    const { root, renderer } = mountRenderer();
    renderer.draw(
      projectViewOf({ scene: withTheStationsAround(FULLEST_PATH) }, { reduced_motion: true }),
    );
    const drawn = drawnOf(root, "the fullest path");
    expect(await paintedOver(root, drawn)).toEqual([]);
    const gate = root.querySelector<HTMLElement>('[data-scene] [data-scene-object="gate"]');
    if (gate === null) throw new Error("the path draws no gate");
    // Stand the gate a step nearer than the seventh stone, so it rises in front of farther stones.
    const seventh = drawn.stones[6];
    if (seventh === undefined) throw new Error("the fullest path draws fewer than seven stones");
    const depth = Number(seventh.style.getPropertyValue("--scene-y")) + 0.01;
    gate.style.setProperty("--scene-x", seventh.style.getPropertyValue("--scene-x"));
    gate.style.setProperty("--scene-y", String(depth));
    const found = await paintedOver(root, drawn);
    expect(found.length, "a gate standing before words is seen").toBeGreaterThan(0);
    // Every stone reported stands farther than the gate: what was seen is the gate, not noise.
    for (const line of found) {
      const stone = drawn.stones[Number(/, stone (\d+) /.exec(line)?.[1])];
      expect(stone, line).toBeDefined();
      expect(Number(stone?.style.getPropertyValue("--scene-y")), line).toBeLessThan(depth);
    }
  });
});
