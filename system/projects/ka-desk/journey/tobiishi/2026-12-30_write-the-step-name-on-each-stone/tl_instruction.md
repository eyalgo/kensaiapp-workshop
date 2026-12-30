# Tech Lead instruction — 2026-12-30_write-the-step-name-on-each-stone: write the step name on each stone

**Category:** feature
**Behaviour:** changing
**Language resolution:** Rust — step 1, `project.md` `Languages:` — packet `README.md` opened, and no task touches a Rust file; TypeScript — step 1, `project.md` `Languages:` — packet `README.md` and its concern files opened
**Product root:** products/ka-desk — every path below is relative to it.
**Size:** not shown — largest task: Task 3 — missing: the figures
**Scope:** every stone in the project screen's scene carries its own step's name, whole, upright, white on a done stone and blue on a running one, readable on every stone of the fullest real path in the 1440 by 900 and 960 by 900 windows; the stones grow and their places spread so nothing covers a name; `docs/DESIGN.md`'s three plate sentences say what is true of the stones.
**Planned by:** ad-hoc-plan — development-plan did not run on this change; written to its rules.

Gates run from the change worktree's root, as the card's `Test command:` does. The card names no unit-tier command, so every gate below names its own tests, and none names the card's whole `Test command:`. The whole suite runs once, at the close, with every committed Behave scenario and the end-to-end specs.

---

## Project layout

```
products/ka-desk/
  docs/
    DESIGN.md                        ← modified
  web/
    src/
      style.css                      ← modified
      view/
        scene.ts                     ← modified
        scene-place.ts               ← modified
    tests/
      unit/
        scene-place.test.ts          ← modified
      ui/
        scene.test.ts                ← modified
        reflow-and-contrast.test.ts  ← modified
        scene-look.test.ts           ← modified
        scene-names.test.ts          ← new
        move.test.ts                 ← modified
        support/
          scene.ts                   ← modified
```

Every file is the `view-renderer` part's (`docs/SDD.md` § 3: "Keyed DOM updates, the static scene drawn from the view's scene record"), and no module is added. `docs/DESIGN.md` is a document, not a module.

## TL Review Notes

Decisions that diverged from `change_design.md` / `change_spec.md` (each with its reason):

- **Task split:** the design's single module carries three sub-jobs, cut here as three code tasks — the name in the page (Task 1), its look (Task 2), and the size and places that make every name readable (Task 3) — because each has tests that fail and pass on their own: Task 1's are about the page's elements and text, Task 2's about colour and stance, Task 3's about the drawn geometry. The design document is Task 4.
- **Behaviour added:** `a_kept_stone_takes_its_new_name` (Task 1) — a stone's key is its entry's, so a step renamed under the same key must redraw the text in place, as `drawPlate` does for a gate; implied by CP-700 and absent from design § 5.
- **Behaviour added:** `the_name_carries_no_scene_object_and_no_scene_for_mark` (Task 1) — the design's hint gives it as an approach; it is also a behaviour, because the end-to-end reader in `web/tests/e2e/look-and-read.spec.ts` and the layer-4 `objects()` reader list every element marked so, and a name marked so would turn both red.
- **Behaviour locked:** the name is drawn above its own stone's ball inside the stone (Task 2), so a running stone's own ball never covers its own name. The request's "no ball covers any part of it" left implicit whether a stone's own ball counts; it does.
- **Behaviour locked:** the measures of CP-705 and CP-706 leave the reading panels and the header out (CP-707). Task 3's tests measure the scene alone, and `the_two_nearest_stones_and_their_ball_lie_clear_of_the_parts_the_header_and_the_trail_band` stays as it is, so the near stones still clear the parts at 1440 by 900.
- **Edge case added:** Task 3 proves the readability measures on two paths, the fullest path (spec Gap 4) and a sixteen-stone path of the two longest names alternating, once all done and once all running, so `implementation` and `code-integrity` stand on the nearest and the farthest stones in both colours (CP-707).
- **QA's scenarios that pin the old state:** the Behave step "no word of the scene lies outside a plate" (`.behave/features/steps/approved_scene_plate_steps.py`), the two features that use it (`ka_desk_draws_the_approved_gate_post_and_stones.feature`, `ka_desk_draws_the_scene_behind_the_project_view.feature`), the first one's description, and, where Task 3 moves the stones, `ka_desk_keeps_each_scene_object_in_its_place.feature`, contradict this change once it lands. Every file under `.behave/` is QA's. QA's step applies to this change: the card on `main` reads `**Behave:** behave` and the spec reads `**Behaviour:** changing`.
- **Gate narrowed:** the card names no unit-tier command (`gate_suite.py unit-tier` exited 1 on this worktree, 2026-12-30). `(cd products/ka-desk/web && pnpm exec vitest run tests/unit/scene-place.test.ts)` was run once in this worktree and ran 7 tests, all passing, so the runner's narrowed form runs what it names.

