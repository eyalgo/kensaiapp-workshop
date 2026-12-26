# Tech Lead instruction — 2026-12-26_keep-finished-steps-as-blue-stones: keep finished steps as blue stones

**Category:** feature
**Behaviour:** changing
**Language resolution:** Rust — step 1, `project.md` `Languages:` — packet `README.md` and its concern files opened; TypeScript — step 1, `project.md` `Languages:` — packet `README.md` and its concern files opened
**Product root:** products/ka-desk — every path below is relative to it.
**Size:** not shown — largest task: Task 8 — missing: the figures
**Scope:** the core keeps the steps of the change in flight that it saw running and decides which are done; the scene draws a done step as one blue stone and *Running now* lists it with the word `done`; the ledger marks a step that turns done or running again and keeps the mark of a done line the answer holds back; the same project opened again keeps the kept steps; the web bridge, the renderer and the stylesheet draw the word and the stone.

Gates run from the change worktree's root, as the card's `Test command:` does. The card names no unit-tier command, so every gate below names its own tests or a narrowed path, and none names the card's whole `Test command:`. The whole suite runs once, at the close, with every committed Behave scenario and `tests/e2e/look-and-read.spec.ts`.

---

## Project layout

```
products/ka-desk/
  crates/ka-desk-core/
    src/
      domain.rs                                          ← modified (re-exports LineState, LineStateKind, KeptSteps)
      domain/
        view.rs                                          ← modified (re-export)
        view/project.rs                                  ← modified (LineStateKind, LineState, Line.state, SceneObject.done)
        view/tests.rs                                    ← modified
        words.rs                                         ← modified (the done word)
        project.rs                                       ← modified (declares kept_steps, OpenProject.kept_steps, feeding, keep_steps)
        project/kept_steps.rs                            ← new (KeptSteps, ShownStep, ShownEntry)
        project/kept_steps/tests.rs                      ← new
        project/tests.rs                                 ← modified
        desk/opening.rs                                  ← modified (carries the kept steps through a reopening)
        desk/opening/tests/kept_changes.rs               ← modified
        desk/tests/change_marks.rs                       ← modified (edits only)
        desk/tests/change_marks/moves.rs                 ← modified (edits only)
        change_marks.rs                                  ← modified (held-back store; doc-test literal)
        change_marks/snapshot.rs                         ← modified (Answered.held_back, Drawn keeps a state kind)
        change_marks/compare.rs                          ← modified
        change_marks/place.rs                            ← modified (Line literal only)
        change_marks/tests.rs                            ← modified (literals only)
        change_marks/tests/running_now.rs                ← modified
        scene.rs                                         ← modified
        scene/moves.rs                                   ← modified
        scene/tests.rs                                   ← modified
        scene/moves/tests.rs                             ← modified
        project_screen/running.rs                        ← modified
        project_screen/changed.rs                        ← modified (Line literals only)
        project_screen/tests/running_now.rs              ← modified
        project_screen/tests/state_and_parts.rs          ← modified (literal only)
        reading_view.rs                                  ← modified (Line and Answered literals)
    tests/architecture/core-public-items.txt             ← modified (regenerated lines)
  web/
    src/bridge/port.ts                                   ← modified
    src/bridge/index.ts                                  ← modified
    src/view/project-view.ts                             ← modified
    src/view/scene.ts                                    ← modified
    src/style.css                                        ← modified
    tests/ui/project-view.test.ts                        ← modified
    tests/ui/text-only.test.ts                           ← modified
    tests/ui/scene.test.ts                               ← modified
    tests/ui/scene-look.test.ts                          ← modified
    tests/ui/reflow-and-contrast.test.ts                 ← modified
    tests/ui/support/fixtures.ts                         ← modified
```

No directory other than `crates/ka-desk-core/src/domain/project/kept_steps/` is created, and no `mod.rs` or index file. `crates/ka-desk-app`, `crates/ka-desk-core/src/ports` and `web/src/motion/` are not touched. The parts table (`docs/SDD.md` § 3) places the kept-step record, the ledger, the scene and *Running now* in `project-view` (`crates/ka-desk-core`), the reopening in `desk-dispatch`, and the web pieces in `surface-bridge` and `view-renderer`. The files above sit in the parts the design's § 2 table names.

## TL Review Notes

Decisions that diverged from `change_design.md` / `change_spec.md`, each with its reason:

