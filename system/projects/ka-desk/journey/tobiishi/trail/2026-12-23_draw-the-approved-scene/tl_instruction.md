# Tech Lead instruction — draw-the-approved-scene: the scene behind the project view, drawn to DESIGN version 8 and the approved reference

**Category:** feature
**Behaviour:** changing
**Language resolution:** TypeScript — step 1, project card `Languages:` — `<CORE>/doctrine/engineering/languages/typescript/README.md` opened; its conventions, layout, testing and quality-gates concerns read, its toolchain, errors-and-logging and environment concerns consulted for what this plan names. Rust — step 1, project card `Languages:` — no Rust file is touched by this change, so its packet is not read for this plan.
**Product root:** products/ka-desk — every path below is relative to it, and the `web/…` paths are the package inside it.
**Scope:** Draw the approved scene from the same scene record the core already gives (sun, rays and ring, water plane, stones, gate with its plate, post, running stone and ball, 2px water lines, three new recurring motions), place every object by its kind and position alone, and take the clouds, the road and the drift out. Only the `web` package changes.

---

## Project layout

Only the files this change adds or modifies are listed, per `change_design.md` § 2. No module is added to the module set; `scene-place.ts` is a new file inside the existing `web/src/view/` module and is not re-exported from `web/src/view/index.ts`.

```
products/ka-desk/
  web/
    src/
      view/
        scene.ts                  ← modified (Task 2)
        scene-place.ts            ← new (Task 1)
      motion/
        ambient.ts                ← modified (Task 2)
        timings.ts                ← modified (Task 2)
        index.ts                  ← modified (Task 2: the comment on attachScene only)
      style.css                   ← modified (Task 2)
    tests/
      unit/
        scene-place.test.ts       ← new (Task 1)
      ui/
        scene.test.ts             ← modified (Task 2)
        motion.test.ts            ← modified (Task 2)
        scene-motions.test.ts     ← new only if a new assertion would take motion.test.ts past 800 lines (Task 2)
      e2e/
        look-and-read.spec.ts     ← modified (Task 2)
```

Parts, by `docs/SDD.md` § 3: `view-renderer` (lives in `web`) owns the static scene drawn from the view's scene record, so the new objects, the plate, the water plane and the placement rule are `view-renderer`'s and sit in `web/src/view/` and `web/src/style.css`. `motion-controller` (lives in `web`) owns the scene's effects, so the swell and the two turns sit in `web/src/motion/`.

## TL Review Notes

Decisions that diverged from `change_design.md` / `change_spec.md`, each with its reason:

- **Hint corrected — `arrange` cannot take an element out.** `change_design.md` § 4 (the sun group's presence) says the sun group and the plane are "put in or taken out with `arrange`". The helper in `web/src/view/element.ts` only moves the children it is handed into place and removes nothing, which is why `scene.ts` already removes a dropped object by hand. Task 2's hint says the scene removes the sun, rays, ring and plane itself when the scene holds no object, and the behaviour that drops the gate pins it (CP-540). `element.ts` stays unchanged.
- **Behaviour added:** `a_kept_gate_takes_its_new_name_on_its_plate` in Task 2 — `change_design.md` § 3 Sub-job C states that a kept gate whose name changed gets the new name on its plate, but § 5 lists no test for it, and CP-561 makes the plate's text the only scene text.
- **Behaviour added:** `an_element_marked_drift_starts_nothing` in Task 2 — `change_design.md` § 3 Sub-job A states that `drift` is no longer a kind and an element marked `drift` starts nothing, but § 5 lists no test for it. It is the controller-level proof that the removal is complete.
- **Task cut — one task for A and C.** `change_design.md` § 3 states an atomic-landing edge: after A alone the wired-page motion tests fail because the scene still marks `drift`, and after C alone they fail because nothing starts `swell`, `sweep` and `spin`. The plan keeps A and C as one task (Task 2). B has no dependency and no atomic edge, so it is its own task and goes first (Task 1), because C calls it.
- **The end-to-end spec rides Task 2.** `change_design.md` § 5 puts `look-and-read.spec.ts` under Sub-job C. Its two changed expectations would be stale-red the moment Task 2 lands if a later task carried them, so they ride the task whose production code changes them, in the test-first lane, and its gate runs the spec.
- **Gate commands.** The card names no unit-tier command, so each gate names its own tests by path and does not name the card's whole `Test command:`. Both gates also run the three TypeScript quality gates (`oxfmt --check`, `oxlint --type-aware --deny-warnings`, `tsc --noEmit`) the packet makes part of every change. The wired UI tests run in Chromium through Vitest Browser Mode and `look-and-read.spec.ts` drives the test build, so each was named as the narrowest command that reaches its task, the way the spec's Verified Claims ran them.
- **Placement and topology kept.** Every new piece of logic is in the part that owns it (§ 2 of the design, `docs/SDD.md` § 3): the placement rule in `view-renderer`'s new module, the three motions in `motion-controller`. `web/src/view/` imports the bridge's `SceneKind` type, which `docs/nfdr.md` QC-8 allows; `web/src/motion/` imports nothing new (QC-9). No packet line forbids anything the design fixes, so no override is logged.
- **File budgets.** `scene.ts` is 117 lines and ends about 220, `scene-place.ts` about 70, `ambient.ts` about 105, `motion.test.ts` is 725 and ends at most about 735 (the cloud-period assertions it drops pay for the timing assertions it gains), `scene.test.ts` is 378 and ends about 520: all within the 400-line production and 800-line test budgets, so no split task precedes any task. If a new `motion.test.ts` assertion would pass 800 lines it goes in the new `web/tests/ui/scene-motions.test.ts` the design names, never in that file. A function stays within 50 lines: `createScene` must delegate the sun group, the plane and the object arrangement to small named helpers in the same file instead of growing its own body.
- **Not planned as tasks.** The QA scenarios under `.behave/features/` are the acceptance bar and the build does not edit them (CP-568, `change_design.md` § 5 last row). The core's `path` flag and the bridge's `Scene.path` stay as they are (`change_design.md` § 2, `web/src/bridge/` unchanged), and nothing reads them after this change.

## Corrections owed while there

- `web/src/view/scene.ts` (the doc comment above `createScene`, and the clouds comment and `CLOUD_COUNT` constant) — names the path, the clouds and the places told to the stylesheet, which this change removes → the comment states the scene as it is drawn after this change. Rides Task 2 (that task already opens this file).
- `web/src/motion/index.ts` (the comment on `Motion.attachScene` listing the recurring kinds) — lists `drift`, which stops being a kind → the comment lists `travel`, `swell`, `sweep`, `spin`, `hop` and `swing`. Rides Task 2 (that task already opens this file).
- `web/src/motion/ambient.ts` (the comment above `recurring`, and the comment inside the drift case) — the drift case goes, so its comment goes with it, and the remaining comment still says the lists move `translate` and `rotate` → add `scale` for the swell. Rides Task 2 (that task already opens this file).
- `web/src/style.css` (the comment above the scene rules and the clouds comment) — names the clouds' band and the places set from the count → the comments describe the plane and the objects on it. Rides Task 2 (that task already opens this file).

## Gate environment inputs

```json
{
  "languages": {"declared": ["rust", "typescript"], "invoked": null},
  "ci": {
    "finding": "readable",
    "runners": [
      {"platform": "linux", "source": {"file": "products/ka-desk/.github/workflows/code-quality.yml", "anchor": "runs-on: ubuntu-24.04"}}
    ]
  },
  "decisions": {
    "override": {
      "environment": "macos-guest",
      "source": {"file": "products/ka-desk/docs/nfdr.md", "anchor": "runs in the macOS guest — `environment: macos-guest`."}
    },
    "amd64": null
  },
  "candidates": [
    {
      "language": "rust",
      "image": "docker.io/library/rust",
      "image_source": {"root": "core", "file": "doctrine/engineering/languages/rust/environment.md", "anchor": "`docker.io/library/rust`, at the toolchain `rust-toolchain.toml` names, by the command"}
    },
    {
      "language": "typescript",
      "image": "docker.io/library/node",
      "tag": "26.10.0",
      "image_source": {"root": "core", "file": "doctrine/engineering/languages/typescript/environment.md", "anchor": "`docker.io/library/node`, tagged with CI's Node version, by the command"},
      "tag_source": {"file": "products/ka-desk/.github/workflows/code-quality.yml", "anchor": "curl -fsSL https://nodejs.org/dist/v26.10.0/node-v26.10.0-linux-x64.tar.xz -o .quality-tools/downloads/node.tar.xz"}
    }
  ],
  "guest": null
}
```

### Task 1: The placement rule (`web/src/view/scene-place.ts`, `web/tests/unit/scene-place.test.ts`)

**Dependencies:** None
**Cites:**
- design § 1. Change Summary
- design § Sub-job B — `web/src/view/scene-place.ts` (the placement rule)
- design § 4. Code Strategy
- design § 5. Test Additions
- spec CP-554
- spec CP-555
- spec CP-556

**What to build:** A new module that gives a scene object's place on the water plane from its kind and its position among the objects of that kind, and nothing else. It exports the type `ScenePlace` (two readonly numbers, `x` and `y`, shares of the plane's width and depth, `y` 0 at the far edge and 1 at the near edge) and the function `placeOf(kind, position)`, where `kind` is the bridge's `SceneKind` type (a type-only import) and `position` is a whole number from 0. The contract, from `change_design.md` § 3 Sub-job B:

1. Stone positions 0–12, gate position 0 and post positions 0–3 return the running reference's places, each as the reference's coordinate over its 1400 by 1600 plane: `x` is the coordinate's left over 1400, and `y` is its top over 1600. Nearest first, the stones are (500, 1560), (560, 1460), (610, 1340), (670, 1258), (740, 1176), (800, 1094), (820, 1012), (780, 930), (710, 848), (640, 766), (600, 684), (640, 602), (710, 520). The gate is (740, 430). The posts are (670, 330), (630, 250), (660, 170), (710, 90). The table is the same one QA's scenarios hold as `REFERENCE_STONES`, `REFERENCE_GATE` and `REFERENCE_POSTS`.
2. The result depends on `kind` and `position` alone.
3. Within a kind, `y` falls strictly as `position` rises, for every position.
4. Every stone's `y` is above every gate's `y`, and every gate's `y` is above every post's `y`, for every pair of positions; every `y` is above 0.
5. Every `x` lies strictly between 0 and 1.

The module is not re-exported from `web/src/view/index.ts`, and it imports nothing of the product but the bridge's `SceneKind` type.

#### Behaviours to verify (developer adds tests to `web/tests/unit/scene-place.test.ts`)

- `the_reference_places_come_back_as_the_reference_fractions` — layer 1 Unit — fakes: none, a pure function — stone positions 0–12, gate position 0 and post positions 0–3 return each coordinate over 1400 and 1600 exactly as the table above gives it (CP-556).
- `the_same_kind_and_position_give_the_same_place_every_time` — layer 1 Unit — fakes: none — calling `placeOf` twice, and in a different order of calls, for the same `(kind, position)` returns equal places (CP-554).
- `within_a_kind_each_position_stands_strictly_farther_than_the_one_before` — layer 1 Unit — fakes: none — for each kind, `y` falls strictly over positions 0–59 (CP-555).
- `the_kinds_are_banded_by_depth_with_every_foot_below_the_far_edge` — layer 1 Unit — fakes: none — over 60 positions of each kind, the smallest stone `y` is above the largest gate `y`, the smallest gate `y` is above the largest post `y`, and every `y` is above 0 (CP-555).
- `every_place_lies_strictly_between_the_left_and_right_edges` — layer 1 Unit — fakes: none — every `x`, for each kind over positions 0–59, lies inside (0, 1).
- `a_second_and_a_third_gate_stand_on_opposite_sides_of_the_first` — layer 1 Unit — fakes: none — gate positions 1 and 2 have `x` on opposite sides of gate position 0's `x`, so a further gate's plate does not stand behind the first (design § 4, Hint B).

#### Implement

Infer from failing tests.

# Hint:
Hold each kind's reference places as one data constant of fractions, nearest first. Past a kind's last reference place, move the m-th further object (m ≥ 1) from that last place toward the kind's limit by the share m / (m + 12): the share is bounded, so the band ordering holds for any count, and its steps shrink slowly enough that 40 posts still differ by a visible fraction of a pixel. The limits are, for stones, (0.529, 0.29) — the gate's across-position and a depth between stone 13 (0.325) and the gate (0.269); for gates, a depth of 0.225, between the gate (0.269) and the first post (0.206), with the across-position alternating by 0.2 of the width either side of the first gate's 0.529, the second gate to the left and the third to the right; for posts, (0.507, 0.015), the fourth post's across-position and a depth just inside the far edge.

#### Verification gate

Run this task's own tests and the quality gates: `(cd products/ka-desk/web && pnpm exec vitest run tests/unit/scene-place.test.ts && pnpm exec oxfmt --check && pnpm exec oxlint --type-aware --deny-warnings && pnpm exec tsc --noEmit)`. Never the card's whole `Test command:` — the whole suite runs once, at the close.

Pass criteria: this task's tests pass, and the three quality gates report nothing.

