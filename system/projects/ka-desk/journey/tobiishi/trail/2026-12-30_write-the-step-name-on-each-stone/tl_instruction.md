# Tech Lead instruction — 2026-12-30_write-the-step-name-on-each-stone: write the step name on each stone

**Category:** feature
**Behaviour:** changing
**Language resolution:** Rust — step 1, `project.md` `Languages:` — packet `README.md` opened; TypeScript — step 1, `project.md` `Languages:` — packet `README.md` opened
**Product root:** products/ka-desk — every path below is relative to it.
**Size:** not shown — largest task: Task 6 — missing: the figures
**Scope:** the core makes each stone's plain step words and gives them beside the server's name; *Running now* names a lone running audit's run; the page draws the words on each stone, upright and lifted, white on done and blue on running, on larger stones in rows of about three, readable whole in both wide windows; `docs/DESIGN.md` and `docs/CONTENT.md` follow.
**Planned by:** ad-hoc-plan — development-plan did not run on this change; written to its rules.

Gates run from the change worktree's root, as the card's `Test command:` does. The card names no unit-tier command, so every gate below names its own tests, and none names the card's whole `Test command:`. The whole suite runs once, at the close.

---

## Project layout

```
products/ka-desk/
  crates/ka-desk-core/
    src/domain/
      scene.rs                                 ← modified
      scene/
        stone_words.rs                         ← new
        stone_words/
          tests.rs                             ← new
        tests.rs                               ← modified
        moves/tests.rs                         ← modified
      view/
        project.rs                             ← modified
        tests.rs                               ← modified
      words.rs                                 ← modified
      project_screen/
        running.rs                             ← modified
        tests/running_now.rs                   ← modified
    tests/architecture/core-public-items.txt   ← modified
  web/
    src/
      bridge/port.ts                           ← modified
      style.css                                ← modified
      view/
        scene.ts                               ← modified
        scene-place.ts                         ← modified
    tests/
      unit/scene-place.test.ts                 ← modified
      ui/
        scene.test.ts                          ← modified
        reflow-and-contrast.test.ts            ← modified
        move.test.ts                           ← modified
        scene-look.test.ts                     ← modified
        scene-words.test.ts                    ← new
        support/
          fixtures.ts                          ← modified
          scene.ts                             ← modified
  docs/
    DESIGN.md                                  ← modified
    CONTENT.md                                 ← modified
```

`stone_words.rs` is a child module of `domain/scene`, declared in `scene.rs` as `moves` is, with its tests in `stone_words/tests.rs`. No module is added to the set `docs/nfdr.md` § 1.2 fixes: the file sits inside `project-view`'s code (`docs/SDD.md` § 3, "renderable view records").

## TL Review Notes

Decisions that diverged from `change_design.md` / `change_spec.md` (each with its reason):

