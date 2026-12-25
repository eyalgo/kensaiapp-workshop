# Change Design — The header stands on plates, the right column stands straight, and the turned scene reaches every edge

**Date:** 2026-12-25
**Category:** feature
**Behaviour:** changing
**Publishes text:** no
<!-- No word is added or changed: the header's words, the change marks, the old mark and the motion words stay the core's, as they are today (CP-655). The state chip's kind is a value the page keys a look on, never text a person reads. -->
**Needs a plan:** yes — the build runs across three layers in order: the core gives the header state's kind, the bridge's types carry it, the view writes it on the state chip, and only then can the stylesheet's chips key on it.
**Language resolution:** Rust — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/rust/README.md` opened; TypeScript — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/typescript/README.md` opened

Every path below without a leading `system/` sits under the product's folder, `products/ka-desk/`.

---

## 1. Change Summary

The project view's frame takes the look `docs/DESIGN.md` version 10 rules for it, and one defect in the same frame is repaired.

1. **The header stands on plates.** The header and every element in it that is not a plate draw no ground. The product name stands on the paper product-name plate. The state stands on a state chip whose look follows the state's *kind*. The change mark, the old mark and the two motion words each stand on a plain chip of their own. The three buttons stay ordinary buttons. The kind is a rule about what ka-desk shows, so it comes from the core (ADR-0004; spec Locked Answers, Gap 3). The core's project view record gains a `state_kind` beside `state`. It is worked out from the same fact that picks the state's words, so the words and the kind cannot disagree. The bridge's types carry it, and the header writes it on the state chip for the stylesheet to key on. Everything else is stylesheet work.
2. **The right column stands straight.** The stylesheet drops the turn from "Where it stands". The left column's turn is untouched.
3. **The turned scene covers the window.** The turn stays on the whole scene element, exactly as `web/src/motion/turn.ts` puts it today, so the motion code does not change. Two stylesheet changes cover the window. First, the sky, the water and the horizon reach past the window's edges by a *bleed*, so the turned scene still reaches every edge. Inside the window they draw exactly what they draw today. Second, the scene element stops clipping to its own box, because a clip on a turned element turns with it and would cut the bleed back to today's gap. Behind the scene, the project view paints a still sky-and-water *backstop* fixed to the window. It never turns, so no turn at any window size can show the page's own ground. The bleed is what keeps the look seamless at every window up to 3840 by 2160 CSS pixels. The backstop is what makes the coverage hold by construction beyond that (§ Architect Review Notes, *How the scene covers the window*).

Modules affected (NFDR § 1.2): `crates/ka-desk-core` (`domain`), `web/src/bridge/`, `web/src/view/`, and the stylesheet `web/src/style.css`. `web/src/motion/`, `ka-desk-app` and `web/src/main.ts` do not change.

---

## 2. Blast Radius

New logic placed by the parts table (`docs/SDD.md` § 3): the header state's kind is "header priority … and renderable view records", which is `project-view`'s (`crates/ka-desk-core`). It is not `view-renderer`'s, whose *Must not own* includes "guessing state". Choosing the chip's look from the kind the view gives is drawing, which is `view-renderer`'s. No new piece of logic lands in `motion-controller`.

| Module | Status | What changes |
|---|---|---|
| `crates/ka-desk-core` — `domain` | Modified | `project-view`: a new closed set `StateKind` (`WaitingCount`, `WalkRunning`, `Other`), serialized in snake case (`"waiting_count"`, `"walk_running"`, `"other"`). It is declared beside the other project view records. `Body::ProjectView` gains `state_kind: StateKind`, always written, placed after `state`. `ProjectScreen` gains `state_kind`, worked out from the same `running` fact that picks the state's words: `WalkRunning` when the words are "Walk running", otherwise `Other`. Nothing produces `WaitingCount` today, because the core gives no count state (spec § Out of Scope). It is the kind a count takes when the core gives one (CP-635). `StateKind` is re-exported at the crate root with the other view records. The committed public-items list of the unit's architecture test (QC-47) gains the enum and the new field. The unit already has its architecture test, so none is owed. |
| `crates/ka-desk-core` — `ports` | Unchanged | — |
| `crates/ka-desk-app` | Unchanged | It serializes the view it is handed. Every test that unpacks `Body::ProjectView` uses a rest pattern (`..`), so a new field breaks none. |
| `web/src/bridge/` | Modified | `port.ts`: a string-literal union `StateKind` (`"waiting_count" \| "walk_running" \| "other"`), and the `project_view` body gains a required, read-only `state_kind: StateKind`. Type change only. |
| `web/src/view/` | Modified | `header.ts`: on each project view, writes the view's `state_kind` on the state element as a data attribute (through `dataset`, never as markup), beside the words it already writes. It sorts, filters and derives nothing (QC-2). `change-mark.ts` and `pause-control.ts` keep their code. Their elements are already the elements that become chips: the change mark's own element is the one that rises, and each motion word is its own element. |
| `web/src/style.css` | Modified | Three independent seams. **Header plates:** paper comes off `.header` and `.banner`. The banner takes DESIGN's header padding and draws no ground. The product-name heading becomes the `header-mark` plate. The state element becomes the state chip, its three looks keyed on the kind attribute. The change mark, the old mark and the motion words become plain chips. On the project view the heading's row of its own goes, so the plates run left to right in DESIGN's order and wrap whole. The palette's existing waiting colour enters the stylesheet as a custom property, used by the waiting chip alone. **Right column:** the `rotateY(-5deg)` and its origin come off `.part[data-part="stands"]`. **Scene cover:** the sky, the water and the horizon reach past the window by a bleed of 30% of the window's larger side, and never less than 160px. The water lines keep their place in the window inside the wider water. `.scene` no longer clips. `.project-view::before` paints the still backstop. |
| `web/src/motion/` | Unchanged | The turn stays on the scene element. The change mark's chip rises because the element `motion.rise` is handed is now the chip. |
| `web/src/main.ts`, `web/src/logger.ts`, `web/src/app-error.ts`, `web/src/font-stylesheet.ts` | Unchanged | — |