### Task 2: Draw the approved scene and its three recurring motions (`web/src/view/scene.ts`, `web/src/style.css`, `web/src/motion/ambient.ts`, `web/src/motion/timings.ts`, `web/src/motion/index.ts`, `web/tests/ui/scene.test.ts`, `web/tests/ui/motion.test.ts`, `web/tests/ui/scene-motions.test.ts`, `web/tests/e2e/look-and-read.spec.ts`)

> `web/tests/ui/scene-motions.test.ts` is created only if a new assertion would take `web/tests/ui/motion.test.ts` past 800 lines (design § 2, files table).

**Dependencies:** Task 1 — uses `placeOf` and `ScenePlace` from `web/src/view/scene-place.ts`.
**Cites:**
- design § 1. Change Summary
- design § 2. Blast Radius
- design § 3. Sub-jobs
- design § Sub-job A — `web/src/motion/` (recurring motions)
- design § Sub-job C — `web/src/view/scene.ts` with the scene rules of `web/src/style.css` (the drawn scene)
- design § 4. Code Strategy
- design § 5. Test Additions
- spec CP-540
- spec CP-541
- spec CP-542
- spec CP-543
- spec CP-544
- spec CP-545
- spec CP-546
- spec CP-547
- spec CP-548
- spec CP-549
- spec CP-550
- spec CP-551
- spec CP-552
- spec CP-553
- spec CP-557
- spec CP-558
- spec CP-559
- spec CP-560
- spec CP-561
- spec CP-563
- spec CP-564
- spec CP-566
- spec CP-569

**What to build:** The drawn scene and the motions that move it, as one atomic task, because after the motion change alone the scene still marks `drift`, and after the scene change alone nothing starts the three new kinds (`change_design.md` § 3, atomic-landing edge A + C).

*Motion (`motion-controller`).* `ambient.ts` gains the recurring kinds `swell` (the sun: `scale` from 1 to `SUN_SWELL.scale` 1.035 and back to 1, over `SUN_SWELL.durationMs` 6000, ease-in-out, without end), `sweep` (the rays: `rotate` from 0deg to 360deg over `RAYS_SWEEP.durationMs` 140000, linear, without end) and `spin` (the ring: the same turn over `RING_SPIN.durationMs` 90000, linear, without end), and loses `drift`. `recurring` loses its `index` parameter, which only the drift used, and the `start` loop stops passing it. `timings.ts` gains the three timing constants and loses `CLOUD`. `travel`, `hop` and `swing` are unchanged, an element marked `drift` starts nothing, and each motion changes only `scale` or `rotate`, never `transform`, a colour or an opacity. `index.ts` changes only the comment that lists the kinds on `attachScene`. `createAmbient` and `Motion` keep their signatures.

*The scene (`view-renderer`).* `createScene` and `SceneControl` keep their signatures. The scene element's children, back to front: `sky` (`data-scene-object="sky"`); then, only while the scene holds an object, `rays` (`data-scene-object="rays"`) holding one element marked `data-motion="sweep"`, `ring` (`data-scene-object="ring"`) holding one marked `spin`, and `sun` (`data-scene-object="sun"`) holding one marked `swell`, none with text; then `water` with its lines element marked `travel`; then `horizon`, drawn after the water so its ink line shows over the sea's top edge; then, only while the scene holds an object, the **water plane**, an element with no `data-scene-object` attribute, holding the stones, gates and posts in the view's order. Each placed object carries `--scene-x` and `--scene-y` (its `ScenePlace` from `placeOf`, counting the object's position among the view's objects of its kind) as custom properties set through the CSSOM. A stone (`data-scene-object="stone"`, `data-scene-for` = name) lies flat; one the view marks running carries a running class and holds its ball mark (`data-scene-object="mark"`, `data-scene-mark="ball"`, `data-scene-for` = name), whose moving element is marked `hop`. A gate (`data-scene-object="gate"`, `data-scene-for` = name) holds two legs, a beam, a bar, its two lantern marks (each `data-scene-mark="lantern"`, moving element marked `swing`) and one plate (`data-scene-object="plate"`, `data-scene-for` = the gate's name, the name as its text, carrying its own ground, outline, shadow, corner and text). A post (`data-scene-object="post"`, `data-scene-for` = name) holds its cap. The cloud elements, the path element and the `--scene-place` and `--scene-count` properties go. When the scene holds no object the rays, ring, sun and plane are taken out of the DOM, not hidden; kept objects keep their nodes by key; a kept gate whose name changed gets the new name on its plate.