- **Spec coverage checked:** every rule CP-672 to CP-690 and every Example row is reached by a sub-job and a § 5 row. CP-691 to CP-699 are checks on the build, carried by the gates and by `#### Held by review` lines. Nothing the spec asks for is missing from the design.
- **Sub-job H is folded into the tasks that change a public item.** The design lands the public-items list once, with whichever of A, B and C lands last. `crates/ka-desk-core/tests/architecture.rs` compares the list with the public items at every run, so the list would be red after each of the first two. Tasks 1, 2, 3, 4 and 7 each regenerate the lines their own public items change, and the list keeps agreeing with the code at every task. The design's atomic-landing edge for H is met task by task.
- **Task cut, sub-job B:** B holds the record and its rule, the feeding of `OpenProject`, and `keep_steps`. They are cut into Task 3 (`KeptSteps`, tested on its own), Task 4 (the project feeds it only from a valid answer, and takes the record kept from the same project) and Task 5 (the desk carries it through a reopening, the design's G). Each is testable without the next.
- **Task cut, sub-job C:** C holds the state compare and the held-back store. They are cut into Task 6 (a line whose state changes is marked updated) and Task 7 (`Answered.held_back` and the held-back records), because Task 7 changes the same two functions Task 6 changes and Task 6 stands alone. Task 7 carries the design's `Answered` literal fill-ins, since declaring the field and filling every literal have no green point between them.
- **Sub-jobs D and E, and G's Gap 11 test edits, are one task (Task 8).** The design states the first edge: stones keyed by the kept-step list beside step lines keyed by the old position, or the reverse, give the desk's published movements to the wrong stone. The twelve desk-level tests the spec's Gap 11 names assert the old order, the word `Updated` on the newly given step and the movement `[Some(key)]`; they go red the moment D and E land, so their edits land in the same task. The design's build sequence has them after C, D and E, which is where this task stands.
- **Sub-job F is its own task, in the review-verified shape (Task 2).** It is a copy string, which no test can assert before its user exists, and `words` is a public module, so the constant raises no unused-code warning. The first test that reads it is Task 8's. It stands before Task 8, since Task 8 uses it.
- **Reordered, K before J:** the design has K depend on J "for the looks its layer-4 tests measure". The tests that measure a look are `scene-look.test.ts` and `reflow-and-contrast.test.ts`, and they need the element and the class K draws, so they cannot go red or green before K. Task 10 (K) carries the tests that read structure and text, and Task 11 (J) carries the two look tests and the stylesheet. The two stay apart, and Task 11 depends on Task 10.
- **Sub-job I stands alone (Task 9) with no behaviour:** the design's § 5 gives it no row, and no test asserts a type. The check is the type gate. The fixtures it would need are optional fields, so they land with their first user in Task 10.
- **Files named by the design that hold no literal at base:** `project_screen/tests/stands.rs` is named for `Line` literal fill-ins, and its one `Line {` is a function's return type. No task touches it. Every `Line`, `SceneObject` and `Answered` literal found at base is in Task 1's or Task 7's file list; the compiler finds any that this list missed.
- **Behaviour added (Task 3):** `an_answer_repeated_unchanged_turns_nothing_done`, since the desk asks again on a short interval and the same answer arrives many times, and the rule must not turn a step done on a repeat (CP-672 item 2 needs a step not given before). `another_change_given_with_no_steps_still_empties_the_record` is added for the same reason as Example 18: the record goes when another change is named, whatever it gives.
- **Behaviour added (Task 8):** `gates_and_posts_are_never_done`, since the design's Sub-job A states it and no § 5 row asserts it.
- **Behaviour added (Task 11):** `a_done_word_wraps_inside_its_row_at_320_pixels_and_at_200_percent`, since the design's J caps the chip at its row's width and CP-690 keeps both columns straight, and no § 5 row measures it.
- **Held green inside red tasks:** Task 6's `a_nested_run_line_leaving_when_its_step_turns_done_draws_the_removal_line` passes at base, because a nested line that leaves already draws the removal line. It pins what the change keeps (Example 11, the design's Architect Review Note). Its line says so.
- **Items unused until a later task:** `KeptSteps::shown`, `KeptSteps::held_back`, `ShownStep` and `ShownEntry` (Task 3) have no caller outside tests until Task 8, and `OpenProject::keep_steps` (Task 4) has none until Task 5. The library build reports them as unused until then. So the gates of Tasks 3 and 4 do not run `cargo clippy -- -D warnings`, and the gates of Tasks 5 to 7 do not either. Task 8's gate does, and so does the close. Nothing is silenced with an attribute.
- **Hints carried:** B's two hints (Task 3), its feeding hint (Task 4), C's two hints (Tasks 6 and 7), J's (Task 11) and K's (Task 10). A, D, E, F, G and I read `None`. H's hint is carried as a sentence in each task that regenerates the list.
- **Stale comments carried:** three doc comments in the core say a stone or a line is keyed by a step's position in the answer. They are listed under *Corrections owed while there* and ride Task 8.
- **Packets read against the design:** the design's one visibility choice is `pub(crate)` for `ShownStep`, `ShownEntry`, `take`, `shown`, `held_back` and `keep_steps`, and every other new item is `pub` with a `///` worked example where the Rust packet asks for one (`conventions.md` § Documentation comments). The closed set `LineStateKind` is an enum in Rust and a union of string literals in TypeScript, as each packet asks. No packet line forces a signature the design left, so no override and no `deferred_decisions.md` entry is added. The two entries already there (a state word beside every step, and where UX-F2 step 3 puts the step list) are read and left standing.
- **Checked and unchanged:** every file the tasks touch is within its budget at its base and after the change, by the design's § 2 files table (the largest after the change, `desk/tests/change_marks.rs`, stays at 665 lines because its edits change words and one lookup). No import edge is added or removed, the parts table places each piece of logic in the part the design names, and no crate or package is added.

## Corrections owed while there

- `crates/ka-desk-core/src/domain/scene.rs:10` and `:28` — the doc comments say the scene draws "a stone for each step the running change waits on", each "marked running" → they say a stone for each kept step, a running step's stone marked running and a done step's marked done. Rides Task 8 (that task already opens this file).
- `crates/ka-desk-core/src/domain/scene/moves.rs:9` — the doc comment pairs a stone `stone-{i}` with the nested line `step-{i}` by the step's position in the answer → it pairs them by the suffix the kept-step list gives both. Rides Task 8 (that task already opens this file).
- `crates/ka-desk-core/src/domain/project_screen/running.rs:111` — the doc comment says "each step the change waits on, with its run where another step has the same name" → it lists each step the kept-step list draws, and a done step with no run line. Rides Task 8 (that task already opens this file).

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

### Task 1: The view's line state and done stone (`crates/ka-desk-core/src/domain/view/project.rs`, `crates/ka-desk-core/src/domain/view.rs`, `crates/ka-desk-core/src/domain.rs`, `crates/ka-desk-core/src/domain/view/tests.rs`, `crates/ka-desk-core/src/domain/reading_view.rs`, `crates/ka-desk-core/src/domain/project_screen/changed.rs`, `crates/ka-desk-core/src/domain/change_marks.rs`, `crates/ka-desk-core/src/domain/change_marks/place.rs`, `crates/ka-desk-core/src/domain/change_marks/tests.rs`, `crates/ka-desk-core/src/domain/scene.rs`, `crates/ka-desk-core/src/domain/scene/moves/tests.rs`, `crates/ka-desk-core/tests/architecture/core-public-items.txt`)

**Dependencies:** None
**Cites:**
- design § 1. Change Summary
- design § 2. Blast Radius
- design § 3. Sub-jobs
- design § Sub-job A — `domain::view` (the records)
- design § Sub-job H — `crates/ka-desk-core` unit frame
- spec CP-678
- spec CP-684
- spec CP-691