- **Task split:** Sub-job D (the words in the page) and the bridge type are one task (Task 4), because the type is what the renderer reads; Sub-jobs E and F stay apart, because the look's tests (colour, stance) fail and pass on their own while the arrangement's do not.
- **Behaviour added:** `a_kept_stone_takes_its_new_words` (Task 4) — a stone's key is its entry's, so a stone whose words change under the same key, as a running audit's do when it becomes done (CP-702), must redraw the text in place; implied by CP-704 and absent from design § 5.
- **Behaviour added:** `the_words_carry_no_scene_object_and_no_scene_for_mark` (Task 4) — the design's hint gives it as an approach; it is also a behaviour, because `objects()` in `tests/ui/support/scene.ts` and the end-to-end reader in `tests/e2e/look-and-read.spec.ts` list every element marked so.
- **Behaviour added:** `the_json_of_a_gate_and_a_post_is_unchanged` (Task 2) — the design makes `words` optional for that reason; a test holds it.
- **Behaviour locked:** a stone the view gives no `words` draws no words element (Task 4). The core gives `words` on every stone (Task 2), so this happens only for a view no core of this change sends; drawing the name in its place would be the page deriving a word (NFDR QC-2).
- **Behaviour locked:** the panel's run line for a lone audit is the existing `words::STEP_RUN` line, keyed `run` as for several (Task 3), so the page draws it with no change.
- **Edge case added:** Task 1 tests a name of only hyphens, an empty name, an empty run, `audit-development-` with nothing after it, and a word whose first character has a multi-character capital (`ß` → `SS`), which `char::to_uppercase` gives.
- **Fixture:** the shared `sceneOf` fixture (`tests/ui/support/fixtures.ts`) gives each stone `words` equal to its name unless a test says otherwise, so the existing UI tests keep drawing words without each being edited; Task 6 adds the CP-709 paths to `tests/ui/support/scene.ts` with their real plain words.
- **QA's scenarios that pin the old state:** the Behave step "no word of the scene lies outside a plate" (`.behave/features/steps/approved_scene_plate_steps.py`), the features `ka_desk_draws_the_approved_gate_post_and_stones.feature` and `ka_desk_draws_the_scene_behind_the_project_view.feature`, and `ka_desk_keeps_each_scene_object_in_its_place.feature` contradict this change once it lands. Every file under `.behave/` is QA's; no task here edits one.
- **The documents:** Tasks 7 and 8 edit `docs/DESIGN.md` and `docs/CONTENT.md` because the request makes them part of this change (owner's approval of the `DESIGN.md` edit, 2026-12-30; the `CONTENT.md` edit from the owner's "not technical" words). They are review-verified.
- **Gate narrowed:** the card names no unit-tier command (`gate_suite.py unit-tier` exited 1 on this worktree, 2026-12-30). Run once here, each narrowed form ran what it names and passed: `cargo test -p ka-desk-core --lib domain::scene` (29 tests), `cargo test -p ka-desk-core --lib domain::project_screen` (124), `cargo test -p ka-desk-core --test architecture` (9), `pnpm exec vitest run tests/unit/scene-place.test.ts` (7) and `pnpm exec vitest run tests/ui/scene.test.ts` (34).

## Corrections owed while there

- `crates/ka-desk-core/src/domain/view/project.rs` — the doc comment on `SceneObject` says only "`name` is the server's name of the step or station, as given" → also that `words` is a stone's plain words. Rides Task 2 (that task already opens this file).
- `web/src/bridge/port.ts` — the comment above `SceneObject` → names `words`. Rides Task 4.
- `web/src/view/scene.ts` — the comment above `createScene` says the scene "shows no word but the gates' names" and lists what each object carries → it shows each gate's name on its plate and each stone's words on its stone. Rides Task 4.
- `web/src/view/scene-place.ts` — the comment on `REFERENCE_PLACES` calls them "the running reference's places" and the further-place rule "closes on its kind's limit" → what the rows of about three are. Rides Task 6.
- `web/tests/ui/scene-look.test.ts:1` — the header says it holds the look "to DESIGN version 8" → the version Task 7 leaves. Rides Task 6 (the last task that opens it).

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

The CI inventory, `git ls-files` under `products/ka-desk` filtered to CI configuration, found one workflow, `products/ka-desk/.github/workflows/code-quality.yml`, with one job on `ubuntu-24.04`. `rust-toolchain.toml` names the channel `stable`, a name, so the Rust packet's sentence gives tag `1`.

---

### Task 1: The stone words rule (`crates/ka-desk-core/src/domain/scene/stone_words.rs`, `crates/ka-desk-core/src/domain/scene/stone_words/tests.rs`, `crates/ka-desk-core/src/domain/scene.rs`, `crates/ka-desk-core/src/domain/words.rs`)

**Dependencies:** None
**Cites:**
- design § 1. Change Summary
- design § Sub-job A — the stone words rule (`project-view`)
- design § 4. Code Strategy
- spec CP-700
- spec CP-701
- spec CP-702
- spec § Locked Answers (the divergence record — self-review 2026-12-30)

**What to build:** one function, visible inside `crate::domain`, that takes a step's name and its entry's run (`Option<&str>`) and returns the stone's plain words by CP-700 to CP-702 and the spec's Gaps 1 to 3. The audit step's name (`audit`) and the run prefix (`audit-development-`) are constants beside it, the step name visible to `project_screen`. The word "Audit" and its fill (`{audit of} Audit`, or the form the content step gives) live in `words.rs` beside the other words. `scene.rs` declares the child module.