*The stylesheet (`view-renderer`).* Adds the `--rays` token and the rules for the rays, ring, sun, water plane, flat stone, light running stone, upright gate with legs, beam, bar, lanterns and plate, upright post with cap, and upright ball. The water lines become a 2px stroke every 46px. It removes the cloud rules, the path rule, the one-ground-line upright block and the `:nth-child(odd)` side rule.

#### Behaviours to verify (developer modifies `web/tests/ui/scene.test.ts` and `web/tests/ui/motion.test.ts`, and adds to `web/tests/e2e/look-and-read.spec.ts`)

Every case below is layer 4 UI in Vitest Browser Mode, except the two end-to-end cases (layer 5), and every layer 4 case hands in the recorded test bridge through `mountRenderer` (`web/tests/ui/support/renderer.ts`), which is the only collaborator a scene test fakes. In the controller blocks of `motion.test.ts`, the elements are built directly and no fake is handed in. The existing tests this change keeps unchanged are named in `change_design.md` § 5 and are not repeated here.

*`web/tests/ui/scene.test.ts` — existing tests that change, each keeping what it asserts about order, kind, name and kept nodes:*

- `the_objects_come_in_the_given_order_…` — layer 4 UI — fakes: recorded test bridge through `mountRenderer` — modified: the stones, gates and posts come in the view's order with their kind and name, and the test no longer reads `--scene-place` or `--scene-count`. A test name that names the place and the count is renamed to drop them (CP-561, CP-554).
- `a_newer_view_updates_the_objects_in_place_by_key` — layer 4 UI — fakes: recorded test bridge through `mountRenderer` — modified: kept keys keep their nodes, `FIXED` loses `path`, and it stops reading `--scene-place` and `--scene-count`.
- `no_road_is_ever_drawn` — layer 4 UI — fakes: recorded test bridge through `mountRenderer` — replaces `the_path_element_is_hidden_unless_the_view_says_there_is_a_path`: with the scene's `path` flag true and false, no path element exists and no element under the plane paints a ground (CP-545).
- `the_scenes_only_text_is_each_gates_name_on_its_plate` — layer 4 UI — fakes: recorded test bridge through `mountRenderer` — replaces `the_scene_shows_no_text`: every text node of the scene sits inside a plate, and a plate's text is exactly its gate's name (CP-561).
- `no_scene_draws_a_cloud` — layer 4 UI — fakes: recorded test bridge through `mountRenderer` — replaces the cloud test: with objects and without, no cloud element exists and nothing in the scene is marked `drift` (CP-544).
- `sun_rays_ring_and_marks_hold_nothing_focusable_…` and `each_moving_element_sits_inside_its_scene_object_and_carries_its_motion_mark` — layer 4 UI — fakes: recorded test bridge through `mountRenderer` — modified: they drop the clouds and drift and gain the sun → `swell`, rays → `sweep` and ring → `spin`, each moving element inside its own object, nothing focusable (CP-560, CP-563). The first test is renamed to name the sun, rays and ring in place of the clouds.
- `a_station_name_holding_markup_adds_no_element` — layer 4 UI — fakes: recorded test bridge through `mountRenderer` — modified: it also asserts the plate's text equals the markup string character for character and that no `img` element is added (CP-564).

*`web/tests/ui/scene.test.ts` — new tests:*