No transitive blast radius beyond the table. `ka-desk-app` reaches `ka-desk-core` only by serializing the view, and the web reaches the new field only through `port.ts`'s type. NFDR § 1.2's graph is unchanged: no import is added, and no module is added.

**Files inside each part**

| Part | File | Job (one sentence, no "and") | Budget |
|---|---|---|---|
| `project-view` | `crates/ka-desk-core/src/domain/view/project.rs` | Declares the record shapes the project view carries. | Rust file budget 400; 144 at base, about 165 after |
| `project-view` | `crates/ka-desk-core/src/domain/view.rs` | Declares the view the page draws, screen by screen. | Rust file budget 400; 183 at base, about 186 after |
| `project-view` | `crates/ka-desk-core/src/domain/project_screen.rs` | Builds the project view's header, title and parts from the held readings. | Rust file budget 400; 198 at base, about 210 after |
| `project-view` | `crates/ka-desk-core/src/domain/screen/project.rs` | Assembles the project view's body from the open project's screen. | Rust file budget 400; 84 at base, 85 after |
| unit `crates/ka-desk-core` (frame, no part) | `crates/ka-desk-core/src/domain.rs` | Re-exports the domain's public items at the crate's root. | Rust file budget 400; 36 at base |
| unit `crates/ka-desk-core` (frame, no part) | `crates/ka-desk-core/tests/architecture/core-public-items.txt` | Lists the unit's public items for the architecture test to compare. | none — not a registered language |
| `project-view` | `crates/ka-desk-core/src/domain/project_screen/tests/state_and_parts.rs` | Tests the project state, its old mark, the title, then the five parts in order. | Rust test file budget 800; 467 at base |
| `project-view` | `crates/ka-desk-core/src/domain/project_screen/tests/header_at_a_loss.rs` | Tests the header's words while the server is lost. | Rust test file budget 800; 169 at base |
| `project-view` | `crates/ka-desk-core/src/domain/view/tests.rs` | Tests how the view's records serialize. | Rust test file budget 800; 611 at base |
| `surface-bridge` | `web/src/bridge/port.ts` | Declares the typed contract the surface reaches the core through. | TypeScript file budget 400; 209 at base, about 212 after |
| `surface-bridge` | `web/tests/ui/support/fixtures.ts` | Builds the views the layer-4 tests draw. | TypeScript test file budget 800; 209 at base |
| `view-renderer` | `web/src/view/header.ts` | Draws the page's banner from the view's words. | TypeScript file budget 400; 106 at base, about 107 after |
| `view-renderer` | `web/src/style.css` | Styles every screen the page draws. | none — CSS is not a registered language; 971 lines at base |
| `view-renderer` | `web/tests/ui/header.test.ts` | Tests the banner's plates, buttons, chips and words. | TypeScript test file budget 800; 150 at base, about 260 after |
| `view-renderer` | `web/tests/ui/change-marks.test.ts` | Tests the change marks, the header's mark included. | TypeScript test file budget 800; 731 at base, about 760 after |
| `view-renderer` | `web/tests/ui/reflow-and-contrast.test.ts` | Tests reflow, contrast, plus the ground behind what is read. | TypeScript test file budget 800; 149 at base, about 220 after |
| `view-renderer` | `web/tests/ui/support/measure.ts` | Measures the colours a drawn element stands on. | TypeScript test file budget 800; 51 at base, about 62 after |
| `view-renderer` | `web/tests/ui/styles.test.ts` | Tests the stylesheet's rules on every screen. | TypeScript test file budget 800; 154 at base |
| `view-renderer` | `web/tests/ui/frame.test.ts` | Tests where the parts stand in the frame. | TypeScript test file budget 800; 398 at base |
| `view-renderer` | `web/tests/ui/scene-look.test.ts` | Tests how the scene's objects look at rest. | TypeScript test file budget 800; 380 at base, about 400 after |
| `view-renderer` | `web/tests/ui/scene-edges.test.ts` (new) | Tests that the turned scene covers every edge of the window. | TypeScript test file budget 800; about 120 |
| `view-renderer` | `web/tests/e2e/look-and-read.spec.ts` | Tests the look-and-read flow end to end through the test build. | TypeScript test file budget 800; 448 at base |

