# Code integrity report — 2026-12-23_draw-the-approved-scene

Integrity: pass

Two bugs were found and fixed in the stylesheet. The running ball stood 30px nearer than its stone's centre, where it should stand 30px farther. A farther stone was drawn over the nearer stone it overlaps, so its body and cast shape cut the running stone's ink ring. One acceptance step was corrected under a recorded call. Four behaviours the intent names had no test, and each has one now.

## Deferrals

None. The newest closing marker, `developer: 2026-12-23_draw-the-approved-scene — implementation complete` (5bd4c6c4), carries no `Deferred:` line, so there was nothing to check.

## What was reviewed

The change's code commits on the branch, against `main`, under `products/ka-desk`:

- `web/src/view/scene-place.ts` (new): the placement rule, `placeOf` and `ScenePlace`.
- `web/src/view/scene.ts`: the drawn scene, with the sun group, the water plane, plates, posts' caps and the running stone.
- `web/src/motion/ambient.ts`, `web/src/motion/timings.ts`, `web/src/motion/index.ts`: the `swell`, `sweep` and `spin` motions, with `drift` removed.
- `web/src/style.css`: the scene's rules.
- The tests the developer wrote or changed: `web/tests/unit/scene-place.test.ts`, `web/tests/ui/scene.test.ts`, `web/tests/ui/motion.test.ts`, `web/tests/ui/reflow-and-contrast.test.ts` and `web/tests/e2e/look-and-read.spec.ts`.
- QA's Behave scenarios for the six scene features under `.behave/features/`, which are the acceptance bar.

## The intent it was checked against

- `tl_instruction.md`: Tasks 1 and 2, with their behaviours, hints and *Held by review* items.
- `change_spec.md`: CP-540 to CP-569, the Examples and Locked Answers Gaps 1 to 14.
- `change_design.md`: § 2, § 3 (Sub-jobs A, B and C, with the DOM contract), § 4 (the code strategy, which gives the sizes and places of the reference) and § 5, with the Architect Review Notes.
- `docs/fdr.md` was not needed beyond what the spec cites.
- The approved running reference, `docs/proposals/2026-11-19_kensaiapp-management-app/material/reference/project-view-running.html` at the instance root, read where the design cites it: the stones, the `.up` rule, the orb and the gate.

## Tests added or fixed

Each test is written from the intent. Every test file named here is under `products/ka-desk/web/tests/ui/`, except the Behave step.