**What to build:** the view's two new records, with every existing struct literal of `Line` and `SceneObject` in the crate filled with the new field's empty value, so the crate compiles. Declare `LineStateKind` (one variant, `Done`, serialised `snake_case`), `LineState { kind, text }`, `Line.state: Option<LineState>` (no `state` key in the JSON when `None`), and `SceneObject.done: bool` (no `done` key when `false`). Re-export `LineState` and `LineStateKind` from `domain::view` and `domain`. Fill `state: None` and `done: false` in every literal in `reading_view.rs`, `project_screen/changed.rs`, `change_marks.rs` (its doc test), `change_marks/place.rs`, `change_marks/tests.rs`, `scene.rs`, `scene/moves/tests.rs` and `view/tests.rs`. A done stone is `done: true` and `running: false`; nothing in this task sets `done` to `true`. Give `LineState` and `LineStateKind` a `///` with a worked example, as the Rust packet asks of each public item. Regenerate the lines of `core-public-items.txt` that these items change the way the architecture test prints them (the test's failure diff), never by hand.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-core/src/domain/view/tests.rs`)

- `a_line_with_a_done_state_serialises_its_kind_and_its_word` — layer 1 Unit — fakes: none — a `Line` with `state: Some(LineState { kind: Done, text })` serialises with `"state": {"kind": "done", "text": <the text>}`.
- `a_line_without_a_state_carries_no_state_key` — layer 1 Unit — fakes: none — a `Line` with `state: None` serialises with no `state` key.
- `a_done_stone_serialises_done_true_and_not_running` — layer 1 Unit — fakes: none — a `SceneObject` with `done: true`, `running: false` serialises with `"done": true` and no `running` key.
- `a_stone_that_is_not_done_carries_no_done_key` — layer 1 Unit — fakes: none — a `SceneObject` with `done: false` serialises with no `done` key.
- Every existing `Line` and `SceneObject` test keeps its assertions; only their literals gain the new fields.

#### Implement

Infer from failing tests.

#### Verification gate

Run from the worktree root: `(cd products/ka-desk && cargo test -p ka-desk-core --lib -- domain::view && cargo test -p ka-desk-core --doc && cargo test -p ka-desk-core --test architecture && cargo clippy -p ka-desk-core --all-targets -- -D warnings)`.

Pass criteria: the four new tests, the doc tests and the architecture test pass, clippy reports nothing, and the library's tests compile with every literal filled.

---

### Task 2: The word `done` (`crates/ka-desk-core/src/domain/words.rs`, `crates/ka-desk-core/tests/architecture/core-public-items.txt`)

**Dependencies:** None
**Cites:**
- design § 1. Change Summary
- design § Sub-job F — `domain::words`
- design § Sub-job H — `crates/ka-desk-core` unit frame
- spec CP-684

**What to build:** one `pub const` in `domain::words` holding the state word of a done step, with the words `change_text.md` in the change folder gives for it (CP-684 fixes the word as `done`). Name it as its neighbours are named (`STEP`, `STEP_PLACE`). Add its line to `core-public-items.txt`, regenerated the way the architecture test prints it, never by hand.

#### Deliverables verified by review (no test asserts these — the gate is the diff)

- `crates/ka-desk-core/src/domain/words.rs` holds one new `pub const`, a `&str` — its value is exactly the done word in `change_text.md`, character for character, and no other string is added or changed in the file.
- `crates/ka-desk-core/tests/architecture/core-public-items.txt` gains the one line for that constant and no other line moves — the architecture test passes against it.

#### Implement

Verified by review — no test.

#### Verification gate

Run from the worktree root: `(cd products/ka-desk && cargo test -p ka-desk-core --test architecture && cargo clippy -p ka-desk-core --all-targets -- -D warnings)`.

Pass criteria: every criterion above is met on reading the diff; the architecture test passes and clippy reports nothing.

---

### Task 3: The kept-step record and its done rule (`crates/ka-desk-core/src/domain/project/kept_steps.rs`, `crates/ka-desk-core/src/domain/project/kept_steps/tests.rs`, `crates/ka-desk-core/src/domain/project.rs`, `crates/ka-desk-core/src/domain.rs`, `crates/ka-desk-core/tests/architecture/core-public-items.txt`)

**Dependencies:** None
**Cites:**
- design § 1. Change Summary
- design § Sub-job B — `domain::project` and its new child `domain::project::kept_steps`
- design § Sub-job H — `crates/ka-desk-core` unit frame
- design § 4. Code Strategy
- design § Architect Review Notes
- spec CP-672
- spec CP-673
- spec CP-674
- spec CP-675
- spec CP-676
- spec CP-677
- spec CP-680

**What to build:** `KeptSteps`, the in-memory record of the steps of one named change that usable answers gave, with the done rule and the ordered list to draw. `project.rs` declares `mod kept_steps;` and re-exports `KeptSteps`; `domain.rs` re-exports it again. Nothing here touches `OpenProject` yet.

- `pub struct KeptSteps` — `Debug, Clone, Default, PartialEq, Eq`, private fields, a `///` with a worked example.
- `pub(crate) fn KeptSteps::take(&mut self, answer: &ChangeStep)` — only an answer whose status is `Running` and whose `change` is `Some(name)` changes the record. A different `name` empties it and keeps `name`. Each kept step the answer gives no entry for, and which is not yet done, turns done when the answer gives at least one step that was not in the most recent answer that gave that kept step an entry. Each step the answer gives is kept as given: it stops being done, its most recent giving answer becomes this one with this answer's run count for it, and a step kept for the first time takes the next place, steps first given by one answer taking that answer's order. Any other answer changes nothing.
- `pub(crate) fn KeptSteps::shown<'a>(&'a self, held: &'a ChangeStep) -> Vec<ShownStep<'a>>` — nearest first. `held` running and naming the record's change: every kept step in place order, a step the answer gives as running with one entry per run in the answer's run order, a step it does not give drawn done when done and left out otherwise; then any step `held` gives that the record does not keep, in the answer's order, as running. `held` running with no name: the answer's own steps alone, as running, grouped by step at the place each first appears, no kept step. Any other `held`: empty.
- `pub(crate) struct ShownStep<'a> { name, done, entries }` (a done step has exactly one entry) and `pub(crate) struct ShownEntry<'a> { suffix, run }` (`run` is `None` on a done step's entry). The `suffix` is the one source of both keys: a named step at place `p` gives `{p}` for its first run and `{p}-{r}` for its run `r` from 1, a done step gives `{p}`, and a nameless change's step gives `unnamed-{p}` and `unnamed-{p}-{r}`.
- `pub(crate) fn KeptSteps::held_back(&self, held: &ChangeStep) -> Vec<String>` — the suffixes of the done steps the record keeps that `shown(held)` does not draw. Empty when `held` is running and names the record's change, and when no step is done.

Regenerate the lines of `core-public-items.txt` these items change the way the architecture test prints them (the test's failure diff), never by hand.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-core/src/domain/project/kept_steps/tests.rs`)

An answer is written `{a, b}`: a running answer for one change, giving one entry for each step named, `{}` giving none. Unless said, the change is named and the same throughout.

- `a_step_the_walk_went_past_is_done_and_the_next_is_running` — layer 1 Unit — fakes: none — `{plan}` then `{review}`: `shown` gives `plan` done at place 0 and `review` running at place 1.
- `a_step_given_again_keeps_its_place_and_a_new_step_stands_farther` — layer 1 Unit — fakes: none — `{plan, build}` then `{review, build}`: the order is `plan` (done), `build` (running), `review` (running).
- `a_step_with_nothing_taking_its_place_is_not_done_and_is_not_shown` — layer 1 Unit — fakes: none — `{plan, review}` then `{plan}`: `review` is neither done nor shown; then `{}`: `plan` is neither done nor shown.
- `a_done_step_stays_done_when_a_later_answer_gives_nothing_new` — layer 1 Unit — fakes: none — `{plan}`, `{review}`, `{}`: `plan` stays done and `review` is not shown.
- `a_step_that_left_turns_done_at_a_later_answer_that_gives_a_new_step` — layer 1 Unit — fakes: none — `{plan}`, `{plan, review}`, `{plan, close}`: `review` is done at place 1 and `close` is running at place 2.
- `any_later_answer_counts_not_only_the_next` — layer 1 Unit — fakes: none — `{plan, review}`, `{plan}`, `{close}`: `plan` and `review` are both done, in the order `plan`, `review`, `close`.
- `a_step_that_left_and_comes_back_is_running_at_its_place` — layer 1 Unit — fakes: none — `{plan, review}`, `{plan}`, `{plan, review}`: `review` is running again at place 1.
- `a_done_step_given_again_is_running_again_at_its_place` — layer 1 Unit — fakes: none — `plan` done, then `{plan, close}`: `plan` is running at place 0.
- `parallel_runs_leaving_one_by_one_keep_the_step_running` — layer 1 Unit — fakes: none — `{plan run-1, plan run-2}` then `{plan run-1, review}`: `plan` is running with one entry.
- `parallel_runs_all_leaving_give_one_done_entry_with_no_run` — layer 1 Unit — fakes: none — `{plan run-1, plan run-2}` then `{review}`: `plan` is done with exactly one entry and `run` is `None`.
- `a_first_answer_keeps_only_the_steps_it_gives` — layer 1 Unit — fakes: none — a first answer `{design}`: one shown step, nothing else kept.
- `an_ended_answer_shows_nothing_and_the_last_step_is_never_done` — layer 1 Unit — fakes: none — `{close}` then an `Ended` answer: `shown` is empty and `close` was never done.
- `an_answer_whose_status_is_not_running_leaves_the_record_unchanged` — layer 1 Unit — fakes: none — for each of `NoStateFile`, `Unreadable`, `NotAChangeWalk`, `Ended` and `NothingPending`, even with a `change` and steps in the answer: the record is unchanged and `shown` for it is empty.
- `a_running_change_with_no_name_adds_nothing_and_shows_only_its_own_steps` — layer 1 Unit — fakes: none — `plan` seen, then a running answer with no name: the record is unchanged, `plan` is not done, and `shown` gives only the nameless answer's own steps with `unnamed-` suffixes.
- `a_done_step_is_shown_again_when_the_named_change_returns` — layer 1 Unit — fakes: none — `plan` done for `x`, a nameless answer, then `x` with `{review}`: `plan` is shown done again at place 0.
- `another_change_empties_the_record_and_keeps_the_new_ones_steps` — layer 1 Unit — fakes: none — `a` with a done `plan`, then `b` running with `{plan, build}`: the record keeps only `b`'s two steps, both running, none done.
- `another_change_given_with_no_steps_still_empties_the_record` — layer 1 Unit — fakes: none — `a` with a done `plan`, then `b` running with `{}`: nothing of `a` is shown or held back, and `plan` is not done.
- `an_answer_repeated_unchanged_turns_nothing_done` — layer 1 Unit — fakes: none — `{plan, build}` given twice, then a third time: no step is done and both stay running at their places.
- `held_back_lists_the_done_steps_for_a_held_answer_that_does_not_name_the_change` — layer 1 Unit — fakes: none — after `plan` is done, `held_back` for a nameless held answer and for an `Ended` one lists `plan`'s suffix; it is empty for a held answer naming the record's change, and empty when no step is done.
- `suffixes_follow_the_place_and_the_run` — layer 1 Unit — fakes: none — a named step at place `p` gives `p`, its further runs `p-1`, `p-2`; a done step gives `p`; a nameless step gives `unnamed-p`.
- `interleaved_runs_of_one_step_stand_together_at_its_place` — layer 1 Unit — fakes: none — `{plan run-1, build, plan run-2}`: `plan`'s two entries stand together, then `build`.
- `a_held_value_the_record_never_took_is_drawn_as_running_in_the_answers_order` — layer 1 Unit — fakes: none — `shown` for a value set without `take` gives its steps as running in the answer's order.

#### Implement

Infer from failing tests.

# Hint: One entry per kept step, in a list whose index is the step's place: the step's name, whether it is done, the set of step names the most recent answer giving it gave, and that answer's run count for it. Read the answer's step names once into a set; turn done first (against each kept step's own stored set), then record the given steps in the answer's order, so a step given by this answer never turns done by it. For `shown` and `held_back`, walk the kept list in place order and look each step up in the held answer's entries; a step's running entries are the held entries with its name, in the order the answer gives them. Build every suffix in one function so the scene's and *Running now*'s keys cannot drift apart.

#### Verification gate

Run from the worktree root: `(cd products/ka-desk && cargo test -p ka-desk-core --lib -- domain::project::kept_steps && cargo test -p ka-desk-core --doc && cargo test -p ka-desk-core --test architecture)`. This task does not run `cargo clippy -- -D warnings`: `shown`, `held_back`, `ShownStep` and `ShownEntry` have no caller outside tests until Task 8.

Pass criteria: the 22 tests above, the doc tests and the architecture test pass.

---

### Task 4: The open project keeps the steps its valid answers give (`crates/ka-desk-core/src/domain/project.rs`, `crates/ka-desk-core/src/domain/project/tests.rs`, `crates/ka-desk-core/tests/architecture/core-public-items.txt`)

**Dependencies:** Task 3
**Cites:**
- design § 1. Change Summary
- design § Sub-job B — `domain::project` and its new child `domain::project::kept_steps`
- design § Sub-job H — `crates/ka-desk-core` unit frame
- spec CP-675
- spec CP-676
- spec CP-689

**What to build:** `OpenProject` gains `pub kept_steps: KeptSteps`, empty from `OpenProject::new`. `apply_change_step` hands the answer's value to `KeptSteps::take` when, and only when, the answer landed valid (the case that sets `change_step.value`); a refused, unusable, lost, older-generation or other-opening answer never reaches it. Add `pub(crate) fn keep_steps(&mut self, kept: Option<&KeptSteps>)`, which takes the record kept from the same project opened before, on a project just made and before its first answer; `None` leaves it empty. Regenerate the lines of `core-public-items.txt` that `OpenProject` changes the way the architecture test prints them, never by hand.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-core/src/domain/project/tests.rs`)

- `a_valid_change_step_answer_reaches_the_record` — layer 1 Unit — fakes: none — `OpenProject` takes `Answer` values — a valid answer for the open project's opening and the current generation leaves its steps in `kept_steps`.
- `a_refused_unusable_lost_older_or_other_opening_answer_never_reaches_the_record` — layer 1 Unit — fakes: none — each of a refused answer, an unusable one, a lost one, one from an older generation and one for another opening leaves `kept_steps` as it was.
- `while_lost_no_step_turns_done_and_the_first_valid_answer_after_counts` — layer 1 Unit — fakes: none — after a loss, an answer the project does not take turns nothing done; the first valid answer after the server answers again counts like any other.
- `keep_steps_carries_the_record_and_none_leaves_it_empty` — layer 1 Unit — fakes: none — `keep_steps(Some(..))` gives the project that record; `keep_steps(None)` leaves it empty.

#### Implement

Infer from failing tests.

# Hint: `apply_change_step` already learns the landing from `apply`; take the value from the slot only on the valid landing. `keep_steps` mirrors `keep_journey_change`.

#### Verification gate

Run from the worktree root: `(cd products/ka-desk && cargo test -p ka-desk-core --lib -- domain::project && cargo test -p ka-desk-core --doc && cargo test -p ka-desk-core --test architecture)`. This task does not run `cargo clippy -- -D warnings`: `keep_steps` has no caller outside tests until Task 5.

Pass criteria: the four new tests, every existing `domain::project` test, the doc tests and the architecture test pass.

---

### Task 5: The same project opened again keeps its kept steps (`crates/ka-desk-core/src/domain/desk/opening.rs`, `crates/ka-desk-core/src/domain/desk/opening/tests/kept_changes.rs`)

**Dependencies:** Task 4
**Cites:**
- design § 1. Change Summary
- design § Sub-job G — `domain::desk`
- design § 5. Test Additions
- spec CP-676

**What to build:** `opening::open` hands the kept steps of the same project opened before to `OpenProject::keep_steps`, beside the journey reading's change it already carries. Another project, or none open before, hands `None`.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-core/src/domain/desk/opening/tests/kept_changes.rs`)

- `the_same_project_opened_again_keeps_its_kept_steps` — layer 1 Unit — fakes: `mockall`'s checked mocks of the desk's ports, through `DeskPorts`, as the file's other tests — `plan` is done, the same project is opened again from the header, and the new `OpenProject` holds the record.
- `another_project_opened_then_this_one_again_starts_with_no_kept_steps` — layer 1 Unit — fakes: the same — `plan` is done, another project is opened, then this one again: the record is empty.

#### Implement

Infer from failing tests.

#### Verification gate

Run from the worktree root: `(cd products/ka-desk && cargo test -p ka-desk-core --lib -- domain::desk::opening)`.

Pass criteria: the two new tests and every existing `domain::desk::opening` test pass.

---

### Task 6: A line whose state changes is marked updated (`crates/ka-desk-core/src/domain/change_marks/snapshot.rs`, `crates/ka-desk-core/src/domain/change_marks/compare.rs`, `crates/ka-desk-core/src/domain/change_marks/tests/running_now.rs`)

**Dependencies:** Task 1
**Cites:**
- design § 1. Change Summary
- design § Sub-job C — `domain::change_marks`
- spec CP-685

**What to build:** the ledger's record of a drawn line keeps the line's state kind beside its words. A line paired with its record (by words, then by key, as today) keeps the record's mark when both its words and its state kind are the record's, and is marked updated when either differs. The held-back store and `Answered.held_back` are Task 7's.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-core/src/domain/change_marks/tests/running_now.rs`)

- `a_nested_line_whose_words_stay_and_whose_state_turns_done_is_marked_updated` — layer 1 Unit — fakes: none — the ledger is a value — a step line `Step: plan` drawn with no state, then drawn again with the same words and a `done` state, reads `Updated · just now`.
- `a_nested_line_whose_state_goes_is_marked_updated` — layer 1 Unit — fakes: none — the same line drawn done, then drawn again with no state, reads `Updated · just now`.
- `a_line_with_the_same_words_and_the_same_state_keeps_its_mark` — layer 1 Unit — fakes: none — drawn done twice, the second drawing gives it no new mark and the standing mark keeps its first-shown age.
- `a_nested_line_not_in_the_view_before_that_comes_back_done_is_marked_new` — layer 1 Unit — fakes: none — a step line with no record among its siblings, drawn with a `done` state, reads `New · just now`.
- `a_nested_run_line_leaving_when_its_step_turns_done_draws_the_removal_line` — layer 1 Unit — fakes: none — a step line with an `Identified as` line under it, drawn again done with only its place line, ends the part with the removal line. This test holds at the base: a nested line that leaves already draws it. It pins what the change keeps (Example 11).

#### Implement

Infer from failing tests.

# Hint: The record of a line carries its state's kind; the paired-line check that decides "keep the mark" compares words and that kind. Pairing itself stays on words, then key, so a line turning done pairs with itself and is marked updated.

#### Verification gate

Run from the worktree root: `(cd products/ka-desk && cargo test -p ka-desk-core --lib -- domain::change_marks)`.

Pass criteria: the four red tests pass, the held-green test passes, and every existing `domain::change_marks` test passes unchanged.

---

### Task 7: A done line the answer holds back keeps its mark (`crates/ka-desk-core/src/domain/change_marks.rs`, `crates/ka-desk-core/src/domain/change_marks/snapshot.rs`, `crates/ka-desk-core/src/domain/change_marks/compare.rs`, `crates/ka-desk-core/src/domain/change_marks/tests/running_now.rs`, `crates/ka-desk-core/src/domain/change_marks/tests.rs`, `crates/ka-desk-core/src/domain/reading_view.rs`, `crates/ka-desk-core/src/domain/project_screen/tests/state_and_parts.rs`, `crates/ka-desk-core/tests/architecture/core-public-items.txt`)

**Dependencies:** Task 6
**Cites:**
- design § 1. Change Summary
- design § Sub-job C — `domain::change_marks`
- design § Sub-job H — `crates/ka-desk-core` unit frame
- design § Architect Review Notes
- spec CP-673
- spec CP-677
- spec CP-685

**What to build:** `Answered` gains `pub held_back: Vec<String>`, the keys of lines this answer holds back from this drawing, empty for every answer but the change step's. Fill `held_back: Vec::new()` in every existing struct literal of `Answered`, the doc tests of `change_marks.rs` and `change_marks/snapshot.rs` included, `reading_view::answered_group` and the literals in `change_marks/tests.rs` and `project_screen/tests/state_and_parts.rs`. Then the ledger behaviour:

- A record whose key the answer lists in `held_back`, and which this drawing does not draw, is kept in its group as it stood, wherever in the drawn tree it last stood, and its not being drawn is no line leaving.
- A drawn line that finds no record among its siblings, and the lines under a line newly drawn, take the mark of a kept held-back record with the same key and words, at that mark's first-shown age, and are not marked new for coming back.
- A held-back record is dropped once an answer no longer lists its key, or once it is drawn again. No mark taken back from a held-back record is among `first_given`.

Regenerate the lines of `core-public-items.txt` that `Answered` changes the way the architecture test prints them, never by hand.

#### Behaviours to verify (developer adds tests to `crates/ka-desk-core/src/domain/change_marks/tests/running_now.rs`)

- `a_held_back_done_line_that_is_not_drawn_leaves_no_removal_line_and_keeps_its_record` — layer 1 Unit — fakes: none — the ledger is a value — a done step line drawn, then an answer listing its key as held back and not drawing it: no removal line, and the record stands.
- `a_held_back_line_drawn_again_carries_its_earlier_mark_at_its_first_shown_age` — layer 1 Unit — fakes: none — the line drawn again with the same words and state carries the mark it carried, at its first-shown age (a drawing at least a minute later reads the old age, not `just now`), and nothing for coming back, and its mark's key is not among `first_given` (Example 17).
- `a_parent_leaving_still_draws_the_removal_line_with_a_held_back_line_under_it` — layer 1 Unit — fakes: none — a held-back line whose parent leaves (the walk ended) still ends the part with the removal line.
- `a_line_drawn_again_under_a_newly_drawn_parent_takes_its_kept_mark` — layer 1 Unit — fakes: none — the line drawn under a newly drawn parent takes the kept record's mark and is not marked new.
- `a_held_back_record_a_later_answer_no_longer_lists_is_dropped_and_the_line_drawn_after_is_marked_new` — layer 1 Unit — fakes: none — the kept steps went; the line drawn after that is marked `New`.
- `an_answer_with_no_held_back_keys_changes_nothing_for_any_other_group` — layer 1 Unit — fakes: none — every group but the change step's draws and marks as before.

#### Implement

Infer from failing tests.

# Hint: The held-back store sits on the group beside its drawn lines. Collect it before comparing: every record in the group's earlier tree and earlier store whose key the answer holds back. After comparing, keep those the new tree does not draw. In the comparison, an unpaired earlier line whose key is held back does not set "left"; an unpaired new line, and each line under a newly drawn one, looks its key and words up in the store before it is marked new. Keep the store's records out of the drawn lines' order, so `place::write_marks` still zips each drawn line with its own record.

#### Verification gate

Run from the worktree root: `(cd products/ka-desk && cargo test -p ka-desk-core --lib -- domain::change_marks domain::project_screen && cargo test -p ka-desk-core --doc && cargo test -p ka-desk-core --test architecture)`. This task does not run `cargo clippy -- -D warnings`, for the unused items Task 3 names.

Pass criteria: the six new tests, every existing `domain::change_marks` and `domain::project_screen` test, the doc tests and the architecture test pass.

---

### Task 8: The scene and *Running now* draw the kept steps (`crates/ka-desk-core/src/domain/scene.rs`, `crates/ka-desk-core/src/domain/scene/moves.rs`, `crates/ka-desk-core/src/domain/scene/tests.rs`, `crates/ka-desk-core/src/domain/scene/moves/tests.rs`, `crates/ka-desk-core/src/domain/project_screen/running.rs`, `crates/ka-desk-core/src/domain/project_screen/tests/running_now.rs`, `crates/ka-desk-core/src/domain/desk/tests/change_marks.rs`, `crates/ka-desk-core/src/domain/desk/tests/change_marks/moves.rs`)

**Dependencies:** Task 1, Task 2, Task 3, Task 4, Task 6, Task 7
**Cites:**
- design § 1. Change Summary
- design § Sub-job D — `domain::scene`
- design § Sub-job E — `domain::project_screen`
- design § Sub-job G — `domain::desk`
- design § Architect Review Notes
- spec CP-672
- spec CP-673
- spec CP-677
- spec CP-678
- spec CP-679
- spec CP-680
- spec CP-681
- spec CP-684
- spec CP-685
- spec CP-690

**What to build:** both parts draw from the one ordered list `KeptSteps::shown` gives for the change-step status's value, so the parts say what the scene shows.

- `scene::scene_of` draws, nearest first, one stone per entry of the list, keyed `stone-{suffix}`: `running: true` for a running entry, `done: true` for a done one; then the gates and posts as today, all with `done: false`. `with_moves` gives no movement to a stone that is done.
- `project_screen::running` draws the change line's nested lines from the same list, one line per entry keyed `step-{suffix}` with the words `Step: {step name}`: a running entry carries `Identified as {run name}` under it where its step has more than one entry, then the place line, as today; a done entry carries `state: Some(LineState { kind: Done, text: <the done word from Task 2> })` and only the place line under it. The change-step `Answered` it builds lists `step-{suffix}` for each suffix `KeptSteps::held_back` gives, whenever the change-step reading's value is drawn.
- The twelve desk-level tests of the spec's Gap 11 change as below, with every other assertion they carry unchanged.
- Correct the three doc comments listed under *Corrections owed while there*.

#### Behaviours to verify (developer adds or edits tests in the files named)

- `an_open_project_fed_plan_then_review_draws_a_done_stone_then_a_running_stone` — layer 1 Unit — fakes: none — `scene/tests.rs`; `stone-0` is done and not running, `stone-1` is running and not done.
- `the_done_stone_is_still_drawn_while_the_server_is_lost` — layer 1 Unit — fakes: none — `scene/tests.rs`; the scene keeps the done stone as last drawn.
- `no_kept_stone_is_drawn_for_a_nameless_held_answer_an_ended_one_or_a_reading_not_offered` — layer 1 Unit — fakes: none — `scene/tests.rs`; each of those draws no stone for a kept step.
- `gates_and_posts_are_never_done` — layer 1 Unit — fakes: none — `scene/tests.rs`; with a done stone drawn, every gate and post has `done: false`.
- `two_steps_of_one_name_are_two_stones_with_their_own_keys` (modified) — it expects `["stone-0", "stone-0-1"]` in place of `["stone-0", "stone-1"]`, and still proves the two stones have keys of their own.
- `a_done_stone_whose_line_carries_a_first_given_mark_gets_no_movement_while_a_running_stone_beside_it_does` — layer 1 Unit — fakes: none — `scene/moves/tests.rs`; a done stone gets `moves: None` even when its line's mark and the change line's mark are in `first_given`.
- `plan_then_review_lists_a_done_step_line_with_its_state_and_a_running_step_line_with_none` — layer 1 Unit — fakes: none — `project_screen/tests/running_now.rs`; `step-0` reads `Step: plan` with the `done` state and only the place line under it, then `step-1` reads `Step: review` with no state.
- `parallel_runs_of_a_done_step_are_one_line_with_no_identified_as_line` — layer 1 Unit — fakes: none — `project_screen/tests/running_now.rs`; `{plan run-1, plan run-2}` then `{review}`.
- `the_place_line_stands_under_every_step_line_done_or_running` — layer 1 Unit — fakes: none — `project_screen/tests/running_now.rs`; every step line keeps `Its place in the chain can't be shown yet.`
- `the_change_step_group_lists_the_held_back_keys_for_a_nameless_held_answer_and_none_for_the_kept_change` — layer 1 Unit — fakes: none — `project_screen/tests/running_now.rs`; `step-0` is listed as held back after `plan` was done and the held answer names no change, and nothing is listed for a held answer naming the kept change.
- `a_done_lines_words_are_the_step_words_and_its_state_is_exactly_the_done_word` — layer 1 Unit — fakes: none — `project_screen/tests/running_now.rs`; the line's words are `Step: {name}` only, and its state text is the done word from `words`, with nothing that says passed, approved, succeeded, merged or when it ended.
- Desk-level edits in `desk/tests/change_marks.rs` — in `a_published_change_is_marked_and_a_tick_that_changes_nothing_publishes_nothing`, `the_same_project_opened_again_by_name_keeps_the_mark_with_its_age`, `another_screen_advances_nothing_and_the_next_project_view_marks_the_change_at_just_now`, `pending_refused_and_superseded_openings_keep_the_published_opening_serial`, `published_marks_keep_both_lifetimes_across_independent_readings`, `same_project_reopening_keeps_both_stamps_through_the_journey_only_view`, `a_newer_running_answer_after_reopening_compares_with_the_last_drawn_answer` and `a_withdrawal_or_return_gives_the_header_its_mark_and_the_return_mark_replaces_the_updated_one`, the newly given step's mark word changes from `Updated` to `New`, at the same age and key. Where one of them looks the newly given step's line up by its old position, it looks it up at the step's new key (`step-1` where `plan` gave way to `review`).
- Desk-level edits in `desk/tests/change_marks/moves.rs` — `a_mark_that_ages_to_two_minutes_gives_no_moves` and `lost_with_a_standing_mark_and_answering_with_the_same_steps_draws_it_again_and_moves_nothing` change `Updated` to `New`; `a_step_change_gives_the_published_stone_moves_and_the_next_view_has_none` and `lost_while_plan_runs_and_answering_with_review_gives_moves_in_the_first_view_after` expect the scene's movements `[None, Some(key)]` in place of `[Some(key)]` (`plan`'s done stone first and not moving, `review`'s stone moving by its mark), and keep asserting that the movement is given once, in the view named.

#### Held by review

- The view holds only the step names the journey server gives and whether each step is done (CP-695, NFDR QC-31) — covered by no test: held by reading the diff, which adds `state` on a line and `done` on a stone and nothing else to the view.
- A done stone and its line appear in the same view as the answer that makes the step done (CP-696) — the Behave scenario at `features/ka_desk_keeps_finished_steps_as_blue_stones.feature:19` checks it within 2 seconds at the close; no unit test measures time.

#### Implement

Infer from failing tests.

#### Verification gate

Run from the worktree root: `(cd products/ka-desk && cargo test -p ka-desk-core --lib && cargo test -p ka-desk-core --doc && cargo test -p ka-desk-core --test architecture && cargo clippy -p ka-desk-core --all-targets -- -D warnings)`. This is the first task whose clippy run sees every item used. The whole core library runs here because the task changes how every reading's lines and stones are keyed.

Pass criteria: the new and edited tests pass, every other test of the core library passes unchanged, the doc tests and the architecture test pass, and clippy reports nothing.

---

### Task 9: The bridge carries the line state and the done flag (`web/src/bridge/port.ts`, `web/src/bridge/index.ts`)

**Dependencies:** None
**Cites:**
- design § 1. Change Summary
- design § Sub-job I — `web/src/bridge`
- spec CP-691

**What to build:** `export type LineStateKind = "done";` `export type LineState = { readonly kind: LineStateKind; readonly text: string };` `Line.state?: LineState` and `SceneObject.done?: boolean`, each with its TSDoc contract, as the neighbouring types carry. `index.ts` re-exports `LineState` and `LineStateKind` as types, beside `Line`.

#### Implement

No spec tests — implement per project layout above.

#### Verification gate

Run from the worktree root: `(cd products/ka-desk/web && pnpm exec tsc --noEmit)`.

Pass criteria: `tsc --noEmit` reports no error, with every existing fixture the layer-4 tests build still typing.

---

### Task 10: The renderer draws the state word and the done stone (`web/src/view/project-view.ts`, `web/src/view/scene.ts`, `web/tests/ui/project-view.test.ts`, `web/tests/ui/text-only.test.ts`, `web/tests/ui/scene.test.ts`, `web/tests/ui/support/fixtures.ts`)

**Dependencies:** Task 9
**Cites:**
- design § 1. Change Summary
- design § Sub-job K — `web/src/view`
- spec CP-684
- spec CP-686
- spec CP-691
- spec CP-693
- spec CP-694

**What to build:** `project-view.ts` draws a line's `state`, when present, as its own element inside the line, beside the line's own words and before its mark, its words set as text from `state.text` and its kind given to the stylesheet as a data attribute from `state.kind`; a line whose `state` goes takes the element off the page. `scene.ts` toggles a done look's class on a stone whose record says `done`, as it toggles the running look today; a done stone carries no mark, so it has no ball. The renderer sorts, filters and derives nothing: it draws the lines and stones in the order the view gives. `fixtures.ts` gains a fixture line with a `done` state and a fixture done stone. Name the class and the attribute so that the stylesheet task can read them off this task's code.

#### Behaviours to verify (developer adds tests to the files named)

- `a_line_with_a_done_state_draws_the_word_in_its_own_element_beside_the_words_and_before_the_mark` — layer 4 UI — fakes: none — the view drawn is a fixture — `project-view.test.ts`; the word is in its own element inside the line, outside the nested list, carrying the kind `done`, after the line's words and before its mark.
- `a_newer_view_without_the_state_takes_the_element_off` — layer 4 UI — fakes: none — `project-view.test.ts`.
- `the_step_lines_stand_in_the_order_the_view_gives` — layer 4 UI — fakes: none — `project-view.test.ts`; a view giving a running step line before a done one is drawn in that order.
- `a_step_turning_done_while_focus_is_in_the_project_name_field_keeps_the_text_and_focus_and_announces_nothing` — layer 4 UI — fakes: none — `project-view.test.ts`.
- `a_done_step_named_with_markup_shows_those_characters_and_adds_no_element` — layer 4 UI — fakes: none — `text-only.test.ts`; a done step named `<img src=x onerror=alert(1)>`.
- `a_stone_the_view_marks_done_carries_the_done_class_and_no_ball` — layer 4 UI — fakes: none — `scene.test.ts`.
- `stones_the_view_gives_as_done_running_running_stand_at_their_places_in_that_order` — layer 4 UI — fakes: `Motion`, the recording motion the file's tests already hand `createScene` — `scene.test.ts`.
- `a_done_stone_the_view_gives_no_moves_is_never_handed_to_motion` — layer 4 UI — fakes: `Motion`, the same — `scene.test.ts`.

#### Implement

Infer from failing tests.

# Hint: Set the word through `textContent` and the kind through `dataset`, so a step name or a word holding markup stays text (QC-18). The element is kept per line and taken off the page when `state` goes, as `old` is today.

#### Verification gate

Run from the worktree root: `(cd products/ka-desk/web && pnpm exec tsc --noEmit && pnpm exec vitest run tests/ui/project-view.test.ts tests/ui/text-only.test.ts tests/ui/scene.test.ts)`.

Pass criteria: the eight new tests pass, every other test in the three files passes, and `tsc --noEmit` reports no error.

---

### Task 11: The done chip and the done stone take their looks (`web/src/style.css`, `web/tests/ui/scene-look.test.ts`, `web/tests/ui/reflow-and-contrast.test.ts`)

**Dependencies:** Task 10
**Cites:**
- design § 1. Change Summary
- design § Sub-job J — `web/src/style.css`
- spec CP-678
- spec CP-682
- spec CP-687
- spec CP-688
- spec CP-690

**What to build:** two rules, on the element and the class Task 10 draws. A line's state element of kind `done` is drawn on `DESIGN.md`'s `{components.chip-done}`: `{colors.primary}` words on a `{colors.white}` ground, the chip's pill radius, padding and typography, with the ink outline every chip here carries, and capped at its row's width so a long word wraps inside it. A done stone is one flat fill of `{colors.primary}` with no ink ring, keeping a stone's shape, size, shadow and stacking.

#### Behaviours to verify (developer adds tests to the files named)

- `a_done_stone_is_filled_with_the_primary_colour_with_no_ink_ring_and_no_ball_and_differs_from_a_running_and_an_ink_stone` — layer 4 UI — fakes: none — `scene-look.test.ts`.
- `a_done_stone_holds_three_to_one_against_the_water_behind_it` — layer 4 UI — fakes: none — `scene-look.test.ts`.
- `with_pause_on_and_with_reduced_motion_emulated_a_done_stone_runs_no_animation` — layer 4 UI — fakes: none — `scene-look.test.ts`; both settings, with the word and the stone still drawn.
- `the_done_word_stands_on_an_outlined_rounded_chip_with_primary_words_on_white_holding_four_and_a_half_to_one` — layer 4 UI — fakes: none — `reflow-and-contrast.test.ts`.
- `a_done_word_wraps_inside_its_row_at_320_pixels_and_at_200_percent` — layer 4 UI — fakes: none — `reflow-and-contrast.test.ts`; the chip never overflows its row, and the right column stays straight.

#### Implement

Infer from failing tests.

# Hint: The header's state chip (`.header-state`, `.header-mark`) is the house form of a chip; the done chip takes that base with `{colors.primary}` words. The running stone's rule is the model for the done stone's, without its ink ring.

#### Verification gate

Run from the worktree root: `(cd products/ka-desk/web && pnpm exec tsc --noEmit && pnpm exec vitest run tests/ui/scene-look.test.ts tests/ui/reflow-and-contrast.test.ts tests/ui/styles.test.ts && pnpm exec playwright test tests/e2e/look-and-read.spec.ts)`.

Pass criteria: the five new tests pass, every other test in the three files passes, the end-to-end test passes, and `tsc --noEmit` reports no error.