#### Behaviours to verify (developer adds tests to `src/domain/scene/stone_words/tests.rs`)

- `each_hyphen_becomes_a_space_and_every_word_takes_a_capital` — layer 1 Unit — fakes: none — `spec-review` → "Spec Review", `code-integrity` → "Code Integrity", `red-behaviour` → "Red Behaviour", `specs` → "Specs".
- `a_step_never_seen_follows_the_same_rule` — layer 1 Unit — fakes: none — `walk-the-long-way-home` → "Walk The Long Way Home".
- `nothing_else_in_the_name_changes` — layer 1 Unit — fakes: none — `spec-reVIEW` → "Spec ReVIEW", `x_y` → "X_y", `a--b` → "A  B" (two spaces), and a digit-led word keeps its digit.
- `a_first_letter_with_a_longer_capital_takes_it_whole` — layer 1 Unit — fakes: none — `ßtep` → "SStep".
- `a_name_the_rule_leaves_nothing_of_shows_as_given` — layer 1 Unit — fakes: none — `---` → "---", and the empty name → "".
- `a_running_audit_of_a_step_says_which_audit` — layer 1 Unit — fakes: none — step `audit` with runs `audit-development-specs`, `-design`, `-plan`, `-content`, `-implementation` → "Specs Audit", "Design Audit", "Plan Audit", "Content Audit", "Implementation Audit"; `audit-development-spec-review` → "Spec Review Audit".
- `an_audit_run_of_another_form_shows_the_run_in_plain_words` — layer 1 Unit — fakes: none — `audit-other-thing` → "Audit Other Thing"; `audit-development-` and `audit-development---` → "Audit Development " and "Audit Development   " by the run's own plain words (spec Gap 3).
- `an_audit_with_no_readable_run_says_audit` — layer 1 Unit — fakes: none — step `audit` with run `None` (a done audit) → "Audit"; with run `""` and with run `---` → "Audit".
- `another_step_with_a_run_carries_its_own_words` — layer 1 Unit — fakes: none — step `design` with run `audit-development-plan` → "Design": only the step `audit` reads its run.

#### Implement

Infer from failing tests.
# Hint: Map each character: a hyphen to a space, and the first character after a space or at the start through `char::to_uppercase`; then fall back to the input when the result is empty or all spaces. The audit case is a `strip_prefix` of `audit-development-` on the run, whose remainder goes through the same rule before "Audit" is filled in.

#### Verification gate

Run from the worktree root: `(cd products/ka-desk && cargo test -p ka-desk-core --lib domain::scene::stone_words && cargo clippy -p ka-desk-core --all-targets -- -D warnings)`.

Pass criteria: this task's tests pass and clippy reports nothing.

---

### Task 2: The words on the scene object (`crates/ka-desk-core/src/domain/view/project.rs`, `crates/ka-desk-core/src/domain/scene.rs`, `crates/ka-desk-core/src/domain/scene/tests.rs`, `crates/ka-desk-core/src/domain/scene/moves/tests.rs`, `crates/ka-desk-core/src/domain/view/tests.rs`, `crates/ka-desk-core/tests/architecture/core-public-items.txt`)

**Dependencies:** Task 1 (the stone words function)
**Cites:**
- design § 1. Change Summary
- design § Sub-job B — the words on the scene object (`project-view`, unit frame)
- design § 2. Blast Radius
- spec CP-702
- spec CP-703
- spec CP-712

**What to build:** `SceneObject` gains `words: Option<String>`, skipped in JSON when absent, documented as a stone's plain words; its documented example sets it. `running_stones` sets it on every stone from the step's name and the entry's run; `objects_of` leaves it absent on gates and posts. Every literal building a `SceneObject` follows, and the public-items list records the field. This lands with the field: the crate does not build between them.

#### Behaviours to verify (developer adds tests to `src/domain/scene/tests.rs` and `src/domain/view/tests.rs`)