- `the_sun_rays_and_ring_are_drawn_only_while_the_scene_holds_an_object` — layer 4 UI — fakes: recorded test bridge through `mountRenderer` — with `sceneOf()` there is no sun, rays, ring or plane; with one gate all four are drawn, and a newer view dropping the gate removes all four again from the DOM (CP-540, CP-541).
- `the_scene_draws_rays_ring_sun_water_horizon_then_the_plane_from_back_to_front` — layer 4 UI — fakes: recorded test bridge through `mountRenderer` — the scene's children are `sky`, `rays`, `ring`, `sun`, `water`, `horizon`, then the plane (CP-543, CP-542).
- `the_sun_is_a_finish_disc_with_a_2px_ink_outline_centred_on_the_horizon` — layer 4 UI — fakes: recorded test bridge through `mountRenderer` — computed fill and outline colours, the 2px outline, and the sun's centre within 1px of the horizon's middle (CP-541).
- `the_ring_is_a_dashed_ink_circle_larger_than_the_sun` — layer 4 UI — fakes: recorded test bridge through `mountRenderer` — computed 3px dashed ink border, round, larger than the sun (CP-543).
- `the_rays_are_a_hard_edged_repeating_pattern_of_one_colour` — layer 4 UI — fakes: recorded test bridge through `mountRenderer` — the rays' computed background is a repeating conic gradient of the `--rays` colour with hard stops and no blended ramp, in an element large enough to reach every edge of the window (CP-542).
- `each_gate_carries_one_plate_with_its_name_between_its_legs_below_its_lanterns` — layer 4 UI — fakes: recorded test bridge through `mountRenderer` — one plate per gate, centred between the legs and below the lanterns; its computed paper ground, ink text, 2px ink outline, `4px 4px 0px` ink shadow, 8px corner and the Space Grotesk stack ending in `system-ui, sans-serif` (CP-551).
- `a_kept_gate_takes_its_new_name_on_its_plate` — layer 4 UI — fakes: recorded test bridge through `mountRenderer` — a newer view that keeps the gate's key and changes its name shows the new name on the same plate node (CP-561).
- `a_long_name_wraps_whole_at_the_same_text_size` — layer 4 UI — fakes: recorded test bridge through `mountRenderer` — a 255-character name shows whole, at the computed text size a short name has, with no ellipsis, no `nowrap`, no clipped overflow (CP-552).
- `the_gate_has_ink_legs_a_blue_beam_and_yellow_lanterns_with_3px_ink_outlines` — layer 4 UI — fakes: recorded test bridge through `mountRenderer` — computed colours and outlines of the legs, beam, bar and lanterns (CP-550).
- `a_running_stone_is_light_with_an_ink_ring_and_another_stone_is_ink` — layer 4 UI — fakes: recorded test bridge through `mountRenderer` — a fixture with `running: false` reaches the dark stone the browser way in cannot; the running stone is filled paper with an unbroken 4px ink ring, the other is ink, and the two fills differ (CP-548, CP-569).
- `the_ball_is_blue_with_a_3px_ink_outline` — layer 4 UI — fakes: recorded test bridge through `mountRenderer` — computed fill and outline of a running stone's ball (CP-549).
- `the_post_and_its_cap_have_the_reference_sizes` — layer 4 UI — fakes: recorded test bridge through `mountRenderer` — the post body is `offsetWidth` 7 by `offsetHeight` 74, the cap is 25 by 28 overall with a square top on the body (CP-553).
- `stones_gates_and_posts_lie_inside_one_plane_tilted_64_degrees` — layer 4 UI — fakes: recorded test bridge through `mountRenderer` — one plane element holds every stone, gate and post, and its computed tilt is 64 degrees (CP-548, CP-550).
- `an_object_keeps_its_box_when_objects_of_another_kind_appear` — layer 4 UI — fakes: recorded test bridge through `mountRenderer` — a gate and a post are drawn at the same boxes before and after two stones are added (CP-554, Example 1).
- `the_farthest_post_going_moves_no_other_post` — layer 4 UI — fakes: recorded test bridge through `mountRenderer` — with posts "P1", "P2", "P3", dropping "P3" leaves "P1" and "P2" where they stood (CP-554, Example 2).
- `every_foot_lies_below_the_horizon_with_forty_of_each_kind` — layer 4 UI — fakes: recorded test bridge through `mountRenderer` — in the wide-window block, 40 stones, 40 gates and 40 posts all stand with their bottom edge below the horizon (CP-555).
- `the_water_lines_are_a_2px_stroke_every_46px` — layer 4 UI — fakes: recorded test bridge through `mountRenderer` — read from the lines element's computed gradient: a 2px stroke in every 46px (CP-546).
- `the_water_reaches_the_scenes_bottom_and_right_edges` — layer 4 UI — fakes: recorded test bridge through `mountRenderer` — the water's box reaches the scene's bottom and right edges (CP-547).
- `the_two_nearest_stones_and_their_ball_lie_clear_of_the_parts_the_header_and_the_trail_band` — layer 4 UI — fakes: recorded test bridge through `mountRenderer` — in the 1440 by 900 and 1280 by 800 blocks, stones 1 and 2 and the ball, with its top raised by its 36px hop, lie wholly clear of the parts, the header and the trail band (CP-557).
- `each_plate_lies_clear_of_the_parts_and_the_header_at_rest` — layer 4 UI — fakes: recorded test bridge through `mountRenderer` — in the same two blocks, at the unturned pose, each plate lies wholly clear of every part and the header (CP-552).

*`web/tests/ui/motion.test.ts` — existing tests that change:*