No file the change touches is over its budget at the base. `web/tests/ui/motion.test.ts` stands at 800, at its budget. This design touches it nowhere, because the turn stays on the scene element and every motion test reads it there (spec Locked Answers, Gap 9, third bullet: no change is needed).

---

## 3. Sub-jobs

Four sub-jobs. A sub-job never spans two of the modules above. Inside sub-job D, the stylesheet holds three seams that change for separate reasons. Only one of them has an ordering edge to the other sub-jobs, so D is cut below module granularity into D1, D2 and D3.

### Sub-job A — `crates/ka-desk-core` (`project-view`)
**Scope:** `StateKind` with its three variants and its doc example. `ProjectScreen.state_kind`, worked out from the same `running` fact as `state`. `Body::ProjectView.state_kind`, filled from the screen in `screen/project.rs`. The re-export at the crate root. The committed public-items list. The view tests' constructed project view gains the field.
**Exposes:** the view record's JSON gains `"state_kind"` on every `project_view` body, always present, holding one of `"waiting_count"`, `"walk_running"` or `"other"`. On the project view it reads `"walk_running"` exactly when `state` is "Walk running", and `"other"` otherwise. This also holds while the server is lost, when both read from the listing the loss began with (CP-612, CP-614). `ka_desk_core::StateKind` is public at the crate root.
**Depends on:** none

### Sub-job B — `web/src/bridge/`
**Scope:** `port.ts` gains `StateKind` and the required `state_kind` on the `project_view` body. The layer-4 fixture `projectBody` gains the default `state_kind: "walk_running"`, matching its default state, "Walk running".
**Exposes:** `StateKind` (`"waiting_count" | "walk_running" | "other"`), and `View`'s `project_view` body with `readonly state_kind: StateKind`.
**Depends on:** Sub-job A — it mirrors the JSON contract A exposes. No compile edge, because the web reads JSON, so the edge is the contract.

### Sub-job C — `web/src/view/`
**Scope:** `header.ts` writes the view's `state_kind` as a data attribute on the state element on every update, beside the state's words.
**Exposes:** on the project view, the state element (class `header-state`) carries `data-kind` holding the view's `state_kind`, and it changes whenever a newer view gives another.
**Depends on:** Sub-job B (needs `state_kind` on the `project_view` body type).

### Sub-job D1 — `web/src/style.css`, header plates
**Scope:** everything the header draws. The banner: DESIGN's header padding (`--column` by `--window-inline`), a gap between plates, no ground. Its groups `.header-project` and `.header-motion` stay real boxes, with no ground and no padding of their own. A frame test reads the project group's box, so they are kept as boxes. The pause group keeps the banner's end. The `.header` heading: the `header-mark` plate, never stretched to the row. The heading's row of its own on the project view goes, so the plates run in DESIGN's left-to-right order and wrap whole. `.header-state`: the chip shape, three looks keyed on `data-kind`, and a cap at its row's width so long words wrap inside it. `.header-mark`: the plain chip. It stays a box that takes the rise's translate. `.header-old`: the plain chip, with muted words. `.motion-word`: the plain chip. The three buttons keep the `button` rule as it is. `--waiting` joins `:root` from the palette, used only by the waiting chip. The stylesheet's head comment stops saying no colour is reserved for a waiting state, and says the header's waiting-count chip is the one place the waiting colour is drawn.
**Exposes:** nothing to another sub-job.
**Depends on:** Sub-job C, for the waiting, progress and ink looks, which key on `data-kind`. The ground, the plates' shapes and the plain chips depend on nothing.

### Sub-job D2 — `web/src/style.css`, right column
**Scope:** `.part[data-part="stands"]` loses `transform` and `transform-origin`, and keeps its grid place. The left column's rule and the project view's head comment, which says both columns turn toward the centre, are brought to RN-16: the left column turns, the right does not.
**Exposes:** nothing.
**Depends on:** none.

