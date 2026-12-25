# Tech Lead instruction — 2026-12-25_header-on-plates-right-column-straight-scene-to-the-edges: the header stands on plates, the right column stands straight, the turned scene reaches every edge

**Category:** feature
**Behaviour:** changing
**Language resolution:** Rust — step 1, `project.md` `Languages:` — packet `README.md` and its seven concern files opened; TypeScript — step 1, `project.md` `Languages:` — packet `README.md` and its seven concern files opened
**Product root:** products/ka-desk — every path below is relative to it.
**Size:** not shown — largest task: Task 1 — missing: the figures
**Scope:** the core gives the project view's header state a `state_kind`; the bridge and the header carry it; the stylesheet puts every header text on a plate, takes the turn off "Where it stands", and covers the window with the turned scene.

Gates run from the change worktree's root, as the card's `Test command:` does. The card names no unit-tier command, so every gate below names its own tests or a narrowed path, and none names the card's whole `Test command:`. The whole suite runs once, at the close, with every committed Behave scenario.

---

## Project layout

```
products/ka-desk/
  crates/ka-desk-core/
    src/domain.rs                                     ← modified (re-export StateKind)
    src/domain/view.rs                                ← modified (Body::ProjectView.state_kind, re-export)
    src/domain/view/project.rs                        ← modified (StateKind enum)
    src/domain/project_screen.rs                      ← modified (ProjectScreen.state_kind)
    src/domain/screen/project.rs                      ← modified (fills the body's state_kind)
    src/domain/project_screen/tests/state_and_parts.rs   ← modified (new test)
    src/domain/project_screen/tests/header_at_a_loss.rs  ← modified (new test)
    src/domain/view/tests.rs                          ← modified (constructed view, new test)
    tests/architecture/core-public-items.txt          ← modified (committed list)
  web/
    src/bridge/port.ts                                ← modified (StateKind, state_kind)
    src/view/header.ts                                ← modified (data-kind on the state element)
    src/style.css                                     ← modified (three seams: plates, right column, scene cover)
    tests/ui/support/fixtures.ts                      ← modified (default state_kind)
    tests/ui/support/measure.ts                       ← modified (textGroundOf)
    tests/ui/header.test.ts                           ← modified
    tests/ui/change-marks.test.ts                     ← modified
    tests/ui/reflow-and-contrast.test.ts              ← modified
    tests/ui/styles.test.ts                           ← modified
    tests/ui/frame.test.ts                            ← modified
    tests/ui/scene-look.test.ts                       ← modified
    tests/ui/scene-edges.test.ts                      ← new
    tests/e2e/look-and-read.spec.ts                   ← modified
```

No directory and no `mod.rs`/`index` file is created. `web/src/motion/`, `crates/ka-desk-app`, `crates/ka-desk-core/src/ports`, `web/src/main.ts` and `web/tests/ui/motion.test.ts` (at its 800-line budget) are not touched. The parts table (`docs/SDD.md` § 3) places the state's kind in `project-view` and its drawing in `view-renderer`; the files above sit in the parts the design's § 2 table names.

## TL Review Notes

Decisions that diverged from `change_design.md` / `change_spec.md`, each with its reason:

- **Task cut, sub-job D1:** the design's D1 holds three separable things in one file, a stylesheet seam and two test-side preparations whose order the design itself fixes. D1 is cut into Task 6 (the contrast measure reads a text's own ground first), Task 7 (the waiting-colour check names the one rule that may hold it), Task 8 (the plates) and Task 9 (the state chip's three kind-keyed looks). The two ordering edges the design names stay edges: Task 6 lands before any chip draws words on a fill of its own, and Task 7 before the waiting rule enters the stylesheet. Cutting also keeps each task's slice and files small.
- **Where the state chip's base shape lands:** the replaced ground test (`the_header_draws_no_ground_and_every_header_text_stands_on_an_opaque_outlined_plate`) needs every header text, the state's included, on a plate as soon as the paper leaves the banner. So the state chip's ground, pill shape, padding, outline and row-width cap (the part that depends on nothing, per D1's own *Depends on*) are in Task 8, and Task 9 adds only the looks keyed on `data-kind`. The 320-pixel and 200% reflow test moves to Task 8 for the same reason: every plate exists by then.
- **Behaviour added (Task 3):** §5 gives one test across C and D1 for the state chip, and it cannot go green in C alone, since C draws no style. Task 3 carries two layer-4 behaviours on the attribute itself (`data-kind` is written, and follows a newer view). The look test stays in Task 9, where the stylesheet makes it pass.
- **Task 2 carries no behaviour:** the design's §5 gives B a support row and no test, and no test asserts a type. Its check is the type gate (`tsc --noEmit`), which the design names as the reason `port.ts` and the fixture land together. The task takes the "nothing to test" shape.
- **Tasks 6 and 7 take the already-green shape:** each changes a test so that it still holds on the stylesheet as it stands, and both are ordering edges the design fixes. Neither can be made to fail first, since no rule or fill exists yet that the changed check treats differently. The `Reason:` line of each says so.
- **Held green inside a red task:** Task 8's `the_header_buttons_stay_ordinary_buttons_and_the_open_project_keeps_the_3px_shadow` holds at base. It pins what the change keeps (CP-634), and its line says so. Task 4 and Task 5 each modify or add tests that are red at base.
- **Hints carried:** §4's hint for A is carried into Task 1, D3's into Task 5, D1's into Task 8, where the plate structure is built. Task 9 only keys three looks onto the chip Task 8 built, so it carries none. B, C and D2 read `None`.
- **Dependencies:** the design's build sequence puts D2 and D3 with A at the start. Their tasks name no dependency, so they stand as Tasks 4 and 5. The plan keeps the design's three chains: 1 → 2 → 3 → 9, with 6, 7 and 8 before 9.
- **Behave scenarios:** QA's red scenarios (the three `.feature` files named in the QA record) are judged by the close, in a throwaway copy. No task's gate runs them.
- **Checked and unchanged:** every unit the tasks touch is within its budget at its base (the design's files table), `scene-edges.test.ts` is new at about 120 lines, and no task makes a file over budget. Module set, import graph, the parts table and the packets' lines hold with the design's placement; no packet line forces a signature the design left. The design's `deferred_decisions.md` entry (CP-641 against the scene's own ink lines in a narrow window) is read and left standing.

## Corrections owed while there

- `web/src/style.css` — the project view's head comment says both columns turn toward the centre → it says the left column turns and the right does not (RN-16). Rides Task 4 (that task already opens this file).
- `web/src/style.css` — the `.scene` comment does not say what the bleed and the backstop are for → it says so. Rides Task 5.
- `web/src/style.css` — the stylesheet's head comment says no colour is reserved for a waiting state → it says the header's waiting-count chip is the one place the waiting colour is drawn. Rides Task 9.

## Gate environment inputs

```json
{
  "languages": {"declared": ["rust", "typescript"], "invoked": null},
  "ci": {
    "finding": "readable",
    "runners": [
      {"platform": "linux",
       "source": {"file": "products/ka-desk/.github/workflows/code-quality.yml",
                  "anchor": "runs-on: ubuntu-24.04"}}
    ]
  },
  "decisions": {
    "override": {"environment": "macos-guest",
                 "source": {"file": "products/ka-desk/docs/nfdr.md",
                            "anchor": "runs in the macOS guest — `environment: macos-guest`."}},
    "amd64": null
  },
  "candidates": [
    {"language": "rust",
     "image": "docker.io/library/rust",
     "image_source": {"root": "core",
                      "file": "doctrine/engineering/languages/rust/environment.md",
                      "anchor": "  `docker.io/library/rust`, at the toolchain `rust-toolchain.toml` names, by the command"}},
    {"language": "typescript",
     "image": "docker.io/library/node",
     "tag": "24",
     "image_source": {"root": "core",
                      "file": "doctrine/engineering/languages/typescript/environment.md",
                      "anchor": "Start a container from the official Node image, `docker.io/library/node`, tagged with CI's Node"},
     "tag_source": {"file": "products/ka-desk/web/package.json",
                    "anchor": "\"node\": \"24\""}}
  ],
  "guest": null
}
```

The Rust candidate carries no tag: `rust-toolchain.toml` names the channel `stable`, which is no version.

---

### Task 1: The project view's header state kind (`crates/ka-desk-core/src/domain/view/project.rs`, `crates/ka-desk-core/src/domain/view.rs`, `crates/ka-desk-core/src/domain/project_screen.rs`, `crates/ka-desk-core/src/domain/screen/project.rs`, `crates/ka-desk-core/src/domain.rs`, `crates/ka-desk-core/tests/architecture/core-public-items.txt`, `crates/ka-desk-core/src/domain/project_screen/tests/state_and_parts.rs`, `crates/ka-desk-core/src/domain/project_screen/tests/header_at_a_loss.rs`, `crates/ka-desk-core/src/domain/view/tests.rs`)

**Dependencies:** None
**Cites:**
- design § 1. Change Summary
- design § 2. Blast Radius
- design § Sub-job A — `crates/ka-desk-core` (`project-view`)
- spec CP-635
- spec CP-655

**What to build:** the core gives the project view's header state a kind, worked out from the same fact that picks the state's words. The pieces, in `project-view`'s code (`docs/SDD.md` § 3): a closed set `StateKind` with the variants `WaitingCount`, `WalkRunning` and `Other`, serialized in snake case, declared beside `PartKey` and `SceneKind`; `ProjectScreen` gains `state_kind`, `WalkRunning` exactly when the words are "Walk running" and `Other` otherwise; `Body::ProjectView` gains `state_kind`, placed after `state`, always written, filled from the screen where the body is assembled; `StateKind` is re-exported through `view.rs` and `domain.rs`; the committed public-items list gains the enum, the two re-export lines, and the two fields. Nothing produces `WaitingCount` today, because the core gives no count state (spec § Out of Scope). The Body field, the constructed body in `view/tests.rs` and the public-items list land together, because the test build does not compile and the architecture test fails while any one of them is missing.

#### Behaviours to verify (developer adds each test to the file named)

- `the_state_kind_is_walk_running_exactly_when_the_state_reads_walk_running` (`project_screen/tests/state_and_parts.rs`) — layer 1 Unit — fakes: none — across the cases the file's two existing state tests build: a running walk gives `WalkRunning`; before an answer, not offered, never answered, and no walk running each give `Other`; the state's words and the kind agree in every case.
- `while_lost_the_state_kind_keeps_the_kind_of_the_words_it_keeps` (`project_screen/tests/header_at_a_loss.rs`) — layer 1 Unit — fakes: none — a walk held as running at the loss keeps `WalkRunning`; a listing with no walks reading held keeps `Other`.
- `a_project_view_always_serializes_its_state_kind` (`view/tests.rs`) — layer 1 Unit — fakes: none — each variant serializes to `"waiting_count"`, `"walk_running"` and `"other"` and round-trips; a project view body written to JSON always holds `state_kind`.
- The constructed project view in `view/tests.rs` gives `state_kind`, so the file compiles.
- The `///` on `StateKind` carries a worked example that serializes a variant, and it runs as a doc test (outside the seven layers).
- The architecture test passes with the committed list updated: the new enum, the `pub use` lines in `domain.rs` and `view.rs` that name it, the `Body` line with `state_kind`, and the `ProjectScreen` line with `state_kind` (layer 6; no new architecture test is owed, since the unit already has one).

#### Implement

Infer from failing tests.

# Hint: derive the kind where the words are derived, from the one `running` boolean `project_screen` already computes, so the pair is chosen together and cannot drift. Use the same serde attributes as `PartKey` and `SceneKind` (snake-case variants). The `///` on the enum carries a worked example that serializes a variant, as `SceneKind`'s does.

#### Verification gate

Run this task's own tests and checks from the worktree root: `(cd products/ka-desk && cargo test -p ka-desk-core state_kind && cargo test -p ka-desk-core --doc && cargo test -p ka-desk-core --test architecture && cargo clippy -p ka-desk-core --all-targets -- -D warnings)`.

Pass criteria: the three named tests, the doc test and the architecture test pass, clippy reports nothing, and no `Body::ProjectView` pattern elsewhere in `ka-desk-core` or `ka-desk-app` stops compiling.

### Task 2: The bridge carries the kind (`web/src/bridge/port.ts`, `web/tests/ui/support/fixtures.ts`)

**Dependencies:** Task 1 (the JSON contract it exposes: `state_kind` on every `project_view` body)
**Cites:**
- design § 1. Change Summary
- design § 3. Sub-jobs
- design § Sub-job B — `web/src/bridge/`
- spec CP-635

**What to build:** `port.ts` gains the string-literal union `StateKind` (`"waiting_count" | "walk_running" | "other"`) and the `project_view` body gains a required, read-only `state_kind: StateKind`. The layer-4 fixture `projectBody` gains the default `state_kind: "walk_running"`, matching its default state, "Walk running". The two land together: the type gate refuses a project-view fixture that lacks the required field. Type change only.

#### Implement

No spec tests — implement per project layout above.

#### Verification gate

Run the type gate from the worktree root: `(cd products/ka-desk/web && pnpm exec tsc --noEmit)`.

Pass criteria: `tsc --noEmit` reports no error, with every project-view fixture the layer-4 tests build still typing.

### Task 3: The header writes the kind on the state element (`web/src/view/header.ts`, `web/tests/ui/header.test.ts`)

**Dependencies:** Task 2 (`state_kind` on the `project_view` body type)
**Cites:**
- design § 1. Change Summary
- design § Sub-job C — `web/src/view/`
- spec CP-635

**What to build:** on every update of a project view, `header.ts` writes the view's `state_kind` on the state element (class `header-state`) as a data attribute named `data-kind`, through `dataset`, never as markup, beside the words it already writes. It sorts, filters and derives nothing (QC-2).

#### Behaviours to verify

- `the_state_element_carries_the_kind_the_view_gives` — layer 4 UI — fakes: none — draw a project view whose `state_kind` is each of `walk_running` and `other` through the real renderer; the `header-state` element's `data-kind` holds the view's value, and its words are the view's.
- `a_newer_view_with_another_kind_changes_the_kind_in_place` — layer 4 UI — fakes: none — a newer view that gives another kind changes the same element's `data-kind`, and the element is not replaced.

#### Implement

Infer from failing tests.

#### Verification gate

Run this task's own tests by their ids, from the worktree root: `(cd products/ka-desk/web && pnpm exec tsc --noEmit && pnpm exec vitest run tests/ui/header.test.ts -t "state_element_carries_the_kind|newer_view_with_another_kind")`.

Pass criteria: both tests pass, and `tsc --noEmit` reports no error.

### Task 4: The right column stands straight (`web/src/style.css`, `web/tests/ui/frame.test.ts`, `web/tests/e2e/look-and-read.spec.ts`)

**Dependencies:** None
**Cites:**
- design § 1. Change Summary
- design § Sub-job D2 — `web/src/style.css`, right column
- spec CP-645
- spec CP-646
- spec CP-656

**What to build:** `.part[data-part="stands"]` loses its `transform` and `transform-origin` and keeps its grid place. The left column's rule is untouched. The two tests that pinned both columns turned change to pin the left column turned and the right column straight.

#### Behaviours to verify

- `the_left_column_faces_the_centre_the_right_column_and_the_trail_band_face_straight` (modifies `frame.test.ts` › `both_columns_face_the_centre_and_the_trail_band_is_not_turned`) — layer 4 UI — fakes: none — at 1440 by 900 and at 960 by 900, the three left parts face across above 0.02, as today. "Where it stands" faces across within 0.001 of zero, like the trail band, and its right margin equals the left column's left margin within 1px. Every part keeps its other facing assertions. The retired `facing(stands).x < -0.02` is re-proved as the 0.001 bound.
- `the_parts_stand_in_two_columns_turned_toward_the_centre_with_the_trail_band_below` (modifies `look-and-read.spec.ts`) — layer 5 End-to-End — fakes: none — the left parts face toward the centre and "Where it stands" faces straight within 0.001, with its places and the band below kept. The retired right-part facing inward is re-proved as straight.
- `below_960_pixels_and_at_200_percent_text_the_parts_stand_flat_in_one_column` (`frame.test.ts`, unchanged) keeps passing: the flat single column below 960 and at 200% text is untouched (CP-646).

#### Implement

Infer from failing tests.

#### Verification gate

Run this task's own tests from the worktree root: `(cd products/ka-desk/web && pnpm exec vitest run tests/ui/frame.test.ts && pnpm exec playwright test tests/e2e/look-and-read.spec.ts)`.

Pass criteria: the modified frame test, the modified end-to-end test and the flat-column test pass, and every other test in the two files is unchanged and passes.

### Task 5: The turned scene reaches every edge (`web/src/style.css`, `web/tests/ui/scene-edges.test.ts`, `web/tests/ui/scene-look.test.ts`)

**Dependencies:** None
**Cites:**
- design § 1. Change Summary
- design § Sub-job D3 — `web/src/style.css`, scene cover
- design § 4. Code Strategy
- design § 5. Test Additions
- spec CP-647
- spec CP-648
- spec CP-649

**What to build:** the stylesheet, and no motion code. A bleed custom property on `.scene`; `.scene-sky` reaching past the top, left and right edges by the bleed with its bottom at the horizon as today; `.scene-water` reaching past the left, right and bottom edges by the bleed with its top at the horizon as today; `.scene-horizon` reaching past the left and right edges by the bleed; `.scene-water-lines` keeping its left at a quarter of the window's width and its width at half of it, measured from the window; `.scene` no longer clipping (`overflow: hidden` comes off); and `.project-view::before` painting a still backstop fixed to the window, untransformed, taking no input, below the scene inside the body's stacking context, in the palette's sky above the horizon's height and water below, with a hard edge between them. The `.scene` comment says what the bleed and the backstop are for. The sun, ring, rays, plane and every object keep their rules.

#### Behaviours to verify

- `the_turned_scene_covers_every_edge_of_the_window` (new file `scene-edges.test.ts`) — layer 4 UI — fakes: none — at 1440 by 900 and at 320 by 700, for the pointer at each of the four corners and at rest: draw the project view with a scene through the real renderer, stylesheet and motion controller with motion running, move the pointer as `motion.test.ts` does, await the turn's finish, project the sky's and the water's layout boxes through the scene's computed transform about its transform origin, and require every sample point along the four window edges, corners included, to lie inside one of the two projected quads. The quads are the scene's own layers, never the backstop. It fails at the base commit.
- `behind_the_scene_a_still_backstop_paints_sky_above_the_horizon_and_water_below` (`scene-edges.test.ts`) — layer 4 UI — fakes: none — `.project-view::before` is fixed to the window, covers it, is untransformed, takes no input, stacks below the scene, and draws the sky and water palette colours with its edge at the window's 30% line.
- `at_rest_the_water_lines_the_horizon_and_the_sky_draw_where_they_did_inside_the_window` (`scene-look.test.ts`) — layer 4 UI — fakes: none — at 1440 by 900 and at 1280 by 800: the water lines' left is a quarter of the window's width and their width half of it; the horizon's top is at 30% of the window's height; the sky's bottom and the water's top meet at it; the sky, the water and the horizon each reach past the window's edges.
- Kept, unchanged, and passing: `scene-look.test.ts` › `the_water_reaches_the_scenes_bottom_and_right_edges` (its bound is "at least"), `scene.test.ts` › `the_project_view_draws_one_scene_with_sky_horizon_and_water` and `the_scene_draws_rays_ring_sun_water_horizon_then_the_plane_from_back_to_front` (a pseudo-element is no child element), and the `motion.test.ts` turn cases, which read the scene element that still turns.

#### Implement

Infer from failing tests.

# Hint: the turn is a perspective rotation about the window's centre, so a turned layer's far side shrinks toward the centre; today the layers end exactly at the window's edges, which is why the ground shows. Size the bleed from the window, `max(160px, 30vmax)`. The projection that reproduces the spec's measured base corners gives these smallest bleeds for the full 7-degree corner turn: 27px at 320 by 700, 115px at 1440 by 900, 383px at 2560 by 1440 and 996px at 3840 by 2160, and `30vmax` clears each of them. Positions that read the layer's own box in percentages (the sky's bottom at the horizon, the water's top at the horizon, the water lines' left and width) are re-expressed so they still land on the window's 30% line and the window's quarter and half once the box is wider by the bleed: the bleed added back, the window's span taken as the box less two bleeds. The perspective origin, the sun, ring, rays, plane and every object keep their rules, because they read the scene element's box, which stays the window's size. The backstop is a hard-stop gradient at the window's 30% line, two flat palette colours with a hard edge. `position: fixed` keeps the bled layers and the backstop out of the page's scroll size, as it keeps the 2600px rays out today.

#### Verification gate

Run this task's own tests from the worktree root: `(cd products/ka-desk/web && pnpm exec vitest run tests/ui/scene-edges.test.ts tests/ui/scene-look.test.ts tests/ui/scene.test.ts tests/ui/motion.test.ts tests/ui/reflow-and-contrast.test.ts)`.

Pass criteria: the three new tests pass, and every other test in the five files passes, the reflow tests' `scrollWidth` checks included.

### Task 6: A text's contrast is measured against its own ground first (`web/tests/ui/support/measure.ts`, `web/tests/ui/reflow-and-contrast.test.ts`)

**Dependencies:** None
**Cites:**
- design § 1. Change Summary
- design § Sub-job D1 — `web/src/style.css`, header plates
- spec CP-641
- spec CP-656

**What to build:** a new `textGroundOf` in `measure.ts`: the ground a text stands on, read from the text's own element first, then its ancestors. `groundOf`, the ground behind an element read from its parent, stays, for edges. The test `text_contrast_is_at_least_4_5_to_1_and_large_text_and_controls_3_to_1_from_computed_colours` measures a text's ratio against `textGroundOf`. The 4.5 to 1 bar for text, the 3 to 1 bar for large text and for a button's edge against the ground behind it (`groundOf`) all stay, on every body.

#### Behaviours to verify

- `text_contrast_is_at_least_4_5_to_1_and_large_text_and_controls_3_to_1_from_computed_colours` (modified) — layer 4 UI — fakes: none — every text's ratio is measured against `textGroundOf`, and the edges against `groundOf`, with the same bars as today on every body.

#### Implement

Tests cannot go red.

Reason: no element in the stylesheet as it stands draws a fill that differs from its parent's behind words the test reads, so reading the own element first gives the same grounds as reading the parent first, and the changed test holds. It exists so that the chips Task 8 and Task 9 draw, white words on a primary fill, are measured against their own chip and not against the transparent banner (about 1.3 to 1 against the sky).

#### Verification gate

Run this task's own test from the worktree root: `(cd products/ka-desk/web && pnpm exec tsc --noEmit && pnpm exec vitest run tests/ui/reflow-and-contrast.test.ts)`.

Pass criteria: the file passes in full, and `tsc --noEmit` reports no error.

### Task 7: The waiting colour is allowed in the header's waiting-count chip rule alone (`web/tests/ui/styles.test.ts`)

**Dependencies:** None
**Cites:**
- design § 1. Change Summary
- design § Sub-job D1 — `web/src/style.css`, header plates
- spec CP-635
- spec CP-656

**What to build:** `no_screen_draws_in_either_waiting_colour_including_the_removal_confirmation_buttons` changes so that the waiting colours are allowed in the custom property's declaration and in the one rule whose selector is the header's waiting-count chip, and in no other stylesheet rule. It keeps asserting that no element on any body draws either waiting colour in every view the screens fixture gives, which carries no waiting count. `no_project_view_element_uses_the_waiting_colours` stays as it is, because its view's kind is `walk_running`.

#### Behaviours to verify

- `no_screen_draws_in_either_waiting_colour_including_the_removal_confirmation_buttons` (modified) — layer 4 UI — fakes: none — no stylesheet rule holds either waiting colour except the custom property's declaration and the header's waiting-count chip rule; no element on any body draws either colour in the views the fixture gives.

#### Implement

Tests cannot go red.

Reason: the stylesheet as it stands holds no waiting colour in any rule, so the narrowed scan passes. It must hold before Task 9's waiting rule enters the stylesheet, since the unchanged check would fail the moment that rule lands.

#### Verification gate

Run this task's own tests from the worktree root: `(cd products/ka-desk/web && pnpm exec vitest run tests/ui/styles.test.ts)`.

Pass criteria: the file passes in full.

### Task 8: Every header text stands on a plate (`web/src/style.css`, `web/tests/ui/header.test.ts`, `web/tests/ui/change-marks.test.ts`, `web/tests/ui/reflow-and-contrast.test.ts`)

**Dependencies:** Task 6 (`textGroundOf`, which the contrast test its gate runs reads)
**Cites:**
- design § 1. Change Summary
- design § Sub-job D1 — `web/src/style.css`, header plates
- design § 4. Code Strategy
- design § 5. Test Additions
- spec CP-631
- spec CP-632
- spec CP-633
- spec CP-634
- spec CP-636
- spec CP-637
- spec CP-638
- spec CP-639
- spec CP-640

**What to build:** the stylesheet's header seam, short of the kind-keyed looks. Paper comes off `.header` and `.banner`; the banner takes DESIGN's header padding (`--column` by `--window-inline`), a gap between plates, no ground, and its groups `.header-project` and `.header-motion` stay real boxes with no ground and no padding of their own; the pause group keeps the banner's end. The `.header` heading becomes the product-name plate (paper, ink words, Space Grotesk stack, 18px, 700, line height 1.2, 9px corners, 9px by 14px padding, the 1.5px ink outline), never stretched to the row, and on the project view the heading's row of its own goes, so the plates run left to right in DESIGN's order and wrap whole. `.header-state` becomes the state chip's base: a pill with a white ground, ink words at weight 400, 3px by 9px padding, the chip type (Inter stack, 12px) and the 1.5px ink outline, capped at its row's width so long words wrap inside it. `.header-mark` becomes the plain chip (white, muted words, pill, 3px by 9px, chip type, outline) and stays a box that takes the rise's translate. `.header-old` becomes the plain chip with muted words. `.motion-word` becomes the plain chip. The three buttons keep the `button` rule as it is. The class names stay the code's: the product-name plate is `.header`, and nothing is renamed.

#### Behaviours to verify

- `the_product_name_stands_on_the_paper_header_mark_plate_on_every_screen` (`header.test.ts`, through `eachBody`) — layer 4 UI — fakes: none — Space Grotesk stack, 18px, 700, paper ground, ink words, 9px corners, 9px by 14px padding, the 1.5px ink outline, and never as wide as the banner.
- `the_header_buttons_stay_ordinary_buttons_and_the_open_project_keeps_the_3px_shadow` (`header.test.ts`) — layer 4 UI — fakes: none — the instance, project and pause buttons are paper, ink, outlined, 9px corners and at least 44 by 44, with the 3px 3px ink shadow. This holds at base and pins what the change keeps.
- `the_old_mark_stands_on_a_plain_chip_after_the_change_mark` (`header.test.ts`) — layer 4 UI — fakes: none — the plain chip's white ground, muted words, pill, padding, type and outline, after the change mark.
- `motion_paused_and_reduced_each_stand_on_a_plain_chip_before_the_pause_control` (`header.test.ts`) — layer 4 UI — fakes: none — with pause on and reduced on, each word stands on a plain chip, both before the pause control.
- `the_header_mark_stands_on_its_own_plain_chip_and_the_rise_moves_the_chip_with_its_words` (`change-marks.test.ts`) — layer 4 UI — fakes: none — when a newer view gives a new header mark, the element holding the mark's words has the plain chip's ground and outline, the one running animation targets that element, the state chip holds none, and the words' box lies inside the chip's box at the start, the middle and the end of the rise.
- `with_motion_paused_a_new_header_mark_shows_its_words_and_nothing_animates` (`change-marks.test.ts`, existing) gains one assertion: the chip's ground and outline are drawn with motion paused.
- `the_header_draws_no_ground_and_every_header_text_stands_on_an_opaque_outlined_plate` (`reflow-and-contrast.test.ts`, replacing `the_header_and_every_part_draw_on_opaque_paper_so_no_cloud_or_turn_is_their_ground`) — layer 4 UI — fakes: none — on the project view, the first-use screen and the project view with the list layer open: the banner and every element in it that is not a plate draw a fully transparent background; every header text's nearest element with a ground is a plate inside the banner, with an opaque ground and a 1.5px solid ink border on all four sides; no header text is "/" or "·" alone; every part still draws an opaque ground.
- `at_320px_and_at_200_percent_text_every_header_plate_is_one_box_and_a_long_state_wraps_inside_its_chip` (`reflow-and-contrast.test.ts`) — layer 4 UI — fakes: none — at 320 by 700 and at 200% text, with pause and reduced on: every plate's `getClientRects()` is one box, every line box of the state's words lies inside the state chip, and nothing is cut.

#### Implement

Infer from failing tests.

# Hint: every header text's nearest ground must be a plate, so each chip's words stay the chip element's own text, and the chip is that element: the state element, the mark element, the old element and each motion word. The banner, the heading's row and the two groups paint nothing. "Each plate wraps whole" follows from the plates being flex items of wrapping flex containers, never inline runs, so a box is never split across rows. A long state wraps inside its own chip because the chip is capped at its row's width while `overflow-wrap: anywhere`, inherited from `body`, breaks its words. DESIGN names the product-name plate `header-mark`, but in the code `.header-mark` is the change mark. Keep the code's class names, and rename nothing.

#### Verification gate

Run this task's own tests from the worktree root: `(cd products/ka-desk/web && pnpm exec vitest run tests/ui/header.test.ts tests/ui/change-marks.test.ts tests/ui/reflow-and-contrast.test.ts tests/ui/frame.test.ts tests/ui/styles.test.ts)`.

Pass criteria: the new and modified tests above pass, and every other test in the five files passes, the text contrast test and the list-layer header test of `frame.test.ts` included.

### Task 9: The state chip takes its look from the kind (`web/src/style.css`, `web/tests/ui/header.test.ts`)

**Dependencies:** Task 3 (`data-kind` on the state element), Task 6 (a text's own ground measured first), Task 7 (the waiting rule allowed in the stylesheet), Task 8 (the state chip's base shape)
**Cites:**
- design § 1. Change Summary
- design § Sub-job D1 — `web/src/style.css`, header plates
- spec CP-635
- spec CP-641

**What to build:** the palette's existing waiting colour enters `:root` as the custom property `--waiting`, used only by the waiting chip. The state chip's three looks key on `data-kind`: `walk_running` is the progress chip (primary ground, white words at 600); `waiting_count` is the waiting chip (waiting ground, white words at 600); `other` is the ink chip, as the base already draws it (white ground, ink words at 400). The stylesheet's head comment stops saying no colour is reserved for a waiting state and says the header's waiting-count chip is the one place the waiting colour is drawn. No colour is added to the palette.

#### Behaviours to verify

- `the_state_chip_takes_its_look_from_the_kind_the_view_gives` (`header.test.ts`) — layer 4 UI — fakes: none — table-driven. `walk_running` with "Walk running" gives a primary ground, white words at 600. `waiting_count` with "1 waiting on you" gives a waiting ground, white words at 600. `other` with "State cannot be shown yet" gives a white ground, ink words at 400, and so does `other` with each of "Resting", "No journey yet" and "Not read yet". Each is a pill with 3px by 9px padding, the chip type and the 1.5px ink outline, and the words are the view's own. A newer view with another kind changes the look in place. (The `other` rows hold at base through Task 8's base shape and pin it.)
- The text-contrast test and `no_screen_draws_in_either_waiting_colour_including_the_removal_confirmation_buttons` keep passing with the waiting rule present: the waiting colour appears in the custom property and in the waiting chip's rule only.

#### Implement

Infer from failing tests.

#### Verification gate

Run this task's own tests from the worktree root: `(cd products/ka-desk/web && pnpm exec vitest run tests/ui/header.test.ts tests/ui/reflow-and-contrast.test.ts tests/ui/styles.test.ts)`.

Pass criteria: the new test passes, and every other test in the three files passes.