- `an_attached_scene_runs_each_marked_recurring_motion_without_end` — layer 4 UI — fakes: none, the controller blocks build their elements directly — modified: it drops the two cloud periods and gains the timing of each new kind: duration 6000 with ease-in-out, 140000 linear and 90000 linear, all with `Infinity` iterations (CP-558).
- `stopping_cancels_every_animation_and_leaves_each_element_at_rest` — layer 4 UI — fakes: recorded test bridge through `mountRenderer` in the wired-page block — modified: `sceneWithEveryMotion` drops its two drift boxes and gains one box each marked `swell`, `sweep` and `spin`, and the count is at least 10: turn, water, ball, lantern, swell, sweep, spin, two entrances and a rise (CP-559).
- `starting_again_restarts_the_recurring_motions_and_replays_nothing` — layer 4 UI — fakes: none — modified: it expects 6 restarted recurring motions, not 5.
- `the_background_keeps_moving_for_each_of_the_four_waiting_kinds_and_stops_under_pause_or_reduced` — layer 4 UI — fakes: recorded test bridge through `mountRenderer` — modified: `EVERY_KIND` is `["hop", "spin", "sweep", "swell", "swing", "travel"]` and `busyScene()` draws a gate so the sun group runs in the wired tests (CP-563).
- `no_keyframe_holds_a_colour_and_only_the_entrance_holds_opacity` — layer 4 UI — fakes: none — modified: it covers the new kinds through `sceneWithEveryMotion` (CP-558).
- `pausing_mid_motion_leaves_every_element_where_reduced_motion_draws_it` — layer 4 UI — fakes: recorded test bridge through `mountRenderer` — modified: it covers the new kinds through its `[data-motion]` boxes (CP-559).
- `controls_act_and_the_focus_ring_stays_visible_during_the_entrance_a_rise_and_the_turn` — layer 4 UI — fakes: recorded test bridge through `mountRenderer` — modified: at each press the sun's, rays' and ring's animations are running, with the control's result on screen and the focus ring unobscured (CP-563, NFDR QC-13).

*`web/tests/ui/motion.test.ts` — new test:*

- `an_element_marked_drift_starts_nothing` — layer 4 UI — fakes: none, the controller blocks build their elements directly — an element marked `drift` inside an attached scene starts no animation (design § 3 Sub-job A).

*`web/tests/e2e/look-and-read.spec.ts` — changed expectations, layer 5 end-to-end, fakes: none (the built app against the committed scripted server):*

- `the_scene_draws_the_change_in_flight_from_near_to_far` — modified: `objectsOnTheWater` leaves plates out of its selector as well as marks, so it still reads stones, gates and posts, and `kindsDrawn` expects `["sky", "rays", "ring", "sun", "water", "horizon", "stone", "stone", "gate", "plate", "post"]` in document order, keeping the near-to-far assertions (CP-540, CP-561).
- `with_read_journey_withdrawn_the_scene_is_water_sky_and_horizon_only` — modified: `kindsDrawn` expects `["sky", "water", "horizon"]`, which is the empty scene's drawn order (CP-540).

#### Held by review

- The positions are written through the CSSOM, not as a `style` attribute written as text (the content security policy allows none) — the CSSOM and an attribute serialise alike, so no test tells them apart; read the diff for `style.setProperty` and for no `setAttribute("style", …)` or `cssText`.
- The plate's text goes in as `textContent` through `makeElement`'s text argument and the scene writes no `innerHTML`, `outerHTML`, `insertAdjacentHTML`, `document.write` or `eval` — the markup test and the layer 6 architecture tests catch a use; read the diff to confirm none was added (CP-564, NFDR QC-18).
- `createScene` stays within the 50-line function budget and `scene.ts` within 400 lines — `quality_gates.md` measures but does not fail on size; read the diff.
- The pointer-turn part of CP-552, the 3 to 1 contrast of every stone and ball against the water, the strokes passing it and its cast shape (CP-569), the plane's fractions against the reference (CP-556), the pixel check of the water at the bottom and right edges (CP-547), and the screenshots QA's scenarios take — these run in Behave's browser way in, `behave .behave`, at the close (CP-568). Nothing in this task's gate asserts them.

#### Implement

Infer from failing tests.

# Hint:
Motion: `swell` keyframes run 1 → 1.035 → 1, so a cancel lands on rest. `sweep` and `spin` run 0deg → 360deg linear, where 360deg looks the same as rest. All three use the individual `scale` and `rotate` properties, never `transform`, which places the objects.

Scene: count each object's position among the view's objects of its kind in one pass over the view's order; sort and filter nothing. Put the plate's text in through `makeElement`'s text argument. The sun group and the plane are taken out of the DOM by the scene itself when the scene holds no object, the way a dropped object already is, because the `arrange` helper in `element.ts` moves children into place and removes none. Keep `createScene` short by moving the sun group, the plane and the plate into small named functions.