### Sub-job D3 — `web/src/style.css`, scene cover
**Scope:** a bleed custom property on `.scene`. `.scene-sky` reaches past the top, left and right edges by the bleed, with its bottom at the horizon as today. `.scene-water` reaches past the left, right and bottom edges by the bleed, with its top at the horizon as today. `.scene-horizon` reaches past the left and right edges by the bleed. `.scene-water-lines` keeps its left at a quarter of the window's width and its width at half of it, measured from the window, not from the wider water. `.scene` drops `overflow: hidden`. `.project-view::before` is the backstop: fixed to the window, untransformed, taking no input, painted below the scene inside the body's stacking context. It draws the palette's sky above the horizon's height and its water below, with a hard edge between them. The `.scene` comment says what the bleed and the backstop are for.
**Exposes:** nothing.
**Depends on:** none.

**Build sequence:**
```
Parallel start: Sub-job A, Sub-job D2, Sub-job D3
After A: Sub-job B
After B: Sub-job C
After C: Sub-job D1
```

Ordering edges inside D1, each a property of the tests that pin it, not a task order:
- The layer-4 text-contrast measure reads a text's ground from the text's own element first (§ 5, `measure.ts`). That must hold before any chip draws its words on a fill of its own. Otherwise white words on the progress chip are measured against the sky behind the transparent banner, and fail at about 1.3 to 1.
- The waiting-colour check in `styles.test.ts` allows the waiting colour in the header's waiting-count chip rule. That must hold before that rule enters the stylesheet.

Atomic-landing edges:
- `port.ts`'s required `state_kind` + the fixture's default in `web/tests/ui/support/fixtures.ts` — no green point between them: the type gate (`pnpm exec tsc --noEmit`, whose `include` holds `tests`) refuses a project-view fixture that lacks a required field.
- `Body::ProjectView`'s new field + the constructed project view in `crates/ka-desk-core/src/domain/view/tests.rs` + `core-public-items.txt` — no green point between them: the test build does not compile while the constructed body lacks the field, and the architecture test fails while the committed list differs from the unit's public items.

---

## 4. Code Strategy

| Sub-job / change | Hint |
|---|---|
| A — `StateKind` on the project view | Derive the kind where the words are derived, from the one `running` boolean `project_screen` already computes, so the pair is chosen together and cannot drift. Use the same serde attributes as `PartKey` and `SceneKind` (snake-case variants). The `///` on the enum carries a worked example that serializes a variant, as `SceneKind`'s does (Rust `conventions.md`: a public item's doc carries a doctest). |
| B — `port.ts` union | None |
| C — `header.ts` writes the kind | None |
| D1 — header plates | Every header text's nearest ground must be a plate. So each chip's words stay the chip element's own text, and the chip is that element: the state element, the mark element, the old element and each motion word. The banner, the heading's row and the two groups paint nothing. "Each plate wraps whole" follows from the plates being flex items of wrapping flex containers, never inline runs, so a box is never split across rows. A long state wraps inside its own chip because the chip is capped at its row's width while `overflow-wrap: anywhere`, inherited from `body`, breaks its words. DESIGN names the product-name plate `header-mark`, but in the code `.header-mark` is the change mark. Keep the code's class names: the product-name plate is the `.header` heading, and nothing is renamed (§ Architect Review Notes). |
| D2 — right column | None |
| D3 — scene cover | The turn is a perspective rotation about the window's centre, so a turned layer's far side shrinks toward the centre. Today the layers end exactly at the window's edges, which is why the ground shows. The bleed is sized from the window, `max(160px, 30vmax)`. The projection that reproduces the spec's measured base corners exactly, (25.7, 5.7), (1540.5, −50.5), (1456.2, 921.2) and (87.0, 836.1) at 1440 by 900, gives these smallest bleeds for the full 7-degree corner turn: 27px at 320 by 700, 115px at 1440 by 900, 383px at 2560 by 1440 and 996px at 3840 by 2160. `30vmax` clears each of those. Positions that read the layer's own box in percentages, the sky's bottom at the horizon, the water's top at the horizon and the water lines' left and width, are re-expressed so that they still land on the window's 30% line and the window's quarter and half once the box is wider by the bleed: the bleed added back, and the window's span taken as the box less two bleeds. The perspective origin, the sun, ring and rays, the plane and every object keep their rules: they read the scene element's box, which stays the window's size. The backstop paints a hard-stop gradient at the window's 30% line, so it is two flat palette colours with a hard edge, as DESIGN's scene shapes are. `position: fixed` keeps the bled layers and the backstop out of the page's scroll size, as it already keeps the 2600px rays out today. The reflow tests that compare `scrollWidth` with the window prove it in Chromium. |

---

## 5. Test Additions

No new test hands in a fake. Every new or changed test is layer 1 on pure core values, or layer 4 or 5 on the real page, as the suites already do.

