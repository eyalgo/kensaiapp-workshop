# Change Design — Draw the approved scene

**Date:** 2026-12-23
**Category:** feature
**Behaviour:** changing
**Publishes text:** no
<!-- Decided by the CP-438 test: does this change put text in front of a person to read? The only words the scene gains are each gate's station name on its plate, exactly as the server gives it (CP-551, Locked Answers Gap 2). The product writes no new string, so there is nothing for the content step to write. -->
**Needs a plan:** yes — the build crosses two parts and the stylesheet (`motion-controller`'s recurring motions, `view-renderer`'s placement module, and `view-renderer`'s scene with its stylesheet rules), with an ordering edge and an atomic-landing edge between them.
<!-- Decided by the owner's test of 2026-11-21: `yes` when the build has to be ordered across several parts or layers, `no` when this design already says plainly what to build. -->
**Language resolution:** TypeScript — step 1, project card `Languages:` — `<CORE>/doctrine/engineering/languages/typescript/README.md`, every routed concern file read (conventions, layout, testing, quality gates, errors and logging, toolchain, environment); Rust — step 1, project card `Languages:` — `<CORE>/doctrine/engineering/languages/rust/README.md`, opened, and no Rust file is touched by this change.

---

## 1. Change Summary

The scene behind the project view is redrawn to DESIGN version 8 and the approved running reference. Three new scene objects stand behind everything else: the rays, the dashed sun ring and the sun. They are drawn only while the view's scene holds an object (CP-540, CP-541). The clouds and the road go (CP-544, CP-545). Every stone, gate and post now lies inside one **water plane**, an element tilted 64 degrees. Each object is placed on that plane by its kind and its position among the objects of that kind, so one object appearing or going moves no other (CP-554). A new view module holds that placement: the reference's thirteen stone places, its one gate place and its four post places, and a bounded rule for further objects (CP-555, CP-556). The gate, the post, the running stone and the ball are redrawn to the reference, and each gate gains one opaque plate showing its name (CP-548 to CP-553, CP-569). The water lines thin to 2px (CP-546). The motion module gains three recurring motions, the sun's swell, the rays' turn and the ring's turn, and loses the clouds' drift (CP-558, CP-559, CP-563). Only the web package changes. The core, the bridge and the Tauri app are untouched, and the view's scene record is read as it is today.

---

## 2. Blast Radius

Placement by `products/ka-desk/docs/SDD.md` § 3. `view-renderer` (lives in `web`) owns "the static scene drawn from the view's scene record". That covers the new objects, the plate, the water plane and the placement rule, so all of them go in `web/src/view/` and `web/src/style.css`. `motion-controller` (lives in `web`) owns "the scene's effects", so the swell and the two turns go in `web/src/motion/` (SDD RN-23 draws the fence between the two parts). Every new piece of logic has an owning part. No placement needs an import that NFDR QC-8 or QC-9 forbids: the view imports the bridge's `SceneKind` type, which QC-8 allows, and the motion module imports nothing new.

| Module | Status | What changes |
|---|---|---|
| `web/src/view/` | Modified | **view-renderer — the scene.** `scene.ts` draws the sky, then the rays, the ring and the sun (only while the scene holds an object), then the water, the horizon, and the water plane (only while the scene holds an object), which holds the stones, gates and posts in the view's order. It gives each object its place from `placeOf`, counting the object's position among the view's objects of its kind. It gives each gate two legs, a beam, a bar, two lantern marks and one plate showing the gate's name as text. It gives each post a cap, and it marks a running stone. The cloud elements, the path element and the `--scene-place` and `--scene-count` properties are removed. **view-renderer — the placement rule.** New module `scene-place.ts` exports `placeOf(kind, position)`. `createScene` and `SceneControl` keep their signatures. |
| `web/src/style.css` | Modified | **view-renderer — the scene's look at rest.** Adds the `--rays` token. Adds rules for the rays, ring, sun, water plane, flat stone, light running stone, upright gate with legs, beam, bar, lanterns and plate, upright post with cap, and upright ball. The water lines become a 2px stroke every 46px. Removes the cloud rules, the path rule, the one-ground-line upright block and the `:nth-child(odd)` side rule. |
| `web/src/motion/` | Modified | **motion-controller — recurring motions.** `ambient.ts` gains the kinds `swell` (the sun), `sweep` (the rays) and `spin` (the ring), and loses `drift`. `recurring` loses its `index` parameter, which only the drift used. `timings.ts` gains `SUN_SWELL`, `RAYS_SWEEP` and `RING_SPIN`, and loses `CLOUD`. `index.ts` changes only the comment that lists the kinds on `attachScene`. `Motion` keeps its type. |
| `web/src/bridge/` | Unchanged | — The `Scene` type keeps `path`. The scene no longer reads it (Architect Review Notes, *The core's `path` flag*). |
| `web/src/logger.ts`, `web/src/main.ts`, `web/src/app-error.ts`, `web/src/font-stylesheet.ts` | Unchanged | — |
| `crates/ka-desk-core` (`domain`, `ports`) | Unchanged | — |
| `crates/ka-desk-app` (`adapters`, `entrypoints`, `main.rs`) | Unchanged | — |
| unit `web` | Modified | It already has its required architecture test (`web/tests/architecture/cycles.test.ts`: no import cycle, and an empty public-item list), so the change owes no new one. The new module is not re-exported from `web/src/view/index.ts`, so the public-item list stays empty. |

No transitive blast radius: `createScene`, `SceneControl` and `Motion` keep their signatures, and no module that imports `web/src/view/` or `web/src/motion/` changes.

**Files inside each part**

| Part | File | Job (one sentence, no "and") | Budget |
|---|---|---|---|
| view-renderer | `web/src/view/scene.ts` | Draws the scene behind the project view from the view's scene record. | 400 lines (TypeScript file budget). 117 at base, about 220 after. |
| view-renderer | `web/src/view/scene-place.ts` (new) | Gives a scene object's place on the water plane from its kind and its position among that kind. | 400 lines. About 70 after. |
| view-renderer | `web/src/style.css` | Draws every element of the page at rest. | None: CSS is no registered language. |
| motion-controller | `web/src/motion/ambient.ts` | Starts the scene's recurring motions on the elements the view marks. | 400 lines. 103 at base, about 105 after. |
| motion-controller | `web/src/motion/timings.ts` | Holds DESIGN's motion timings. | 400 lines. 30 at base, about 30 after. |
| motion-controller | `web/src/motion/index.ts` | Assembles the motion controller every animation starts through. | 400 lines. 65 at base, unchanged in size. |
| view-renderer | `web/tests/unit/scene-place.test.ts` (new) | Holds the placement rule to the reference's places and to its order bounds. | 800 lines (TypeScript test file budget). About 90 after. |
| view-renderer | `web/tests/ui/scene.test.ts` | Holds the drawn scene to what the view's scene record gives. | 800 lines. 378 at base, about 520 after. |
| motion-controller | `web/tests/ui/motion.test.ts` | Holds the motion controller's start, stop and restart on a real page. | 800 lines. **725 at base**, so 75 lines of room. The change ends at most about 735: the cloud-period assertions it removes pay for the timing assertions it adds. If a new assertion would take it past 800, that assertion goes in a new file, `web/tests/ui/scene-motions.test.ts`, never in this one. |
| view-renderer | `web/tests/e2e/look-and-read.spec.ts` | Holds the first slice's look end to end through the built app. | 800 lines. 446 at base, about 450 after. |

---

## 3. Sub-jobs

The change touches two modules, `web/src/view/` and `web/src/motion/`, plus the stylesheet. Inside `web/src/view/` it is cut below module granularity, because the module holds two independent seams with an ordering edge between them: the placement rule (`scene-place.ts`) has no dependency, and the scene (`scene.ts`) calls it. The stylesheet is not a TypeScript module. It is `view-renderer`'s look at rest, and it goes with the scene in Sub-job C (Architect Review Notes, *Sub-job shape*).

### Sub-job A — `web/src/motion/` (recurring motions)
**Scope:** Add the kinds `swell`, `sweep` and `spin` to the recurring motions, remove `drift`, and move the timings to `timings.ts`. Nothing else in the motion module changes.
**Exposes:** The motion-kind contract the view marks elements with, as the value of `data-motion` on an element inside the scene:
- `swell`: `scale` from 1 to `SUN_SWELL.scale` (1.035) and back to 1, over `SUN_SWELL.durationMs` (6000), ease-in-out, without end.
- `sweep`: `rotate` from 0deg to 360deg, over `RAYS_SWEEP.durationMs` (140000), linear, without end.
- `spin`: `rotate` from 0deg to 360deg, over `RING_SPIN.durationMs` (90000), linear, without end.
- `travel`, `hop` and `swing` are unchanged. `drift` is no longer a kind, and an element marked `drift` starts nothing.

Each motion changes only `scale` or `rotate`, never `transform`, a colour or an opacity. A cancel at any moment leaves the element where the stylesheet draws it: scale 1, unturned (CP-558, CP-559). `createAmbient` and `Motion` keep their signatures.
**Depends on:** none

### Sub-job B — `web/src/view/scene-place.ts` (the placement rule)
**Scope:** The new module, and nothing else.
**Exposes:**
- `type ScenePlace = { readonly x: number; readonly y: number }`. These are shares of the water plane: `x` across its width from its left edge, and `y` down its depth from its far edge, so 0 is the far edge and 1 the near edge. For a stone the place is its centre. For a gate or a post it is its foot.
- `placeOf(kind: SceneKind, position: number): ScenePlace`. `position` is a whole number from 0: the object's index among the view's objects of that kind, counted from the first given. The contract:
  1. **Reference places.** Stone positions 0–12 are the running reference's thirteen stone places, nearest first. Gate position 0 is its gate place. Post positions 0–3 are its four post places. Each is the reference's coordinate over its 1400 by 1600 plane: a stone's `left`, `top` (lines 102–117); the gate's and the posts' `left`, `1600 − bottom` (lines 124–140). Nearest first, the stones are (500, 1560), (560, 1460), (610, 1340), (670, 1258), (740, 1176), (800, 1094), (820, 1012), (780, 930), (710, 848), (640, 766), (600, 684), (640, 602), (710, 520). The gate is (740, 430). The posts are (670, 330), (630, 250), (660, 170), (710, 90). This is the same table as QA's `REFERENCE_STONES`, `REFERENCE_GATE` and `REFERENCE_POSTS`.
  2. **Pure.** The result depends on `kind` and `position` alone (CP-554).
  3. **Strictly farther within a kind.** For every kind, `y` falls strictly as `position` rises, for every position (CP-555).
  4. **Kinds banded by depth.** Every stone's `y` is above every gate's, and every gate's `y` is above every post's, for every pair of positions. Every `y` is above 0, so every foot lies on the plane, and the plane lies below the horizon (Sub-job C) (CP-555).
  5. Every `x` lies strictly between 0 and 1.
**Depends on:** none

### Sub-job C — `web/src/view/scene.ts` with the scene rules of `web/src/style.css` (the drawn scene)
**Scope:** The scene's elements and their look, as § 2 states. The DOM contract below is also the one QA's scenarios read (`.behave/features/approved_scene.py`, items 1 to 3, and `motion_page.py`, items 1 and 2).
**Exposes:** No code interface. It changes nothing a caller of `createScene` sees. The scene element's children, back to front:
1. `sky` (`data-scene-object="sky"`), as today.
2. While the scene holds an object: `rays` (`data-scene-object="rays"`), holding one element marked `data-motion="sweep"`; then `ring` (`data-scene-object="ring"`), holding one marked `spin`; then `sun` (`data-scene-object="sun"`), holding one marked `swell`. Each object holds its moving element, so the object keeps its place. None of them carries text.
3. `water` (`data-scene-object="water"`) with its lines element marked `travel`, as today.
4. `horizon` (`data-scene-object="horizon"`), drawn after the water so that its ink line shows over the sea's top edge.
5. While the scene holds an object: the **water plane**, an element with no `data-scene-object` attribute, holding the stones, gates and posts in the view's order. Each placed object carries `--scene-x` and `--scene-y` (its `ScenePlace`) as custom properties set through the CSSOM, never as a `style` attribute written as text. Inside the objects:
   - A stone (`data-scene-object="stone"`, `data-scene-for` = name) lies flat on the plane. A stone the view marks running carries a running class, and holds its ball mark (`data-scene-object="mark"`, `data-scene-mark="ball"`, `data-scene-for` = name), whose moving element is marked `hop`.
   - A gate (`data-scene-object="gate"`, `data-scene-for` = name) holds two legs, a beam, a bar, its two lantern marks (each `data-scene-mark="lantern"`, moving element marked `swing`) and one plate.
   - The plate is `data-scene-object="plate"` with `data-scene-for` = the gate's name, and the name as its text. The plate element carries its own ground, outline, shadow, corner and text.
   - A post (`data-scene-object="post"`, `data-scene-for` = name) holds its cap.

When the scene holds no object, the rays, ring, sun and water plane are taken out of the DOM, not hidden. A removed element's endless animation is then cancelled by `ambient`'s existing clean-up, and none runs on an element that is not drawn (CP-540). Kept objects keep their nodes by key, as today. A kept gate whose name changed gets the new name on its plate.
**Depends on:** Sub-job B (`placeOf` and `ScenePlace`). It marks elements with Sub-job A's kind names as fixed above, through a string contract rather than an import.

**Build sequence:**
```
Parallel start: Sub-job A, Sub-job B
After B: Sub-job C
```
Atomic-landing edge: **A + C — no green point between them.** A stops starting `drift`, which the scene still marks until C, so the wired-page motion tests that expect every recurring kind of a drawn scene fail after A alone. C marks `swell`, `sweep` and `spin`, which only A starts, so the same tests fail after C alone.

---

## 4. Code Strategy

| Sub-job / change | Hint |
|---|---|
| A — `ambient.ts`, `timings.ts`: `swell`, `sweep`, `spin`; drop `drift` | `swell` keyframes run 1 → 1.035 → 1, so a cancel lands on rest. `sweep` and `spin` run 0deg → 360deg linear, where 360deg looks the same as rest. All three use the individual `scale` and `rotate` properties, never `transform`, which places the objects. |
| B — `scene-place.ts`: the placement rule | The reference table is one data constant per kind, as fractions (x / 1400, y / 1600). **Past the reference's last place** of a kind, the m-th further object (m ≥ 1) moves from that last place toward a limit by the share m / (m + 12). That share is bounded, so the band ordering holds for any count. Its steps also shrink slowly enough that 40 posts still differ by a visible fraction of a pixel. Limits: **stones** toward (0.529, 0.29), the gate's across-position and a depth between stone 13 (0.325) and the gate (0.269). **Gates** toward depth 0.225, between gate 1 (0.269) and post 1 (0.206). Their across-position alternates by 0.2 of the width either side of gate 1's 0.529, the second gate to the left and the third to the right, so a further gate's plate does not stand behind the first. **Posts** toward (0.507, 0.015), the fourth post's across-position and a depth just inside the far edge. |
| C — `scene.ts`: elements, placement, plate | The scene counts each object's position among the view's objects of its kind in one pass over the view's order. It sorts and filters nothing. The plate's text goes in through `makeElement`'s text argument, so it lands as `textContent`. The sun group and the plane are put in or taken out with `arrange`, in the same pass that arranges the objects. |
| C — `style.css`: the water plane | The plane is centred left to right. Its near edge stands a fixed distance above the window's bottom, clear of the trail band: **about 200px**. The trail band's top is near 100vh − 158px at both wide sizes, and CP-557's scenario confirms the value. Its **depth** comes from the window height, so its far edge lands just below the horizon. On a plane tilted 64 degrees about its near edge, a point d along the plane rises d·cos 64° (0.4384·d), and it projects onto the horizon exactly when it rises (70vh − near-edge offset). So the depth is (70vh − 200px − about 8px margin) / 0.4384, held at least 0. That is about 962px at 900 high and 803px at 800 high. Its **width** is 0.875 of its depth, the reference's 1400 to 1600. It is tilted with `rotateX(64deg)` about its near edge, takes the scene's existing 1100px perspective as a direct child of the scene, and keeps `transform-style: preserve-3d`, so nearer objects are drawn over farther ones by depth and no `z-index` is needed. It draws no ground of its own. An object stands at (`--scene-x` × width, `--scene-y` × depth). |
| C — `style.css`: objects on the plane | Sizes are the reference's (`project-view-running.html` lines 31, 36–46, 62–64). **Stone**: 124 by 78, round, centred on its place, flat. Fill {colors.ink}, cast shape `0 16px 0 -2px` {colors.water-shade}. A running stone is filled {colors.paper} with an unbroken 4px {colors.ink} ring drawn before the cast shape. The stone keeps `preserve-3d` so its ball can stand. **Upright objects** (gate, post, ball) put their foot on their place and counter-rotate with `rotateX(-64deg)` about the foot, as the reference's `.up` does. **Gate**: 320 by 210. Ink legs 14 by 200, 16px in from each side. A {colors.primary} beam 16px high at top 8, reaching 14px past each leg, with a 3px ink outline and a 5px corner. An ink bar 8px high at top 46, 24px in from each side. Lanterns 24 by 34 inside a 3px ink outline, filled {colors.finish}, 5px corner, at top 56, 62px in from each side, turning about their top edge. **Plate**: centred between the legs at top 108, no wider than the span between the legs (260px), growing downward as it wraps. It is DESIGN's `scene-label`: {colors.paper} ground, {colors.ink} text, 2px ink outline, 4px 4px zero-blur ink shadow, 8px corner, padding 4px 12px, the Space Grotesk stack ending in `system-ui, sans-serif`, {typography.scene} (1.25rem, weight 500, line height 1.2), centred text. It wraps normally and never uses `nowrap`, an ellipsis or `overflow: hidden`. **Post**: 7 by 74, ink, square top corners, with a {colors.paper} cap 19 by 22 inside a 3px ink outline (25 by 28 overall) and a 5px corner, centred on the post's top. **Ball**: 30 by 30 inside a 3px ink outline, {colors.primary}, its foot 30px farther than its stone's centre, upright. |
| C — `style.css`: sun, ring, rays, water lines | Each is centred on (50%, 30%) of the scene with a negative margin, not a transform, so the motion's `rotate` or `scale` on the inner element is the only transform. **Sun**: 350px, {colors.finish}, 2px ink outline. **Ring**: 470px, 3px dashed ink, round. **Rays**: a round element at least 2600px and 150vmax across, so they reach every edge of a wide window. It holds a repeating conic gradient of {colors.rays} from 0 to 4.5deg and transparent from 4.5 to 10deg, hard stops only. The water, drawn after them, covers them below the horizon. **Water lines**: the same plane and mask as today, a stroke from 44px to 46px in every 46px, so 2px wide. |
| C — `scene.ts`: the sun group's presence | None |

---

## 5. Test Additions

`mountRenderer` (`web/tests/ui/support/renderer.ts`) hands the renderer its recorded test bridge, as every layer-4 file does today. That bridge is the only collaborator a scene test fakes.

| Sub-job | Test file | Layer | Fakes handed in | What to add / modify |
|---|---|---|---|---|
| B | `web/tests/unit/scene-place.test.ts` (new) | 1 — Unit | none: a pure function | (1) Stone 0–12, gate 0 and post 0–3 return the reference's fractions exactly (CP-556). (2) The same `(kind, position)` gives the same place on every call (CP-554). (3) For each kind, `y` falls strictly over positions 0–59 (CP-555). (4) Over 60 positions of each kind, the smallest stone `y` is above the largest gate `y`, the smallest gate `y` is above the largest post `y`, and every `y` is above 0 (CP-555). (5) Every `x` lies inside (0, 1). (6) Gates 1 and 2 stand on opposite sides of gate 0. |
| C | `web/tests/ui/scene.test.ts` | 4 — UI | the recorded test bridge, through `mountRenderer` | **Modify, as Locked Answers Gap 12 says.** `FIXED` loses `path`. `the_objects_come_in_the_given_order_…` and `a_newer_view_updates_the_objects_in_place_by_key` stop reading `--scene-place` and `--scene-count`, and keep the order, kind, name and kept-node assertions. `the_path_element_is_hidden_…` becomes `no_road_is_ever_drawn`: no path element, and no element under the plane that paints a ground (CP-545). `the_scene_shows_no_text` becomes `the_scenes_only_text_is_each_gates_name_on_its_plate` (CP-561). `every_scene_draws_at_least_one_cloud_…` becomes `no_scene_draws_a_cloud`, with and without objects (CP-544). `clouds_and_marks_hold_nothing_focusable_…` and `each_moving_element_sits_inside_its_scene_object_…` drop the clouds and drift, and gain sun → `swell`, rays → `sweep`, ring → `spin` (CP-560, CP-563). `a_station_name_holding_markup_adds_no_element` also asserts that the plate's text equals the markup string and that no `img` is added (CP-564). **Add:** `the_sun_rays_and_ring_are_drawn_only_while_the_scene_holds_an_object`. With `sceneOf()` there is no sun, rays, ring or plane. With one gate all four are drawn, and dropping the gate removes them again (CP-540, CP-541). `the_scene_draws_rays_ring_sun_water_horizon_then_the_plane_from_back_to_front`: the children's order (CP-543, CP-542). `the_sun_is_a_finish_disc_with_a_2px_ink_outline_centred_on_the_horizon`: computed colours and outline, and the centre within 1px of the horizon's middle (CP-541). `the_ring_is_a_dashed_ink_circle_larger_than_the_sun` (CP-543). `each_gate_carries_one_plate_with_its_name_between_its_legs_below_its_lanterns`: the plate's computed paper ground, ink text and 2px ink outline, the `4px 4px 0px` ink shadow, the 8px corner and the Space Grotesk stack (CP-551). `a_long_name_wraps_whole_at_the_same_text_size`, at 255 characters (CP-552). `the_gate_has_ink_legs_a_blue_beam_and_yellow_lanterns_with_3px_ink_outlines` (CP-550). `a_running_stone_is_light_with_an_ink_ring_and_another_stone_is_ink`: a fixture with `running: false` reaches the dark stone the browser way in cannot (CP-548, CP-569). `the_ball_is_blue_with_a_3px_ink_outline` (CP-549). `the_post_and_its_cap_have_the_reference_sizes`: body `offsetWidth` 7 by `offsetHeight` 74, cap 25 by 28, square top (CP-553). `stones_gates_and_posts_lie_inside_one_plane_tilted_64_degrees` (CP-548, CP-550). `an_object_keeps_its_box_when_objects_of_another_kind_appear` (CP-554, Example 1). `the_farthest_post_going_moves_no_other_post` (CP-554, Example 2). `every_foot_lies_below_the_horizon_with_forty_of_each_kind` (CP-555, in the wide-window block). `the_water_lines_are_a_2px_stroke_every_46px`, from the lines element's computed gradient (CP-546). `the_water_reaches_the_scenes_bottom_and_right_edges` (CP-547). In the 1440 by 900 and 1280 by 800 blocks: `the_two_nearest_stones_and_their_ball_lie_clear_of_the_parts_the_header_and_the_trail_band`, with the ball's top raised by its 36px hop (CP-557), and `each_plate_lies_clear_of_the_parts_and_the_header_at_rest` (CP-552 at the unturned pose). **Kept unchanged:** `each_object_stands_strictly_higher_than_the_one_before_it`, `forty_posts_still_rise_strictly`, `every_drawn_element_of_the_scene_lies_inside_an_object`, `a_click_on_a_scene_object_…`, `a_lost_line_and_old_marks_move_no_scene_object` and the hidden-and-unfocusable tests (CP-555, CP-560, CP-561). |
| A, C | `web/tests/ui/motion.test.ts` | 4 — UI | the recorded test bridge, through `mountRenderer`, in the wired-page block. None in the controller blocks, which build their elements directly | **Modify, as Gap 12 says.** `sceneWithEveryMotion` drops its two drift boxes and gains one box each marked `swell`, `sweep` and `spin`. `an_attached_scene_runs_each_marked_recurring_motion_without_end` drops the two cloud periods and gains the timing of each new kind: duration 6000 with ease-in-out, 140000 linear and 90000 linear, all with `Infinity` iterations (CP-558). `stopping_cancels_every_animation_…` counts at least 10, not 9: turn, water, ball, lantern, swell, sweep, spin, two entrances and a rise. `starting_again_restarts_…` expects 6, not 5. `EVERY_KIND` becomes `["hop", "spin", "sweep", "swell", "swing", "travel"]`, and `busyScene()` draws a gate, so the sun group runs in the wired tests and in the four-waiting-kinds test (CP-563). `no_keyframe_holds_a_colour_and_only_the_entrance_holds_opacity` covers the new kinds through `sceneWithEveryMotion` (CP-558). **Add to** `controls_act_and_the_focus_ring_stays_visible_during_the_entrance_a_rise_and_the_turn`: at each press, the sun's, rays' and ring's animations are running (CP-563, NFDR QC-13 "controls and visible focus during effects"). `pausing_mid_motion_leaves_every_element_where_reduced_motion_draws_it` covers the new kinds through its `[data-motion]` boxes (CP-559). The file ends within 800 lines (§ 2). |
| C | `web/tests/e2e/look-and-read.spec.ts` | 5 — End-to-end | none: the built app against the committed scripted server, as today | `objectsOnTheWater` leaves plates out of its selector as well as marks, so it still reads stones, gates and posts. `the_scene_draws_the_change_in_flight_from_near_to_far` expects `["sky", "rays", "ring", "sun", "water", "horizon", "stone", "stone", "gate", "plate", "post"]` in document order. `with_read_journey_withdrawn_…` expects `["sky", "water", "horizon"]`. Both keep their order and near-to-far assertions (Gap 12; CP-540, CP-561). |
| C | `web/tests/ui/reflow-and-contrast.test.ts` | 4 — UI | the recorded test bridge | No change. `every_text_of_the_project_view_stands_on_an_opaque_panel_or_plate_never_on_the_scene` draws a gate, so it now checks the plate's text against its paper ground. Until now no scene text existed for it to check (CP-551). |
| A, C | `web/tests/architecture/*.test.ts` | 6 — Architecture | none | No change. `animate(` appears only under `motion/`; no `innerHTML`, `outerHTML`, `insertAdjacentHTML`, `document.write` or `eval`; no framework or `webgl`; the import rules; no cycle; an empty public-item list (CP-563, CP-564, CP-565). No unit is created, and the touched unit already has its architecture test. |
| — | `.behave/features/*.feature` | 7 — Acceptance | — | QA's red scenarios, committed at 432c009b, are the acceptance bar. The build does not edit them (CP-568). |

**What the change stops proving.** Each retired assertion, with what re-proves its clause or the statement that the clause is gone:
- The cloud assertions in `scene.test.ts` and `motion.test.ts` (drawn above the horizon, drift periods): the clause is gone by DESIGN RN-14. `no_scene_draws_a_cloud` proves its replacement, CP-544.
- `the_path_element_is_hidden_unless_the_view_says_there_is_a_path`: the clause is gone. `no_road_is_ever_drawn` proves CP-545.
- The `--scene-place` and `--scene-count` reads: the clause "each object is told its place in the order" is replaced by CP-554. The two place tests in `scene.test.ts` and items (2) to (4) of the unit test re-prove it.
- `path` in `FIXED` and in the e2e `kindsDrawn`: the clause is gone (CP-545).

**Examples and rule-implied edges.** Each Example of the spec, and each edge its Rules imply, maps to a row of the table:
- CP-540, both Examples: `the_sun_rays_and_ring_are_drawn_only_while_…` and the e2e withdrawal test. The edge "the server is lost with nothing held" is covered by the same test's `sceneOf()` case, since the core gives no objects then (spec Verified Claims, CP-540).
- CP-541 to CP-543: the sun, ring and order rows.
- CP-544: `no_scene_draws_a_cloud`.
- CP-545: `no_road_is_ever_drawn`.
- CP-546: the water-lines row and `motion.test.ts`'s travel timing, kept.
- CP-547: the water-edges row.
- CP-548, both stones: the running and dark stone row.
- CP-549: the ball row and the existing ball-mark tests.
- CP-550: the gate row and `each_gate_carries_lantern_marks_naming_it`.
- CP-551: the plate row.
- CP-552: the long-name row and the plate-clear row at rest; the pointer-turn part is Behave's.
- CP-553: the post row.
- CP-554, both Examples: the two place tests.
- CP-555, 40 posts and one gate: `forty_posts_still_rise_strictly` with the 40-of-each feet row. The empty edge: `an_empty_scene_holds_no_stone_gate_or_post`.
- CP-556: unit item (1). The plane fractions are Behave's.
- CP-557: the nearest-stones row.
- CP-558: the timing row.
- CP-559: the stopping, restart and mid-motion tests.
- CP-560: the kept hidden-and-unfocusable tests.
- CP-561: the order test and `a_lost_line_…`, kept.
- CP-562: the change-marks and renderer files, unchanged and passing.
- CP-563: the controls-and-focus addition and `EVERY_KIND`.
- CP-564: the markup test.
- CP-565: the architecture files.
- CP-566: `no-network.spec.ts`, unchanged, now with a plate drawn, and the plate's font-stack assertion.
- CP-567: Behave, plus the existing live-update tests.
- CP-568: the card's `Test command:` and `behave .behave`.
- CP-569: the stone and ball rows.

---

## Testing the change from outside the code

The way in is **browser** (`products/ka-desk/docs/nfdr.md` § 9, `Behave way in: browser`), and QA has written the scenarios.
- The sun, its rays and its ring, drawn and moving, and stopped under pause and reduced motion. Reached through the browser: the scenarios in `ka_desk_draws_the_sun_its_rays_and_its_ring.feature` and `ka_desk_sets_the_scene_moving.feature` find `data-scene-object` = `sun`, `rays` and `ring`. They read each one's `scale` and `rotate` over 6.5 seconds, and its pose after "Pause motion" and after reduced motion.
- No cloud and no road, and the gate with its plate, the post and the running stone with its ball. Reached through the browser: `ka_desk_draws_the_approved_gate_post_and_stones.feature` and `ka_desk_draws_the_scene_behind_the_project_view.feature` look at a screenshot of the scene alone, at the computed look of `data-scene-object` = `plate`, and at the post's parts.
- Each object's place on the water plane. Reached through the browser: `ka_desk_keeps_each_scene_object_in_its_place.feature` flattens the one element tilted 64 degrees for one look. It reads each object's place as a share of that plane, and notes the boxes before and after a reading adds or removes an object.
- The 2px water lines and the sea reaching the window's edges. Reached through the browser: `ka_desk_draws_the_water_at_the_approved_weight.feature` measures the strokes on the untilted lines plane and the pixels along the bottom and right edges.

---

## Records this change makes false

None — read `products/ka-desk/docs/adr/` (0001–0010 and the index), `nfdr.md` (§ 1 whole, § 9, the QC entries named in § 5), `fdr.md` (searched for the scene, road, path and cloud), and `SDD.md` § 3 (the parts, the units, the seams), with RN-23 and § 6 S-1. No sentence in them names clouds, a road or the stylesheet's placement. The `view-renderer` row, "the static scene drawn from the view's scene record", and the `motion-controller` row, "the scene's effects", stay true.

---

## Architect Review Notes

- **Design-stage reviews the records delegate here (Pre-flight sweep).**
  - **NFDR QC-2**, which this change triggers because it touches `web/src/view/`: **holds.** The scene draws the view's objects in the order given. It counts each object's position among its kind only to place it on the plane, and it draws the sun group and the plane only while the record holds an object. Both are drawing decisions made from the scene record. No journey fact is sorted, filtered or derived, and no word, mark or order the core sends is changed.
  - **QC-24: holds.** No dependency is added to `web/package.json` or any `Cargo.toml`.
  - **QC-25: holds.** No entry point is added.
  - **QC-31: holds.** No field is added to the view or the settings.
  - QC-14, QC-15 and QC-42 are not triggered, because no adapter or port is touched.
- **(b) One tilted water plane holds every stone, gate and post.** The spec states where objects stand (CP-554 to CP-557) but not how the scene is built to make that true. A single plane tilted 64 degrees, with each object placed by shares of it, gives CP-556 its measure. It is also the structure QA's contract item 3 reads. Its depth is set from the window height so that its far edge projects just below the horizon. Every foot is therefore below the horizon by construction, for any count (CP-555), not by a check on the objects actually drawn. The near edge sits above the trail band, so the two nearest stones stay clear of it (CP-557). The reference's own plane is 1600px deep with its near edge 60px below the window, which would put stones 1 and 2 under the trail band.
- **(b) The reference line is drawn at about 0.6 of its depth scale, and objects keep the reference's sizes.** Fitting the reference's line, stone 1 to post 4, between the trail band and the horizon leaves a plane about 960px deep at 900 high, against the reference's 1600. Object sizes stay the reference's, as CP-553 requires for the post. So consecutive stones, 124 by 78, overlap by up to about 30px of their depth, and the nearer one is drawn over the farther one. A smaller stone would be a DESIGN call, not this design's.
- **(b) How the line extends past the reference** (left to this run by CP-556): each kind moves toward its own limit by the share m / (m + 12). The limits sit between the kinds' bands, so CP-555's order holds for any count. Gates past the first alternate 0.2 of the plane's width to each side, so a second gate's plate is not hidden behind the first's and stays in the free middle band at 1440 wide.
- **(b) The plate uses DESIGN's `scene-label` component typography, {typography.scene} (20px, weight 500), not the reference's 30px station variant.** DESIGN allows the 30px variant but makes {typography.scene} the component's own. The plate's width is held to the 260px span between the legs. With these, a 255-character name wraps to about 11 lines, about 180px tall at the gate's depth, which stays inside the middle band at 1440 by 900 (CP-552). At 30px it would run to about 390px. The size is written in rem, by the stylesheet's own rule for type sizes.
- **(b) CP-552's clamp is met by placement, not by a new turn limit.** DESIGN says "Clamp pointer turn before a scene label could overlap a reading panel". Every plate stands near the scene's middle, where the 7-degree turn moves a point by at most about 15px. So the turn keeps its 7 degrees, and no clamp code is added.
- **(b) The sun group and the plane are put in and taken out of the DOM, not hidden.** CP-540 asks for no sun in an empty scene. Taking them out means no endless animation keeps running on an element that is not drawn, and the existing clean-up in `ambient` already cancels a removed element's animation.
- **(b) Paint order, back to front: sky, rays, ring, sun, water, horizon, plane.** The spec fixes rays, then ring, then sun, then every object (CP-543). The water must cover the lower halves (CP-541 to CP-543). The horizon moves after the water. Today it is drawn before the water, at the water's top edge, so the water covers it. Drawn after the water, its ink line shows over the sea's top edge, as the reference's sea border does, with the sun's centre on it.
- **(b) The running stone is filled {colors.paper}, with a 4px ink ring as its outline.** Locked Answers Gap 4 left the light token to this run. The reference's running stone (`.stone.cur`) is `#FBFBF6`, {colors.paper}, with a 4px ink ring. The ring is drawn before the cast shape, so it runs unbroken all round (CP-569).
- **(b) Sizes of the sun, ring and rays** (left to this run by CP-543): the reference's 350px sun and 470px ring with a 3px dash. The rays are at least 2600px, the reference's size, and at least 150vmax, so they reach the left, right and top edges of a window wider than about 2400px too (CP-542).
- **(b) Motion kind names.** `swell` (sun), `sweep` (rays) and `spin` (ring) follow the existing verbs `travel`, `hop` and `swing`. They avoid `turn`, which the scene element already carries for the pointer turn. `recurring` loses its `index` parameter, because only the drift's staggered periods used it.
- **(d) Sub-job shape.** Inside `web/src/view/`, the placement rule is its own sub-job, cut below module granularity, because `scene.ts` calls it, which is an ordering edge. The stylesheet is not a TypeScript module, so Step 3's one-sub-job-per-module rule cannot place it. It goes with `scene.ts` in Sub-job C because the elements and their look share no green point. QA's geometry and the layer-4 look tests need both.
- **(b) The core's `path` flag is left in the view record and is no longer read.** The core still sends `scene.path` (`crates/ka-desk-core/src/domain/scene.rs` line 23), and the bridge's `Scene` type still carries it. After this change the scene draws no road whatever it says (CP-545). Removing the field would change the core's view record, its serialisation doc-test and its Rust tests, and the bridge type with its fixtures, in another part and another language. The spec keeps this change to what the surface draws ("this change adds no reading and no field…"). A later change can remove the field. Nothing reads it, so it misleads no drawing.
- **(b) Example values in the plane's hint.** The near-edge offset (about 200px) and the 8px margin come from the stylesheet's layout of the trail band: its top is at 100vh − 250px + header + 6px + 14px. They are not a record's numbers. CP-557's and CP-555's scenarios are the check, and the developer may adjust the offset within "clear of the trail band, far edge below the horizon".