- `each_done_stone_carries_its_steps_plain_words_beside_its_name` — layer 1 Unit — fakes: none (the scene built from held readings, as the file's other tests are) — a done `code-integrity` stone has `name` "code-integrity" and `words` "Code Integrity".
- `each_running_audit_stone_says_which_audit_and_keeps_its_name` — layer 1 Unit — fakes: none — two running runs `audit-development-design` and `audit-development-plan` give two stones named `audit` with words "Design Audit" and "Plan Audit"; one running run alone gives "Design Audit".
- `a_done_audit_stone_says_audit` — layer 1 Unit — fakes: none — once the audit is done, its one stone reads "Audit".
- `two_running_stones_of_another_step_each_carry_its_words` — layer 1 Unit — fakes: none — two runs of `design` give two stones, each "Design".
- `a_gate_and_a_post_carry_no_words` — layer 1 Unit — fakes: none — `words` is `None` on every gate and post.
- `the_json_of_a_stone_carries_words_beside_name` — layer 1 Unit — fakes: none (in `view/tests.rs`) — a stone serialises with `"name":"code-integrity"` and `"words":"Code Integrity"`.
- `the_json_of_a_gate_and_a_post_is_unchanged` — layer 1 Unit — fakes: none (in `view/tests.rs`) — no `words` key on either.
- The existing scene, moves and view tests pass with their literals given `words`; `cargo test -p ka-desk-core --test architecture` passes with the updated public-items list.

#### Held by review

- CP-712, "An old reading kept after the server is lost keeps its stones and their words" — the core builds the scene from the held reading either way; the diff is read for any branch in `scene.rs` that treats an old reading differently. None is expected.

#### Implement

Infer from failing tests.

#### Verification gate

Run from the worktree root: `(cd products/ka-desk && cargo test -p ka-desk-core --lib -- domain::scene domain::view && cargo test -p ka-desk-core --test architecture && cargo test -p ka-desk-core --doc SceneObject && cargo clippy -p ka-desk-core --all-targets -- -D warnings)`.

Pass criteria: this task's tests pass, every other test in those modules passes, and clippy reports nothing.

---

### Task 3: *Running now* names a lone running audit's run (`crates/ka-desk-core/src/domain/project_screen/running.rs`, `crates/ka-desk-core/src/domain/project_screen/tests/running_now.rs`)

**Dependencies:** Task 1 (the audit step's name)
**Cites:**
- design § 1. Change Summary
- design § Sub-job C — the panel's lone audit run (`project-view`)
- spec CP-711
- spec CP-712

**What to build:** `step_lines` names a running entry's run when its step has more than one entry, as today, or when the step is `audit`, using the existing `words::STEP_RUN` line keyed `run`. Nothing else in the panel changes.

#### Behaviours to verify (developer adds tests to `src/domain/project_screen/tests/running_now.rs`)

- `a_lone_running_audit_names_its_run` — layer 1 Unit — fakes: none — a change running one entry `audit` / `audit-development-design` gives a step line "Step: audit" with a nested line "Identified as audit-development-design".
- `a_lone_running_step_of_another_name_names_no_run` — layer 1 Unit — fakes: none — one running `design` entry has no run line, as today.
- `a_done_audit_names_no_run_and_says_done` — layer 1 Unit — fakes: none — once the audit is done, its line carries the `done` state and no run line.
- `two_steps_named_audit_each_show_their_run` keeps passing with its assertions unchanged.

#### Implement

Infer from failing tests.

#### Verification gate

Run from the worktree root: `(cd products/ka-desk && cargo test -p ka-desk-core --lib domain::project_screen && cargo clippy -p ka-desk-core --all-targets -- -D warnings)`.

Pass criteria: this task's tests pass, every other test in that module passes, and clippy reports nothing.

---

### Task 4: The words in the page (`web/src/bridge/port.ts`, `web/src/view/scene.ts`, `web/tests/ui/support/fixtures.ts`, `web/tests/ui/scene.test.ts`, `web/tests/ui/reflow-and-contrast.test.ts`, `web/tests/ui/move.test.ts`)

**Dependencies:** Task 2 (the `words` field)
**Cites:**
- design § 1. Change Summary
- design § Sub-job D — the words in the page (`surface-bridge`, `view-renderer`)
- design § 4. Code Strategy
- design § 5. Test Additions
- spec CP-703
- spec CP-705
- spec CP-706
- spec CP-712

**What to build:** `SceneObject` in `port.ts` gains `readonly words?: string`. The scene gives each stone with `words` one words element, a child of the stone, whose text is `words` set through `textContent`; it is kept with its stone across redraws, takes new words in place, and leaves with the stone. It carries no `data-scene-object` and no `data-scene-for`; the stone's `data-scene-for` stays its `name`. The `sceneOf` fixture gives each stone `words` equal to its name unless told otherwise.

#### Behaviours to verify (developer adds tests to `tests/ui/scene.test.ts` unless named otherwise)

- `each_stone_holds_its_words_whole_as_its_text` — layer 4 UI — fakes: none (the real renderer, mounted by `mountRenderer`) — stones named `implementation` and `code-integrity` with words "Implementation" and "Code Integrity" each hold exactly one words element, a child of that stone, whose `textContent` equals its words, while the stone's `data-scene-for` is still the name.
- `two_stones_of_one_step_each_carry_their_own_words` — layer 4 UI — fakes: none — two `audit` stones with words "Design Audit" and "Plan Audit" each hold their own.
- `words_holding_markup_are_plain_text_and_add_no_element` — layer 4 UI — fakes: none — words `<img src=x onerror=alert(1)>` add no `img`, and the element's `textContent` is the words as given.
- `a_running_stone_turned_done_keeps_its_words_element` — layer 4 UI — fakes: none — redrawn done under the same key, the same element stays, with the same text.
- `a_kept_stone_takes_its_new_words` — layer 4 UI — fakes: none — a newer view giving the same key "Audit" in place of "Design Audit" changes the same element's text.
- `a_leaving_stone_takes_its_words_with_it` — layer 4 UI — fakes: none — a newer view without the stone leaves no words element of it.
- `a_stone_given_no_words_draws_no_words_element` — layer 4 UI — fakes: none — TL Review Notes, *Behaviour locked*.
- `the_words_carry_no_scene_object_and_no_scene_for_mark` — layer 4 UI — fakes: none — `objects()` lists stones, gates and posts only, as before.
- `the_scenes_words_are_each_gates_name_on_its_plate_and_each_stones_words_on_its_stone` — layer 4 UI — fakes: none — replaces `the_scenes_only_text_is_each_gates_name_on_its_plate`: every text node of the scene lies inside a plate or a stone's words element; plates read the gates' names, words elements the stones' words.
- `every_text_of_the_project_view_stands_on_an_opaque_panel_or_plate_never_on_the_scene` (modified, in `tests/ui/reflow-and-contrast.test.ts`) — layer 4 UI — fakes: none — every text outside the scene still stands on an opaque paper or white ground inside the view; inside the scene the only texts are plates and stones' words elements.
- `a_moving_stone_carries_its_words_through_its_lift` (in `tests/ui/move.test.ts`) — layer 4 UI — fakes: none (the real renderer and motion, as the file's other tests are) — the movement's one animation runs on the stone holding the words element, and none runs on the words element itself.

#### Held by review

- The scene stays hidden from assistive technology and takes no focus or click (CP-712) — held by `the_scene_is_hidden_from_assistive_technology_and_holds_nothing_focusable` and the e2e `look-and-read.spec.ts`, which the close runs; the diff is read for any change to `aria-hidden` or `inert`.

#### Implement

Infer from failing tests.
# Hint: Make the words element a child of the stone, so the stone's movement and its removal carry it with no code of their own; set it through `textContent`; give it no `data-scene-object` and no `data-scene-for`, so the readers that list the scene's objects do not count it.

#### Verification gate

Run from the worktree root: `(cd products/ka-desk/web && pnpm exec tsc --noEmit && pnpm exec vitest run tests/ui/scene.test.ts tests/ui/reflow-and-contrast.test.ts tests/ui/move.test.ts)`.

Pass criteria: this task's tests pass, and every other test in those three files passes.

---

### Task 5: The words' look (`web/src/style.css`, `web/tests/ui/scene-look.test.ts`)

**Dependencies:** Task 4 (the words element)
**Cites:**
- design § 1. Change Summary
- design § Sub-job E — the words' look (`view-renderer`)
- design § 4. Code Strategy
- spec CP-704
- spec CP-707
- spec CP-712
- spec § Locked Answers (the divergence record — self-review 2026-12-30)

**What to build:** the stylesheet draws a stone's words upright, lifted off the stone's surface so no part sinks under it, in the scene type ({typography.scene}, Space Grotesk 500) on one line, white (`--white`) on a done stone and primary blue (`--primary`) on a running one, painted over the stone's own ball. A blue stone still means done and a light stone with its ball still means running.

#### Behaviours to verify (developer adds tests to `tests/ui/scene-look.test.ts`)

- `a_done_stones_words_are_white_and_hold_four_and_a_half_to_one_against_the_stone` — layer 4 UI — fakes: none — computed colour `rgb(255, 255, 255)`; contrast with the done stone's computed background at least 4.5 (`contrast` from `support/measure.ts`).
- `a_running_stones_words_are_primary_blue_and_hold_four_and_a_half_to_one_against_the_stone` — layer 4 UI — fakes: none — computed colour `rgb(31, 63, 209)`; contrast with the running stone's background at least 4.5.
- `a_running_stone_turned_done_changes_its_words_colour_with_the_stone` — layer 4 UI — fakes: none — redrawn done under the same key, the same element reads white.
- `the_words_stand_upright_facing_the_viewer` — layer 4 UI — fakes: none — `turnOf` reads -64 degrees about x on the words element, as on the ball.
- `the_words_stand_lifted_off_the_stones_surface` — layer 4 UI — fakes: none — the words element's computed transform carries a translation along the plane's normal of at least half its own height before the turn.
- `the_words_are_in_the_scene_type_on_one_line_and_never_cut` — layer 4 UI — fakes: none — family begins with Space Grotesk, weight 500; `white-space` keeps one line; `text-overflow` is not `ellipsis` and overflow does not clip; `scrollWidth` is no larger than `clientWidth` for "Implementation Audit".
- `the_words_are_drawn_over_their_stones_ball` — layer 4 UI — fakes: none — on a running stone the words paint over the ball where the two overlap (a pixel read, as `a_nearer_stone_is_drawn_over_the_farther_stone_it_overlaps` reads one).

#### Implement

Infer from failing tests.
# Hint: Turn the words back to face the viewer as the ball is turned (`rotateX(-64deg)`), but first translate them along the plane's normal (`translateZ`) by at least half their height, so their lower half stands above the stone's surface and does not sink.

#### Verification gate

Run from the worktree root: `(cd products/ka-desk/web && pnpm exec tsc --noEmit && pnpm exec vitest run tests/ui/scene-look.test.ts tests/ui/styles.test.ts)`.

Pass criteria: this task's tests pass, and every other test in those two files passes.

---

### Task 6: Larger stones in rows, and every stone's words read whole (`web/src/style.css`, `web/src/view/scene-place.ts`, `web/tests/unit/scene-place.test.ts`, `web/tests/ui/support/scene.ts`, `web/tests/ui/scene-words.test.ts`, `web/tests/ui/scene-look.test.ts`)

**Dependencies:** Task 4 (the words element), Task 5 (the words' type and stance, which their drawn size depends on)
**Cites:**
- design § 1. Change Summary
- design § Sub-job F — the arrangement, and its proof (`view-renderer`)
- design § 4. Code Strategy
- design § 5. Test Additions
- spec CP-707
- spec CP-708
- spec CP-709
- spec CP-710
- spec CP-712
- spec § Locked Answers (the divergence record — self-review 2026-12-30)

**What to build:** each stone is large enough on the plane to hold its whole words inside its own shape on the screen, and the stone places stand in rows of about three across the plane, each position strictly farther than the one before even inside a row, so that on CP-709's paths no stone overlaps another and nothing covers any part of a stone's words. `placeOf` keeps its contract: a place depends on the kind and the position alone, every stone is nearer than every gate and every gate nearer than every post, and every place lies inside the plane. `tests/ui/support/scene.ts` gains the fullest path (12 done steps `specs` … `security` in the chain's order, then the five running audits of `specs`, `design`, `plan`, `content` and `implementation`, each with its real plain words) and a 17-stone path of "Implementation Audit", "Implementation" and "Code Integrity" in turn, once all done and once all running.

#### Behaviours to verify (developer adds tests to `tests/ui/scene-words.test.ts` unless named otherwise)

Each measure runs at 1440 by 900 and at 960 by 900 CSS pixels, on every path above. Drawn size is the computed font size times the words' height on the screen over their untransformed height. The reading panels and the header are left out of every overlap measure (CP-710).

- `at_rest_every_stones_words_are_drawn_at_eleven_px_or_more` — layer 4 UI — fakes: none — every drawn size is at least 11.
- `at_rest_every_stones_words_lie_inside_their_stone` — layer 4 UI — fakes: none — every corner of the words' box lies inside the ellipse inscribed in its stone's on-screen box.
- `at_rest_nothing_in_the_scene_overlaps_a_stones_words` — layer 4 UI — fakes: none — each words box is apart from every other stone, gate, post, plate, ball and words box.
- `no_ball_at_the_top_of_its_hop_overlaps_any_stones_words` — layer 4 UI — fakes: none — every ball raised by the full 36px hop (`BALL_HOP.heightPx`) is apart from every words box, its own stone's included.
- `with_a_stone_at_the_top_of_its_lift_no_words_are_covered` — layer 4 UI — fakes: none — with any one stone raised by its 8px lift (`MOVE.liftPx`), the overlap measures hold.
- `turned_its_full_seven_degrees_toward_each_corner_every_stones_words_are_still_read_whole` — layer 4 UI — fakes: none — with the scene turned the full 7 degrees (`TURN.maxDegrees`) toward each window corner, the drawn-size, inside and overlap measures hold.
- `with_motion_stopped_every_stones_words_are_kept_and_read_whole` — layer 4 UI — fakes: none — with pause on and with reduced motion emulated, every stone keeps its words element and text, no animation runs, and the at-rest measures hold.
- `every_stones_words_are_painted_whole` — layer 4 UI — fakes: none — from a screenshot of the scene, the words' colour is found in the upper and the lower half of every words box; it is the proof CP-708 asks for.
- `the_painted_proof_fails_on_sunken_words` — layer 4 UI — fakes: none — with one stone's words drawn upright without the lift (a test-only class or inline CSSOM override set by the test), the check of `every_stones_words_are_painted_whole` reports that stone; seen failing as CP-708 requires.
- `no_two_stones_overlap_on_the_fullest_path` (in `tests/ui/scene-look.test.ts`) — layer 4 UI — fakes: none — replaces `a_nearer_stone_is_drawn_over_the_farther_stone_it_overlaps`, whose overlapping pair the rows no longer give: at both windows no two stones' on-screen ellipses overlap.
- `the_two_nearest_stones_and_their_ball_lie_clear_of_the_parts_the_header_and_the_trail_band` (in `tests/ui/scene-look.test.ts`) — layer 4 UI — fakes: none — runs at 960 by 900 as well as 1440 by 900 (CP-710), assertions otherwise unchanged.
- `the_stone_places_stand_in_rows_and_keep_their_contract_through_seventeen_stones` (in `tests/unit/scene-place.test.ts`) — layer 1 Unit — fakes: none — positions 0 to 16 fall in rows of about three by depth, each strictly farther than the one before, nearer than the first gate, strictly inside the plane; `the_reference_places_come_back_as_the_reference_fractions` follows the new places, and the other six tests pass unchanged.

#### Held by review

- `the_ball_stands_upright_with_its_foot_30px_farther_than_its_stones_centre` in `tests/ui/scene-look.test.ts` passes with its assertions unchanged — the diff is read to confirm it was not edited.
- `the_scene_draws_the_change_in_flight_from_near_to_far` in `tests/e2e/look-and-read.spec.ts` passes unchanged at the close.
- CP-710's panels: a reading panel covering part of a far stone in the 960 window is not a failure; the diff is read for any test that hides a panel to pass.

#### Implement

Infer from failing tests.
# Hint: Place stones by position into rows of three across the plane's width, with each next position a small step farther than the one before even inside a row, and size the stone so its words' on-screen box lies inside its on-screen ellipse at every depth. The painted proof screenshots the scene element (as `a_nearer_stone_is_drawn_over_the_farther_stone_it_overlaps` does), and checks that the words' colour appears in the lower part of each words box; a sunken half paints the stone's colour there instead. Prove it fails by drawing one stone's words without the lift.

#### Verification gate

Run from the worktree root: `(cd products/ka-desk/web && pnpm exec tsc --noEmit && pnpm exec vitest run tests/unit/scene-place.test.ts tests/ui/scene-words.test.ts tests/ui/scene-look.test.ts tests/ui/scene.test.ts tests/ui/scene-edges.test.ts tests/ui/move.test.ts && pnpm exec playwright test tests/e2e/look-and-read.spec.ts)`.

Pass criteria: this task's tests pass, and every other test in those files passes.

---

### Task 7: The design language says what is true of the stones (`docs/DESIGN.md`)

**Dependencies:** Task 6 (the stones' size and the words' type it records)
**Cites:**
- design § 1. Change Summary
- design § Sub-job G — the two documents
- spec CP-713

**What to build:** `docs/DESIGN.md`'s three plate sentences say what is true of the stones, the stones' size and path read as Task 6 left them, and the version and review notes record why.

#### Deliverables verified by review (no test asserts these — the gate is the diff)

- § *Colors*, "Scene words always have an opaque label plate; no readable text sits directly over translucent rays or moving water." — now says a stone's words stand on their own stone's flat colour, white on done and primary on running; every other scene word keeps its opaque plate; and still that no readable text sits over rays or moving water.
- The *Scene plate* paragraph — no longer gives step labels the plate: station, finish and seed labels keep {components.scene-label}, and a stone's words stand upright on it in {typography.scene} at the size Task 6 set.
- The *Rays* row under *Motion*, "all words remain on opaque plates" — now says every word stays on an opaque plate or its stone's flat colour.
- Every place that describes the stones' size or path describes the larger stones in rows of about three; no token changes unless CP-707 needed one in Task 6, and each such token change is named in the review note.
- `**Version:**` reads 13, with a one-line reason naming the stones' words; a new review note records the owner's words of 2026-12-30 ("the step name should be on the stones. white on the blue, blue on the current white"), why a stone's words need no plate, and that the rule stays for every other scene word.
- Nothing else moves: `git diff "$(git merge-base main HEAD)" -- products/ka-desk/docs/DESIGN.md`, from the worktree root, shows changes only at the places above.

#### Implement

Verified by review — no test.

#### Verification gate

Run from the worktree root: `git diff "$(git merge-base main HEAD)" -- products/ka-desk/docs/DESIGN.md`. The task changes no code, so no suite command reaches it.

Pass criteria: every criterion above is met on reading the diff; no file other than `docs/DESIGN.md` changes in this task.

---

### Task 8: The content standard's one exception (`docs/CONTENT.md`)

**Dependencies:** None
**Cites:**
- design § 1. Change Summary
- design § Sub-job G — the two documents
- spec CP-714
- spec CP-700
- spec CP-701

**What to build:** `docs/CONTENT.md` states one exception, beside the three rules CP-714 quotes, for a step's words on a stone of the project screen; its version and notes record why.

#### Deliverables verified by review (no test asserts these — the gate is the diff)

- § *Grammar and mechanics*, beside "Authored labels, headings and status words must use sentence case. Preserve the spelling of product names, role names and names supplied by a project." — one exception: a step's name on a stone of the project screen takes the plain form, each hyphen a space and a capital on every word, and a running audit names which audit ("Design Audit").
- Above the banned-word table, beside "Names, file paths, quoted questions and returned reasons must remain faithful to their source." — the same exception named, or pointed to.
- The exception says every other authored label keeps sentence case, and every other name, and every step name outside the scene, stays as given.
- `**Version:**` reads 5, with a one-line reason; the notes record the owner's words of 2026-12-30 ("Let's make the names "not technical". Capitalize, remove hyphens." and "Example Spec Review , Not Spec review").
- Nothing else moves: `git diff "$(git merge-base main HEAD)" -- products/ka-desk/docs/CONTENT.md` shows changes only at those places.

#### Implement

Verified by review — no test.

#### Verification gate

Run from the worktree root: `git diff "$(git merge-base main HEAD)" -- products/ka-desk/docs/CONTENT.md`. The task changes no code, so no suite command reaches it.

Pass criteria: every criterion above is met on reading the diff; no file other than `docs/CONTENT.md` changes in this task.