| Sub-job | Test file | Layer | Fakes handed in | What to add / modify |
|---|---|---|---|---|
| A | `crates/ka-desk-core/src/domain/project_screen/tests/state_and_parts.rs` | 1 — Unit | none | New: `the_state_kind_is_walk_running_exactly_when_the_state_reads_walk_running`, across the cases the two existing state tests build: a running walk gives `WalkRunning`, while before an answer, not offered, never answered or with no walk running each give `Other`. This pins the pair as one choice (CP-635). |
| A | `crates/ka-desk-core/src/domain/project_screen/tests/header_at_a_loss.rs` | 1 — Unit | none | New: `while_lost_the_state_kind_keeps_the_kind_of_the_words_it_keeps`. A walk held as running at the loss keeps `WalkRunning`, and one with no walks reading held keeps `Other` (CP-635 with CP-655's words at a loss). |
| A | `crates/ka-desk-core/src/domain/view/tests.rs` | 1 — Unit | none | Modify the constructed project view (line 157) to give `state_kind`. New: `a_project_view_always_serializes_its_state_kind`, with each variant serializing to `"waiting_count"`, `"walk_running"` and `"other"` and round-tripping. The doc example on `StateKind` runs as a doc test (outside the seven layers, Rust `testing.md`). |
| A | `crates/ka-desk-core/tests/architecture.rs` (unchanged) with `tests/architecture/core-public-items.txt` | 6 — Architecture | none | Update the committed list: the new `StateKind` enum, the `pub use` lines that now name it in `domain.rs` and `view.rs`, the `Body` line with `state_kind`, and the `ProjectScreen` line with `state_kind`. No new architecture test: the unit already has one (QC-47). |
| B | `web/tests/ui/support/fixtures.ts` | support for layer 4 | — | `projectBody` gains `state_kind: "walk_running"`. |
| C, D1 | `web/tests/ui/header.test.ts` | 4 — UI | none | New `the_state_chip_takes_its_look_from_the_kind_the_view_gives`, table-driven. `walk_running` with "Walk running" gives a primary ground, white words at 600. `other` with "State cannot be shown yet" gives a white ground, ink words at 400, and so does `other` with each of "Resting", "No journey yet" and "Not read yet". `waiting_count` with "1 waiting on you" gives a waiting ground, white words at 600. Each is a pill with 3px by 9px padding, the chip type and the 1.5px ink outline, and the words are the view's own. A newer view with another kind changes the look in place (CP-635, all four Examples). New `the_product_name_stands_on_the_paper_header_mark_plate_on_every_screen`, through `eachBody`: Space Grotesk stack, 18px, 700, paper, ink words, 9px corners, 9px by 14px padding, the 1.5px ink outline, never as wide as the banner (CP-633). New `the_header_buttons_stay_ordinary_buttons_and_the_open_project_keeps_the_3px_shadow`: the instance, project and pause buttons are paper, ink, outlined, 9px corners and at least 44 by 44, with the 3px 3px ink shadow (CP-634; pressing opens the list stays held by the existing list tests). New `the_old_mark_stands_on_a_plain_chip_after_the_change_mark` (CP-638). New `motion_paused_and_reduced_each_stand_on_a_plain_chip_before_the_pause_control`, with pause on and reduced on (CP-639). |
| D1 | `web/tests/ui/change-marks.test.ts` | 4 — UI | none | New `the_header_mark_stands_on_its_own_plain_chip_and_the_rise_moves_the_chip_with_its_words`. When a newer view gives a new header mark, the element holding the mark's words has the plain chip's ground and outline, the one running animation targets that element, the state chip holds none, and the words' box lies inside the chip's box at the start, the middle and the end of the rise (CP-637, Example 1). Examples 2 and 3, a newer age rising nothing and pause showing the chip at once, stay held by the existing header-mark cases, including `with_motion_paused_a_new_header_mark_shows_its_words_and_nothing_animates`. That case gains one assertion: the chip's ground and outline are drawn with motion paused. |
| D1 | `web/tests/ui/support/measure.ts` | support for layer 4 | — | New `textGroundOf`: the ground a text stands on, read from the text's own element first, then its ancestors. `groundOf`, the ground *behind* an element read from its parent, stays for edges. |
| D1 | `web/tests/ui/reflow-and-contrast.test.ts` | 4 — UI | none | Modify `text_contrast_is_at_least_4_5_to_1_and_large_text_and_controls_3_to_1_from_computed_colours` so a text's ratio is measured against `textGroundOf`. The 4.5 to 1 bar for text, 3 to 1 for large text, and 3 to 1 for a button's edge against the ground behind it, `groundOf`, all stay, on every body (CP-641 text; spec Gap 9, second bullet). Replace `the_header_and_every_part_draw_on_opaque_paper_so_no_cloud_or_turn_is_their_ground` with `the_header_draws_no_ground_and_every_header_text_stands_on_an_opaque_outlined_plate`. On the project view, the first-use screen and the project view with the list layer open: the banner and every element in it that is not a plate draw a fully transparent background. Every header text's nearest element with a ground is a plate inside the banner, with an opaque ground and a 1.5px solid ink border on all four sides. No header text is "/" or "·" alone. Every part still draws an opaque ground (CP-631, CP-632, the first three Examples and the CP-632 Example; spec CP-656, third bullet). New `at_320px_and_at_200_percent_text_every_header_plate_is_one_box_and_a_long_state_wraps_inside_its_chip`, at 320 by 700 and at 200% text, with pause and reduced on: every plate's `getClientRects()` is one box, every line box of the state's words lies inside the state chip, and nothing is cut (CP-636, CP-640). |
| D1 | `web/tests/ui/styles.test.ts` | 4 — UI | none | Modify `no_screen_draws_in_either_waiting_colour_including_the_removal_confirmation_buttons`. The waiting colours are allowed in the custom property's declaration and in the rule whose selector is the header's waiting-count chip, and in no other stylesheet rule. No element on any body draws either waiting colour in every view the screens fixture gives, which carries no waiting count (spec Gap 9, first bullet). `no_project_view_element_uses_the_waiting_colours` stays as it is: its view's kind is `walk_running`. |
| D2 | `web/tests/ui/frame.test.ts` | 4 — UI | none | Modify `both_columns_face_the_centre_and_the_trail_band_is_not_turned` into `the_left_column_faces_the_centre_the_right_column_and_the_trail_band_face_straight`, at 1440 by 900 and at 960 by 900. The three left parts face across above 0.02, as today. "Where it stands" faces across within 0.001 of zero, like the band. Its right margin equals the left column's left margin within 1px. Every part keeps its other facing assertions (CP-645, CP-646; spec CP-656, first bullet). Retired: `facing(stands).x < -0.02`, re-proved as the 0.001 bound. |
| D2 | `web/tests/e2e/look-and-read.spec.ts` | 5 — End-to-end | none | Modify `the_parts_stand_in_two_columns_turned_toward_the_centre_with_the_trail_band_below` the same way. The left parts face toward the centre, and "Where it stands" faces straight, within 0.001. Its places and the band below are kept (spec CP-656, second bullet). Retired: the right part facing inward, re-proved as above. |
| D3 | `web/tests/ui/scene-edges.test.ts` (new) | 4 — UI | none | `the_turned_scene_covers_every_edge_of_the_window`, at 1440 by 900 and at 320 by 700, for the pointer at each of the four corners and at rest. Draw the project view with a scene through the real renderer, stylesheet and motion controller with motion running. Move the pointer as `motion.test.ts` does, and await the turn's finish. Then project the sky's and the water's layout boxes through the scene's computed transform about its transform origin, as the spec's base probe did. Require every sample point along the four window edges, the corners included, to lie inside one of the two projected quads. The quads are the scene's own layers, never the backstop, so the test pins the seamless cover. It fails at the base commit (spec CP-656, the new test; CP-647, both Examples). New `behind_the_scene_a_still_backstop_paints_sky_above_the_horizon_and_water_below`: `.project-view::before` is fixed to the window, covers it, is untransformed, takes no input, stacks below the scene, and draws the sky and water palette colours with their edge at the window's 30% line (CP-647 by construction). |
| D3 | `web/tests/ui/scene-look.test.ts` | 4 — UI | none | New `at_rest_the_water_lines_the_horizon_and_the_sky_draw_where_they_did_inside_the_window`, at 1440 by 900 and 1280 by 800. The water lines' left is a quarter of the window's width and their width half of it. The horizon's top is at 30% of the window's height. The sky's bottom and the water's top meet at it. The sky, the water and the horizon each reach past the window's edges (CP-649, Example). The existing `the_water_reaches_the_scenes_bottom_and_right_edges` keeps passing unchanged, because its bound is "at least". |

**Rule-implied edges.**
- A state the core gives while lost keeps its kind: the `header_at_a_loss.rs` row.
- A newer view that changes the kind changes the chip in place: covered by the `header.test.ts` state-chip row.
- The header mark removed, then given again, does not rise: existing header-mark cases, unchanged.
- The first-use screen, which has no scene: covered by the `reflow-and-contrast.test.ts` ground row and the `header.test.ts` product-name row through `eachBody`.
- The list layer open: covered by the ground row and by the existing `frame.test.ts` › `with_pause_and_reduced_on_over_the_list_layer_the_header_wraps_covers_no_part_or_layer_content_and_hides_no_focus_ring` (CP-642).
- Mid-turn coverage: the cover holds at every turn between rest and the corners. The projected quad of a layer grows monotonically with the bleed, and the full corner turn is the worst case. Covered by the `scene-edges.test.ts` row's corner cases and by the backstop row.

**Examples held by tests that stay as they are.**
- CP-641 text, on every body: covered by the modified contrast row.
- CP-641 outlines, as the window renders them, at rest and turned toward each corner: QA's red scenario `features/ka_desk_stands_the_headers_words_and_controls_on_plates.feature:160`, with the first-use screen's sky at `:45`.
- CP-642: the frame test above.
- CP-643: `header.test.ts` › `pause_motion_is_the_headers_last_control_on_every_screen_and_with_the_list_layer_open`, and `frame.test.ts` › `each_focused_control_lies_in_the_window_with_nothing_over_it`.
- CP-644: the two reflow tests.
- CP-646 flat below 960 and at 200%: `frame.test.ts` › `below_960_pixels_and_at_200_percent_text_the_parts_stand_flat_in_one_column`.
- CP-648: the `motion.test.ts` turn cases named in the spec's Verified Claims, unchanged, because they read the scene element, which still turns.
- CP-649: the `scene-look.test.ts` and `scene.test.ts` cases. `scene.test.ts` › `the_project_view_draws_one_scene_with_sky_horizon_and_water` keeps holding, because a pseudo-element is no child element.
- CP-650: `motion.test.ts` › `nothing_runs_on_any_body_with_pause_on_or_with_reduced_motion_on`, plus the layer-6 structural check.
- CP-651 and CP-652: `tests/architecture/` and `text-only.test.ts`.
- CP-653: the no-network outline in `no-network.spec.ts`.
- CP-654: the close.
- CP-655: the core's header tests and `text-only.test.ts`.

**Assertions this change retires, with what re-proves each clause.**
- The right part's inward facing, in `frame.test.ts` and `look-and-read.spec.ts`: re-proved as facing straight (CP-645).
- "The header draws on opaque paper": the clause is gone by design (RN-15). The parts' opaque ground in the same test is kept, and the header's readability is re-proved as every text on an opaque plate.
- "No stylesheet rule holds a waiting colour": narrowed to every rule but the header's waiting-count chip. The element-level checks on every body are kept.
- The text ground read from the parent first: replaced by own-element-first for text. The edge check keeps the parent-first ground.

---

## Testing the change from outside the code

- The header's ground and plates, the state chips, the change mark's chip during its rise, the plain chips, whole plates when the header wraps, and the 4.5 to 1 and 3 to 1 bars over the moving scene — reached through the browser way in (NFDR § 9, `**Behave way in:** browser`): a scenario opens a project in the test build's page and reads computed grounds, borders and text boxes in the banner. It reads the outline bar from screen pixels with the header hidden (QA's red, `ka_desk_stands_the_headers_words_and_controls_on_plates.feature`). The kind reaches the page from the real core, so "Walk running" on the progress chip and "State cannot be shown yet" on the ink chip are seen end to end. The waiting chip and the other neutral words are not reachable this way, because the core does not give them today (QA record, review note 4).
- The right column facing straight while the left keeps its turn — through the browser way in: a scenario reads each part's facing from its transform chain (`ka_desk_stands_the_right_column_straight_and_turns_the_left_toward_the_centre.feature`).
- The turned scene covering every edge — through the browser way in: a scenario paints the page's own ground magenta, hides everything but the scene and its ancestors, turns the scene to each corner and reads the four edges from screenshots (`ka_desk_keeps_the_turned_scene_over_every_edge_of_the_window.feature`). The backstop is a pseudo-element of the project view, an ancestor of the scene, so that step does not hide it. At the two sizes the scenario checks, the bleed alone covers the edges, so the scenario sees the scene's own sky and water there.