## Corrections owed while there

- `web/src/view/scene.ts:156` — the comment above `createScene` says the scene "shows no word but the gates' names" → it shows the gates' names on their plates and each stone's name on its stone. Rides Task 1 (that task already opens this file).
- `web/src/view/scene.ts:153` — the same comment lists what each object carries ("a stone the view marks running a ball") → each stone also carries its name. Rides Task 1.
- `web/tests/ui/scene-look.test.ts:1` — the file's header says it holds the look "to DESIGN version 8" → the version Task 4 leaves. Rides Task 3 (that task already opens this file).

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
     "tag": "1",
     "image_source": {"root": "core",
                      "file": "doctrine/engineering/languages/rust/environment.md",
                      "anchor": "  `docker.io/library/rust`, at tag `1` when the `channel` in `rust-toolchain.toml` is a name, as"},
     "tag_source": {"root": "core",
                    "file": "doctrine/engineering/languages/rust/environment.md",
                    "anchor": "  `docker.io/library/rust`, at tag `1` when the `channel` in `rust-toolchain.toml` is a name, as"}},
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

The CI inventory, `git ls-files` filtered to CI configuration on this worktree, found one workflow, `products/ka-desk/.github/workflows/code-quality.yml`, with one job on `ubuntu-24.04`. The Rust candidate's tag is the packet's own: `rust-toolchain.toml` names the channel `stable`, which is a name, and the packet's sentence gives tag `1` for a name.

---

### Task 1: The name on the stone (`web/src/view/scene.ts`, `web/tests/ui/scene.test.ts`, `web/tests/ui/reflow-and-contrast.test.ts`)

**Dependencies:** None
**Cites:**
- design § 1. Change Summary
- design § 2. Blast Radius
- design § 4. Code Strategy
- design § 5. Test Additions
- spec CP-700
- spec CP-702
- spec CP-703
- spec CP-708

**What to build:** the scene gives each stone one name element, a child of the stone, whose text is the stone's step name exactly as the view gives it. The element is kept with its stone across redraws, takes a new name in place, and leaves with the stone. It carries no `data-scene-object` and no `data-scene-for`, and sets its text through `textContent`. The comment above `createScene` says the scene now shows each stone's name on its stone.

#### Behaviours to verify (developer adds tests to `tests/ui/scene.test.ts` and `tests/ui/reflow-and-contrast.test.ts`)

- `each_stone_holds_its_steps_name_whole_as_its_text` — layer 4 UI — fakes: none (the real renderer, mounted by `mountRenderer`) — with stones `implementation` and `code-integrity`, each stone holds exactly one name element, a child of that stone, whose `textContent` equals the stone's name, character for character.
- `two_stones_of_one_step_each_carry_the_name` — layer 4 UI — fakes: none — two stones whose view records give the same name, such as two runs of `audit`, each hold their own name element reading `audit`.
- `a_step_name_holding_markup_is_plain_text_and_adds_no_element` — layer 4 UI — fakes: none — a stone named `<img src=x onerror=alert(1)>` adds no `img` to the page, and its name element's `textContent` is the name as given.
- `a_running_stone_turned_done_keeps_its_name_element` — layer 4 UI — fakes: none — a stone drawn running and then, in a newer view under the same key, done keeps the same name element, with the same text.
- `a_kept_stone_takes_its_new_name` — layer 4 UI — fakes: none — a newer view that gives a kept stone's key another name changes the same name element's text to the new name.
- `a_leaving_stone_takes_its_name_with_it` — layer 4 UI — fakes: none — a newer view without a stone leaves no name element of it in the page.
- `the_name_carries_no_scene_object_and_no_scene_for_mark` — layer 4 UI — fakes: none — the name element has neither attribute, so the scene's objects read the same as before (`objects()` lists stones, gates and posts only).
- `the_scenes_words_are_each_gates_name_on_its_plate_and_each_stones_name_on_its_stone` — layer 4 UI — fakes: none — replaces `the_scenes_only_text_is_each_gates_name_on_its_plate`: every text node of the scene lies inside a gate's plate or a stone's name element, the plates read the gates' names, and the stones' name elements read the stones' names.
- `every_text_of_the_project_view_stands_on_an_opaque_panel_or_plate_never_on_the_scene` (modified, in `tests/ui/reflow-and-contrast.test.ts`) — layer 4 UI — fakes: none — every text outside the scene still stands on an opaque paper or white ground inside the view; inside the scene, the only texts are the gates' plates and the stones' name elements.