- **`the_ball_stands_upright_with_its_foot_30px_farther_than_its_stones_centre`** (added, `scene-look.test.ts`). The source is design § 4 ("Ball … its foot 30px farther than its stone's centre, upright"), the `tl_instruction.md` Task 2 hint and CP-549. The reference's running orb stands 30px nearer the far edge than its stone (`top: 930px` against `bottom: 700px` on a 1600px plane). No test pinned where the ball stands. Red at f197ac33: the foot read 69px down the stone, where 9px was expected.
- **`a_nearer_stone_is_drawn_over_the_farther_stone_it_overlaps`** (added, `scene-look.test.ts`). The sources are design § 4 (C, the water plane: "nearer objects are drawn over farther ones by depth"), the Architect Review Notes ("the nearer one is drawn over the farther one") and CP-569 (the running stone's ink outline "drawn unbroken around the shape"). The developer's run never reached this. QA's CP-569 scenario fails on the branch as the developer left it, with "the stone 'plan' has no unbroken ink outline to hold its edge against the water". Red at 0605a6fd. It was then corrected under call 2 below: the green version reads the screenshot's pixel halfway between the two stones' centres.
- **`the_beam_spans_both_legs_and_a_lantern_hangs_below_it_toward_each_leg`** (added). Source: CP-550 ("a … top beam … spanning both legs; and two lanterns … hanging below the beam, one toward each leg"). The existing gate test checked colours only. Green.
- **`no_plate_and_not_the_horizon_moves_with_a_lantern_or_the_sun`** (added). Sources: CP-551 (the plate "does not swing with the lanterns") and CP-558 ("The swell never moves the horizon line or a plate"). Green.
- **`every_foot_lies_below_the_horizon_with_forty_of_each_kind`** (assertion added). It gains CP-555's second sentence: "each object's bottom edge is strictly higher than the bottom edge of the object before it in the view's order". Before, only 40 posts and the four-object view were held to it. Green.
- **`.behave/features/steps/approved_scene_plate_steps.py`, the step "the scene draws no road, and water shows at the foot of …"** (corrected under call 3). It now treats an element of no kind as see-through.

## The finding

**Bugs found and fixed: two, both in `web/src/style.css`.**

1. **The running ball stood on the wrong side of its stone's centre.** `.scene-ball` had `top: calc(50% + 30px)`, which put its foot 30px *nearer* than the stone's centre. It is now `top: calc(50% - 30px)`, 30px *farther*, as design § 4 and the reference place it.
2. **A farther stone was drawn over the nearer stone it overlaps.** Every stone lies flat in the one water plane, so the stones are coplanar. Depth cannot order coplanar stones, and the browser paints them in document order, farthest last. Neighbouring stones overlap by up to about 30px of their depth (Architect Review Notes). The farther stone's body and its cast shape therefore cut across the nearer stone's ink ring. That broke CP-569's unbroken outline and the design's "nearer objects are drawn over farther ones". The fix is `.scene-stone { z-index: calc(var(--scene-y) * 10000); }`, which draws a nearer stone over a farther one and leaves the document order as the view gives it. Measured with the pixel test, the stone's place left unchanged: the nearer stone is on top with the fix and the farther one without it. QA's CP-569 scenario fails without the fix and passes with it.

**Found while checking, and existing before this review: one wrong acceptance step**, corrected under call 3. The "gate standing in the water" scenario failed on the branch as the developer left it. It also failed with this review's two fixes undone.

**Moved: nothing.** **Split: one test file** (see *Split* below), to make room for the review's own tests.

**Run, at the green commit**, from `products/ka-desk/web`:

- `pnpm exec vitest run tests/unit/scene-place.test.ts tests/ui/scene.test.ts tests/ui/scene-look.test.ts tests/ui/motion.test.ts tests/ui/reflow-and-contrast.test.ts tests/ui/reduced-motion.test.ts tests/ui/change-marks.test.ts tests/ui/renderer.test.ts tests/architecture`: 11 files, 178 tests passed. This was run with the final stylesheet except the one-line comment rewording made after it. After that rewording, `tests/ui/scene.test.ts tests/ui/scene-look.test.ts` ran again: 48 passed.
- `pnpm exec playwright test tests/e2e/look-and-read.spec.ts tests/e2e/no-network.spec.ts`: 18 passed.
- `pnpm exec oxfmt --check`, `pnpm exec oxlint --type-aware --deny-warnings` and `pnpm exec tsc --noEmit`: all clean.

From `products/ka-desk/.behave`:

- `uv run --locked behave` on the six scene features (the approved gate, post and stones; keeping each object in its place; the sun, its rays and its ring; the water at the approved weight; the scene behind the project view; setting the scene moving). Before the step correction: 37 passed and 1 failed (the step under call 3). After it: `ka_desk_draws_the_scene_behind_the_project_view.feature` ran again, 10 of 10 passed.

The whole card `Test command:` and the whole `behave .behave` were not run here. The close runs them.

**What the developer's notes claimed, checked.** The reflow-and-contrast divergence is accepted under call 1. The *Held by review* items hold on the diff. Positions are written only through `drawn.style.setProperty`, with no `setAttribute("style", …)` and no `cssText`. The plate's text goes in through `textContent`. `web/src/view/` uses no `innerHTML`, `outerHTML`, `insertAdjacentHTML`, `document.write` or `eval`. `createScene` is 30 lines and `scene.ts` is 172.

## Calls made

1. **May `reflow-and-contrast.test.ts`'s helper skip the scene's elements, which the plan said should pass unchanged?**
   - **Readings:** (a) the plan's list binds, so the scene must fit a 320px window; (b) CP-552's last sentence binds: "In a window narrower than 1280 CSS pixels this rule fixes only the plate's wholeness and its one text size; DESIGN § Layout already lets the scene be cropped".
   - **Taken:** (b). A 350px sun and rays at least 2600px across, which the spec and design require, cannot lie inside a 320px window. The page-level scroll-width check and every check outside the scene stay. The plate's wholeness is held by `a_long_name_wraps_whole_at_the_same_text_size`.
   - **Owner:** the Tech Lead, whose plan lists the file as unchanged.
   - **If reversed:** the helper's scene check returns, and the sun and rays must shrink below 320px, against CP-541 to CP-543.
2. **How does the paint-order test read "drawn over"?**
   - **Readings:** (a) hit-testing (`elementsFromPoint`), as first committed red at 0605a6fd; (b) the screenshot's pixel.
   - **Taken:** (b). The two disagreed when measured. With a 40px lift of the stones off the water, QA's pixel-based CP-569 scenario passed, but hit-testing still named the farther stone. The rule is about what is drawn, so the test was corrected to read the pixel halfway between the two stones' centres. "review" is made light and "plan" ink, so the colour shows which stone is on top. The corrected test fails without the fix, reading `251, 251, 246`, which is paper, and passes with it.
   - **Owner:** the Tech Lead's plan, for the test's measure. It is a test changed after going red, and the green commit's body names this entry.
   - **If reversed:** hit-testing also follows the z-index, so the earlier form would most likely pass too, but it would not tell a lift that paints apart from one that does not.
3. **The step "the scene draws no road, and water shows at the foot of every gate and post …" reads the scene element of no kind, the water plane, as the thing in front of the water. Is the step wrong, or the code?**
   - **Readings:** (a) the code: give the plane a kind, or keep the point out of it; (b) the step: the water plane is see-through.
   - **Taken:** (b). The design's DOM contract makes the plane "an element with no `data-scene-object` attribute" (§ 3, Sub-job C item 5). QA's own contract, item 3 of `approved_scene.py`, gives it no kind either. The plane paints no ground (`no_road_is_ever_drawn` holds this at layer 4), and CP-545 is about what shows, which is water. Giving the plane a kind would break the design's contract and the e2e document-order lists. The step now skips elements of no kind before it reads the front kind, in this step only. `front_kind` and every other step are unchanged. A road of any kind still fails it.
   - **Owner:** the QA seat. The scenarios are its acceptance bar, and design § 5 says the build does not edit them. This review is not the build, and it records the correction here so that QA can confirm or reverse it.
   - **If reversed:** the scenario fails on any scene with a gate or a post until the plane carries a kind, which needs a design amendment and changes the end-to-end tests.
4. **How is "nearer drawn over farther" made true for coplanar stones?**
   - **Readings:** (a) a lift off the water by depth (`translateZ`); (b) a z-index from the depth.
   - **Taken:** (b). Measured: a lift sorts two neighbouring reference stones only at 2px or more, with 1px failing, and a lift moves every stone on screen. The z-index sorts them with no visible change and leaves the document order the view gives. The design said "no z-index is needed" as its expectation of how depth would behave. That expectation does not hold for coplanar elements, and the design's rule, nearer over farther, is what the fix keeps.
   - **Owner:** the Architect, for `change_design.md` § 4.
   - **If reversed:** a lift of at least 2px times the depth, with the stones raised on screen by up to about 2px.

## Placement

Every piece of logic the change's code commits added was walked against `docs/SDD.md` § 3:

- `placeOf` and `ScenePlace` (`web/src/view/scene-place.ts`): owned by `view-renderer` ("the static scene drawn from the view's scene record"), and already there.
- The sun group, the water plane, the plate, the post's cap and the object drawing (`web/src/view/scene.ts`, `web/src/style.css`): owned by `view-renderer`, and already there.
- `swell`, `sweep`, `spin` and the removal of `drift` (`web/src/motion/ambient.ts`, `timings.ts`): owned by `motion-controller` ("the scene's effects"), and already there.

Nothing was misplaced, and no placement commit was made.

## Split

- **Before the review's tests:** none. No file the change touched ended the developer's work over its budget. `scene.ts` is 172 lines, `scene-place.ts` 92, `ambient.ts` 107, `scene.test.ts` 762 and `motion.test.ts` 769, against a TypeScript budget of 400 for production files and 800 for test files.
- **For the review's own tests:** one split, at 4e5ed66e (`… — split`). This review's first added tests took `tests/ui/scene.test.ts` to exactly 800 lines, and the next intent-derived test had no room. The file was split by topic, with every assertion unchanged:
  - `tests/ui/scene.test.ts`, 800 → 420 lines: holds the drawn scene to what the view's scene record gives.
  - `tests/ui/scene-look.test.ts`, new, 352 lines at the split and 380 after this review's last test: holds the drawn scene's look to DESIGN version 8 and the approved reference.
  - `tests/ui/support/scene.ts`, new, 67 lines: the scene reads the two files share.
  - **Before:** `pnpm exec vitest run tests/ui/scene.test.ts`, 46 passed and 1 failed (the ball test). **After:** `pnpm exec vitest run tests/ui/scene.test.ts tests/ui/scene-look.test.ts`, 46 passed and 1 failed (the same test).
  - The sorted `expect(…)` and `it("…")` lines of the old file and of the three new files are identical, 217 lines.
  - `check_size_guard.py` and `check_moved_tests.py` over the branch listed nothing, before the split commit and before the green commit.
  - No production file was split.

## The language resolution

- **TypeScript.** Step 1 of the chain answered, the project card's `Languages:`. The packet read was `<CORE>/doctrine/engineering/languages/typescript/README.md`, with its concern files `conventions.md`, `layout.md`, `testing.md`, `quality_gates.md`, `errors_logging.md`, `environment.md` and `toolchain.md`. Beside it, `<CORE>/doctrine/engineering/arch_defaults.md` and `<CORE>/doctrine/engineering/testing_doctrine.md` were read.
  - On the bar: no unit builds its own collaborator. `createScene` is handed the `Document` and the `Motion`, and `createAmbient` the `Effects`. The layer-1 test of `placeOf` touches nothing real, since it is a pure function. The layer-4 tests hand in the recorded test bridge through `mountRenderer`. Imports follow the packet: `scene-place.ts` imports the bridge's `SceneKind` with `import type`. `scene-place.ts` is not re-exported from `web/src/view/index.ts`. No `enum`, `any` or `!` was added.
  - The review's own test code keeps the packet's rules. Its casts are of elements and boxes the test has just drawn and found, such as `as [HTMLElement]` and `as [DOMRect, DOMRect]`, as the existing tests' casts are.
- **Rust.** Step 1, the project card's `Languages:`. No Rust file is touched by this change, so the Rust packet was not opened.