---

## Records this change makes false

None — read `docs/adr/` (README and ADR-0001 to ADR-0010), `docs/nfdr.md`, `docs/fdr.md` and `docs/SDD.md` § 3; nothing in them goes false. The new view field sits inside `project-view`'s "renderable view records" (SDD § 3). The surface still draws what the view gives (NFDR QC-2; ADR-0004). The scene is still drawn with page elements and CSS (ADR-0006; NFDR QC-4). No module or import is added (NFDR § 1.2). No record names the header's ground or the right column's turn.

---

## Architect Review Notes

- **How the scene covers the window (b, realize by construction):** CP-647 asks for cover at every turn, at no stated window size, and leaves the way to this step (CP-649; spec Gap 9). The approved reference keeps the sky, sun and sea still and turns only the plane. That would cover by construction, but it is not taken. QA's committed turn reading, `.behave/features/motion_page.py`, reads the turn from the sky, the horizon and the water. A design that keeps all three still shows no turn to the kept CP-648 scenarios, or to the edge scenario's precondition (`steps/scene_edge_steps.py`, at least 6 degrees on both axes). The spec can be met without changing QA's scenarios, so no ask of QA's step is made (SKILL.md § *Asking QA to change its scenarios*). A still clipping frame with a turned inner layer is not taken either. It would move the sky, water and plane out of the scene element's direct children, which `scene.test.ts` › `the_scene_draws_rays_ring_sun_water_horizon_then_the_plane_from_back_to_front` and `support/scene.ts` (`[data-scene] > .scene-plane`) pin. That test is not one the spec names as changing. A bleed alone was not enough. Under the fixed 1100px perspective, the bleed the full corner turn needs grows faster than the window: 115px at 1440 by 900, 996px at 3840 by 2160 and about 2120px at 5120 by 2880. Somewhere near 6000 CSS pixels wide no bleed covers, because the far corners pass behind the viewer. So the bleed carries the look up to 3840 by 2160 CSS pixels, and the still backstop carries the guarantee at every size. The backstop sits behind the scene as a pseudo-element of the project view. It is not an element, so the scene stays the project view's first element child (`scene.test.ts` line 59).
- **The scene stops clipping (b):** `.scene`'s `overflow: hidden` comes off. On a turned element the clip turns with it, so it would cut the bleed back to today's gap. The scene is `position: fixed`, so neither its overflowing layers nor the 2600px rays reach the page's scroll size, which the reflow tests' `scrollWidth` checks hold in Chromium. WebKit, the engine of the real window, is not run by any suite (spec CP-656 names Chromium). That the scene adds no scroll there is left to the owner's real-Mac sign-off, which is outside this change.
- **Where the state's kind comes from (b):** Spec Gap 3 leaves how the core gives the kind to this step. It is a field of the project view record beside `state`, derived from the same `running` fact, so the words and the kind cannot disagree. The `WaitingCount` variant has no producer today. It exists because CP-635 fixes the waiting chip for a count, and the page needs the value to key that look on. The value is held by a serialization test and a layer-4 look test, and no state is added (spec § Out of Scope).
- **The header on one wrapping row (b):** Today the product name keeps a row of its own on the project view (`style.css` lines 358–361). With the name now a plate, keeping that row would either stretch the plate into a paper bar across the window, which is the strip RN-15 removes, or leave a mostly empty row. So the row goes, and the plates run in DESIGN § *Components → Header*'s left-to-right order, wrapping whole. No test pins the heading's own row. The header's words and their order do not change (CP-655).
- **Class names kept (d):** DESIGN calls the product-name plate `header-mark`, while the code's `.header-mark` is the change mark, with 13 test sites selecting it. No class is renamed. The product-name plate is styled on `.header`, the heading's existing class. Renaming would churn tests outside this change for no behaviour.
- **The waiting colour enters the stylesheet (b):** CP-635's waiting chip needs the palette's waiting colour, which no stylesheet rule has held so far. It enters `:root` as a custom property, like every other palette colour there. That adds no colour to the palette, which CP-641 and the request forbid; it brings an existing palette colour into the build. `styles.test.ts` is narrowed to allow it in that one rule (spec Gap 9).
- **The plates' outline bar against the scene's own ink lines (a, a reading of CP-641):** CP-641 asks each plate's outline to hold 3 to 1 "against every colour the scene shows behind it there". In a narrow window the scene's thin ink lines pass behind the header's plates: the ring's 3px dashes, the sun's 2px outline and, with a tall wrapped header, the horizon. At 320 by 700 the ring's top arc runs through the first row of plates, at about 58 to 100 CSS pixels across. Where an ink line meets an ink outline, the two meet at about 1 to 1. No reading of CP-641's words can change that short of a new look, a separating halo on every plate, which is DESIGN's call and not this step's (`where_taste_appears.md`). The reading taken: the bar is met against every ground the scene shows behind the header, which are the sky, the rays over the sky, the sun's fill and the water, at rest and at every turn. Where one of the scene's ink lines crosses behind a plate, the plate's boundary is carried by its paper inside the outline, at 17.30 to 1. The checked case holds in full. At 1440 by 900 the ring's arc stays at x ≥ about 575 through the header's row at every corner turn, while this view's plates end near x ≈ 450 with the pause control at the right end. So QA's scenario at line 160 meets the bar with no exception. Lines not carried: CP-641's "every colour" for those ink lines in a narrow window. They are handed on in `deferred_decisions.md`.
- **The gap test's layer (b):** Spec Gap 5 leaves the layer open. It is layer 4, in Chromium, through Vitest Browser Mode, where the spec's own base probe ran and where it can drive the real motion controller. The test measures the scene's own sky and water, not the backstop, so it pins the seamless cover, and it fails at the base.
- **The sub-job cut below the stylesheet (d):** D is cut into D1, D2 and D3 inside one file, because only D1 has an edge to the other sub-jobs, through `data-kind` (§ 3).
- **Reviews this stage owes (Pre-flight sweep):**
  - QC-2, for a change that touches `web/src/view/`: holds. `header.ts` writes the kind the view gives, as given, and sorts, filters and derives nothing.
  - QC-24: holds. No crate and no package is added.
  - QC-25: holds. No entry point is added: the kind arrives inside the view the page already reads.
  - QC-31, for a field added to the view: holds. `state_kind` is a classification of the header's state from a closed set, and carries nothing about a person.
  - QC-14, QC-15 and QC-42: not triggered. No adapter or port is touched.