#### Held by review

- CP-708, "An old reading kept after the server is lost keeps its stones and their names" — no web test separates it: the core keeps the last scene in the view and the scene draws what it is given, so the diff is read for any code in `scene.ts` that treats an old reading differently. None is expected.
- CP-708, the scene stays hidden from assistive technology and takes no focus or click — held by the existing `createScene` attributes and `the_scene_is_hidden_unfocusable_and_never_a_tab_stop` in `tests/e2e/look-and-read.spec.ts`, which the close runs; the diff is read for any change to `aria-hidden` or `inert`.

#### Implement

Infer from failing tests.
# Hint: make the name a child of the stone element, so the stone's movement and its removal carry the name with no code of their own; set it through `textContent`, never markup; give it no `data-scene-object` and no `data-scene-for`, so the readers that list the scene's objects do not count it.

#### Verification gate

Run from the worktree root: `(cd products/ka-desk/web && pnpm exec tsc --noEmit && pnpm exec vitest run tests/ui/scene.test.ts tests/ui/reflow-and-contrast.test.ts)`.

Pass criteria: this task's tests pass, and every other test in those two files passes.

---

### Task 2: The name's look (`web/src/style.css`, `web/tests/ui/scene-look.test.ts`)

**Dependencies:** Task 1 (the stone's name element)
**Cites:**
- design § 1. Change Summary
- design § 2. Blast Radius
- design § 4. Code Strategy
- design § 5. Test Additions
- spec CP-701
- spec CP-704
- spec CP-708

**What to build:** the stylesheet draws a stone's name upright, facing the viewer about the stone's centre, on one line in the scene type ({typography.scene}: Space Grotesk 500, 1.25rem), white (`--white`) on a done stone and the primary colour (`--primary`) on a running one, above the stone's own ball. A blue stone still means done and a light stone with its ball still means running.

#### Behaviours to verify (developer adds tests to `tests/ui/scene-look.test.ts`)

- `a_done_stones_name_is_white_and_holds_four_and_a_half_to_one_against_the_stone` — layer 4 UI — fakes: none — the name's computed colour is `rgb(255, 255, 255)` and its contrast with the done stone's computed background is at least 4.5 (`contrast` from `support/measure.ts`).
- `a_running_stones_name_is_primary_blue_and_holds_four_and_a_half_to_one_against_the_stone` — layer 4 UI — fakes: none — the name's computed colour is `rgb(31, 63, 209)` and its contrast with the running stone's computed background is at least 4.5.
- `a_running_stone_turned_done_changes_its_names_colour_with_the_stone` — layer 4 UI — fakes: none — redrawn done under the same key, the same name element reads white, on the done stone's primary ground.
- `the_name_stands_upright_facing_the_viewer` — layer 4 UI — fakes: none — the name's computed transform turns it about the x axis by -64 degrees, as `turnOf` reads it, so it faces the viewer as the ball does.
- `the_name_is_in_the_scene_type_on_one_line_and_never_cut` — layer 4 UI — fakes: none — family begins with Space Grotesk, weight 500, 20px at the default root size; `white-space` keeps it on one line; its `text-overflow` is not `ellipsis` and its overflow does not clip; its `scrollWidth` is no larger than its `clientWidth`, for `code-integrity`.
- `the_name_is_drawn_over_its_stones_ball` — layer 4 UI — fakes: none — on a running stone, the name paints over the ball inside the stone (a pixel read where the two overlap, as `a_nearer_stone_is_drawn_over_the_farther_stone_it_overlaps` reads one, or the stacking order the browser reports).

#### Implement

Infer from failing tests.
# Hint: turn the name back to face the viewer about the stone's centre, as the ball and the gates are turned (`rotateX(-64deg)`), keep it on one line, and draw it above the ball inside the stone.

#### Verification gate

Run from the worktree root: `(cd products/ka-desk/web && pnpm exec tsc --noEmit && pnpm exec vitest run tests/ui/scene-look.test.ts tests/ui/styles.test.ts)`.

Pass criteria: this task's tests pass, and every other test in those two files passes.

---

### Task 3: Every name can be read (`web/src/style.css`, `web/src/view/scene-place.ts`, `web/tests/ui/scene-names.test.ts`, `web/tests/ui/support/scene.ts`, `web/tests/ui/scene-look.test.ts`, `web/tests/unit/scene-place.test.ts`, `web/tests/ui/move.test.ts`)

**Dependencies:** Task 1 (the name element), Task 2 (the name's type and stance, which its drawn size depends on)
**Cites:**
- design § 1. Change Summary
- design § 2. Blast Radius
- design § 4. Code Strategy
- design § 5. Test Additions
- spec CP-702
- spec CP-704
- spec CP-705
- spec CP-706
- spec CP-707

**What to build:** each stone becomes large enough on the plane to hold its whole name inside its own shape on the screen, and the stone places are laid out again so that, through sixteen stones, no stone overlaps another and no ball at the top of its hop reaches another stone's name. `placeOf` keeps its contract: a place depends on the kind and the position alone, each position stands strictly farther than the one before, every stone is nearer than every gate and every gate nearer than every post, and every place lies inside the plane. Two shared fixtures go in `tests/ui/support/scene.ts`: the fullest path (spec Gap 4: twelve done steps `specs` through `security` in chain order, then four running `audit` stones), and a sixteen-stone path of `implementation` and `code-integrity` alternating, once all done and once all running.

#### Behaviours to verify (developer adds tests to `tests/ui/scene-names.test.ts` unless named otherwise)

Each measure below runs at 1440 by 900 and at 960 by 900 CSS pixels, on the fullest path and on both longest-name paths. "Drawn size" is spec Gap 5: the computed font size times the name's height on the screen over its untransformed height. A name's box is its `getBoundingClientRect()`. The reading panels and the header are left out of every measure (CP-707).

- `at_rest_every_name_is_drawn_at_eleven_px_or_more` — layer 4 UI — fakes: none — every name's drawn size is at least 11.
- `at_rest_every_name_lies_inside_its_own_stones_shape` — layer 4 UI — fakes: none — each corner of every name's box lies inside the ellipse inscribed in its own stone's on-screen box, so the stone's flat colour is the whole ground behind the name.
- `at_rest_no_stone_gate_post_plate_or_other_name_overlaps_a_name` — layer 4 UI — fakes: none — every name's box is apart from the box of every other stone, every gate, every post, every plate and every other name.
- `no_ball_at_the_top_of_its_hop_overlaps_another_stones_name` — layer 4 UI — fakes: none — every ball's box, raised by the full 36px hop (`BALL_HOP.heightPx`), is apart from every other stone's name box.
- `with_a_stone_at_the_top_of_its_lift_no_name_is_covered` — layer 4 UI — fakes: none — with any one stone raised by its 8px lift (`MOVE.liftPx`), the overlap measures above still hold.
- `turned_its_full_seven_degrees_toward_each_corner_every_name_is_still_readable` — layer 4 UI — fakes: none — with the scene turned the full 7 degrees (`TURN.maxDegrees`) toward each of the window's four corners, the drawn-size, inside-its-stone and overlap measures hold.
- `with_motion_stopped_every_name_is_kept_and_readable` — layer 4 UI — fakes: none — with pause on, and with reduced motion emulated, every stone keeps its name element and text, no animation runs, and the at-rest measures hold.
- `no_two_stones_overlap_on_the_fullest_path` (in `tests/ui/scene-look.test.ts`) — layer 4 UI — fakes: none — replaces `a_nearer_stone_is_drawn_over_the_farther_stone_it_overlaps`, whose two overlapping stones the spread places no longer give: at 1440 by 900, no two stones' on-screen ellipses overlap.
- `the_stone_places_keep_their_contract_through_sixteen_stones` (in `tests/unit/scene-place.test.ts`) — layer 1 Unit — fakes: none — for positions 0 to 15, each stone place is strictly farther than the one before, nearer than the first gate's, and strictly inside the plane; `the_reference_places_come_back_as_the_reference_fractions` follows the new reference places, and the other six tests there pass unchanged.
- `a_moving_stone_carries_its_name_through_its_lift` (in `tests/ui/move.test.ts`) — layer 4 UI — fakes: none (the real renderer and motion, mounted by `mountRenderer`, as the file's other tests are) — the movement's one animation runs on the stone element that holds the name element, and no animation runs on the name itself.

#### Held by review

- `the_two_nearest_stones_and_their_ball_lie_clear_of_the_parts_the_header_and_the_trail_band` and `the_ball_stands_upright_with_its_foot_30px_farther_than_its_stones_centre` in `tests/ui/scene-look.test.ts` pass with their assertions unchanged — the diff is read to confirm neither was edited.
- `the_scene_draws_the_change_in_flight_from_near_to_far` in `tests/e2e/look-and-read.spec.ts` passes unchanged at the close; this task's gate runs it.

#### Implement

Infer from failing tests.
# Hint: size the stone from its name, so the name's on-screen box lies inside the stone's on-screen ellipse at every depth: the stone and the upright name shrink alike across the screen, while the flat stone also shrinks in height by the tilt, so the ratio holds at every depth. Then lay the places across the plane's width, in lanes rather than in one file, so no two stones overlap and no ball at the top of its hop reaches a farther stone's name, keeping `placeOf`'s existing contract.

#### Verification gate

Run from the worktree root: `(cd products/ka-desk/web && pnpm exec tsc --noEmit && pnpm exec vitest run tests/unit/scene-place.test.ts tests/ui/scene-names.test.ts tests/ui/scene-look.test.ts tests/ui/move.test.ts tests/ui/scene.test.ts tests/ui/scene-edges.test.ts && pnpm exec playwright test tests/e2e/look-and-read.spec.ts)`.

Pass criteria: this task's tests pass, and every other test in those files passes.

---

### Task 4: The design language says what is true of the stones (`docs/DESIGN.md`)

**Dependencies:** None
**Cites:**
- design § 1. Change Summary
- design § 2. Blast Radius
- design § 4. Code Strategy
- design § 5. Test Additions
- spec CP-709

**What to build:** the three sentences in `docs/DESIGN.md` that give every scene word an opaque plate say what is true of the stones, the version line moves to 13, and a review note records why. The owner approved this edit as part of this change on 2026-12-30 (`change_request.md`, *The design document changes with it*).

#### Deliverables verified by review (no test asserts these — the gate is the diff)

- `docs/DESIGN.md` § *Colors*, the sentence "Scene words always have an opaque label plate; no readable text sits directly over translucent rays or moving water." — now says that a stone's name stands on its own stone's flat colour, white on a done stone and the primary colour on a running one, that every other scene word keeps its opaque plate, and still that no readable text sits over rays or moving water.
- `docs/DESIGN.md` § *Components*, the *Scene plate* paragraph — no longer gives step labels the plate: station, finish and seed labels keep {components.scene-label}, and a step's name stands upright on its stone in {typography.scene}.
- `docs/DESIGN.md` § *Components*, *Motion*, the *Rays* row's "all words remain on opaque plates" — now says every word stays on an opaque plate or on its stone's flat colour.
- `docs/DESIGN.md`, the `**Version:**` line — reads 13, with a one-line reason naming the stones' names.
- `docs/DESIGN.md` § *DESIGN Review Notes* — a new `RN-18` records the owner's words of 2026-12-30 ("the step name should be on the stones. white on the blue, blue on the current white"), why a stone's name needs no plate (the stone's own flat colour is its ground, so the plate rule's reason, no text over moving water or rays, still holds), and that the rule stays for every other scene word.
- Nothing else in `docs/DESIGN.md` moves: `git diff "$(git merge-base main HEAD)" -- products/ka-desk/docs/DESIGN.md`, run from the worktree root, shows changes only at the five places above. No token in the frontmatter changes.

#### Implement

Verified by review — no test.

#### Verification gate

Run from the worktree root: `git diff "$(git merge-base main HEAD)" -- products/ka-desk/docs/DESIGN.md`. The task changes no code and no test, so no suite command reaches it; the diff is the whole check.

Pass criteria: every criterion above is met on reading the diff; no file other than `docs/DESIGN.md` changes in this task.