Stylesheet, the water plane: centre it left to right, with its near edge a fixed distance above the window's bottom, clear of the trail band, about 200px; the trail band's top is near 100vh − 158px at both wide sizes, and the nearest-stones scenario confirms the value. Its depth comes from the window height so its far edge lands just below the horizon: on a plane tilted 64 degrees about its near edge, a point d along the plane rises d·cos 64° (0.4384·d), and it projects onto the horizon exactly when it rises (70vh − near-edge offset), so the depth is (70vh − 200px − about 8px margin) / 0.4384, held at least 0. That is about 962px at 900 high and 803px at 800 high. Its width is 0.875 of its depth, the reference's 1400 to 1600. Tilt it with `rotateX(64deg)` about its near edge, give it the scene's existing 1100px perspective as a direct child of the scene, and keep `transform-style: preserve-3d`, so nearer objects are drawn over farther ones by depth and no `z-index` is needed. It draws no ground of its own. An object stands at (`--scene-x` × width, `--scene-y` × depth).

Stylesheet, objects on the plane (sizes are the reference's, `project-view-running.html` lines 31, 36–46, 62–64): stone 124 by 78, round, centred on its place, flat, filled {colors.ink}, cast shape `0 16px 0 -2px` {colors.water-shade}; a running stone filled {colors.paper} with an unbroken 4px {colors.ink} ring drawn before the cast shape; the stone keeps `preserve-3d` so its ball can stand. Upright objects (gate, post, ball) put their foot on their place and counter-rotate with `rotateX(-64deg)` about the foot, as the reference's `.up` does. Gate 320 by 210: ink legs 14 by 200, 16px in from each side; a {colors.primary} beam 16px high at top 8, reaching 14px past each leg, with a 3px ink outline and a 5px corner; an ink bar 8px high at top 46, 24px in from each side; lanterns 24 by 34 inside a 3px ink outline, filled {colors.finish}, 5px corner, at top 56, 62px in from each side, turning about their top edge. Plate: centred between the legs at top 108, no wider than the 260px between the legs, growing downward as it wraps; DESIGN's `scene-label` ({colors.paper} ground, {colors.ink} text, 2px ink outline, 4px 4px zero-blur ink shadow, 8px corner, padding 4px 12px, the Space Grotesk stack ending in `system-ui, sans-serif`, {typography.scene} 1.25rem weight 500 line height 1.2, centred text), wrapping normally and never `nowrap`, an ellipsis or `overflow: hidden`. Post 7 by 74, ink, square top corners, with a {colors.paper} cap 19 by 22 inside a 3px ink outline (25 by 28 overall) and a 5px corner, centred on the post's top. Ball 30 by 30 inside a 3px ink outline, {colors.primary}, its foot 30px farther than its stone's centre, upright.

Stylesheet, sun, ring, rays, water lines: each centred on (50%, 30%) of the scene with a negative margin, not a transform, so the motion's `rotate` or `scale` on the inner element is the only transform. Sun 350px, {colors.finish}, 2px ink outline. Ring 470px, 3px dashed ink, round. Rays a round element at least 2600px and 150vmax across, holding a repeating conic gradient of {colors.rays} from 0 to 4.5deg and transparent from 4.5 to 10deg, hard stops only; the water, drawn after them, covers them below the horizon. Water lines: the same plane and mask as today, a stroke from 44px to 46px in every 46px, so 2px wide.

#### Verification gate

Run this task's own tests and the quality gates: `(cd products/ka-desk/web && pnpm exec vitest run tests/ui/scene.test.ts tests/ui/motion.test.ts tests/ui/reflow-and-contrast.test.ts tests/ui/reduced-motion.test.ts tests/ui/change-marks.test.ts tests/ui/renderer.test.ts tests/architecture && pnpm exec playwright test tests/e2e/look-and-read.spec.ts tests/e2e/no-network.spec.ts && pnpm exec oxfmt --check && pnpm exec oxlint --type-aware --deny-warnings && pnpm exec tsc --noEmit)`, with `tests/ui/scene-motions.test.ts` added to the Vitest paths where the task creates it. Never the card's whole `Test command:` — the whole suite runs once, at the close.

Pass criteria: this task's tests pass; the files that must pass with every assertion unchanged (`reflow-and-contrast.test.ts`, `reduced-motion.test.ts`, `change-marks.test.ts`, `renderer.test.ts`, the architecture tests and `no-network.spec.ts`) pass as they are; and the three quality gates report nothing.
