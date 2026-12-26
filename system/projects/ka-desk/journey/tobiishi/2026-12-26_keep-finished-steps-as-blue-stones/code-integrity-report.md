# Code integrity report — 2026-12-26_keep-finished-steps-as-blue-stones

Integrity: pass

The code does what its intent says. No bug was found, so this is a clean pass with no red state to
commit. Every test the change wrote passes, and so do the four tests this review added. Each of the
four covers something in the spec or the design that no test proved directly. Each one was checked
against a deliberately broken version of the code, and it fails there (§ *The tests added or
fixed*). Nothing was misplaced, and no touched file is over its size limit.

## Deferrals

None. The newest closing marker (`ac4e7203`, `developer: 2026-12-26_keep-finished-steps-as-blue-stones — implementation complete`) carries no `Deferred:` line, so the four checks had nothing to run on.

## What was reviewed

The change's code on its branch, against `main` at the merge base `12512a22`, in the product
`products/ka-desk`:

- The kept-step record and its done rule: `crates/ka-desk-core/src/domain/project/kept_steps.rs`
  (new), and the open project feeding it only from a valid answer, in `domain/project.rs`.
- The same project opened again keeping the record: `domain/desk/opening.rs`.
- The view's new fields: `domain/view/project.rs` (`LineStateKind`, `LineState`, `Line.state`,
  `SceneObject.done`), the re-exports in `domain/view.rs` and `domain.rs`, the word in
  `domain/words.rs`, and the committed public-items list.
- The mark ledger: `domain/change_marks.rs`, `change_marks/snapshot.rs` (`Answered.held_back`, the
  state kind on a drawn line's record, the held-back store) and `change_marks/compare.rs`.
- The scene and *Running now* drawing from the one kept-step list: `domain/scene.rs`,
  `domain/scene/moves.rs` and `domain/project_screen/running.rs`.
- The page: `web/src/bridge/port.ts` and `index.ts`, `web/src/view/project-view.ts`,
  `web/src/view/scene.ts` and `web/src/style.css`.
- Every test the change added or changed in `crates/ka-desk-core` and in `web/tests/ui/`. QA's
  Behave scenarios under `.behave/` belong to QA and to the close. They were read and not run.

## The intent it was checked against

- `tl_instruction.md`: Tasks 1 to 11, each task's *Behaviours to verify*, the TL Review Notes and
  the corrections owed.
- `change_spec.md`: CP-672 to CP-699, its Examples and its Locked Answers (Gaps 1 to 11).
- `change_design.md`: sub-jobs A to K, § 5 *Test Additions* and the Architect Review Notes.
- `change_request.md`: the request, for the two things it says must not be weakened.
- `docs/fdr.md` was not needed for any call.
- `deferred_decisions.md`: its two entries, both written at the spec step and handed on to
  `shukuba-refine`. They were read and left standing. This review adds no entry.

## The tests added or fixed

Each one comes from the intent, and none was read off the implementation. No existing test was
found wrong, so none was fixed. Each added test was checked the same way: the code was broken on
purpose in one place, the test was run and failed, and the file was put back unchanged. `git status`
shows no production file changed.

1. **Added: `a_step_is_judged_against_the_most_recent_answer_that_gave_it`** in
   `crates/ka-desk-core/src/domain/project/kept_steps/tests.rs`. Layer 1, no fakes. CP-672 item 2
   judges "a step that was not given" against "the most recent answer that gave the step an entry",
   and Locked Answers Gap 1 gives its own case for why: `{plan}`, `{plan, review}`, `{review}` leaves
   `plan` not done, because no step took its place. None of the change's 22 record tests tells that
   reading apart from judging against the first answer that gave the step, because in each of them
   the first answer is also the most recent one. The test feeds Gap 1's three answers and expects
   only `review`, running, at place 1, with nothing held back. A fourth answer, `{close}`, then turns
   both `plan` and `review` done. Probe: with `take` changed to keep a re-given step's first set of
   names, the test failed with `left: [("plan", true, ["0"]), ("review", false, ["1"])]`.
2. **Added: `running_now_lists_the_steps_the_scene_draws_in_the_same_order`** in
   `crates/ka-desk-core/src/domain/project_screen/tests/running_now.rs`. Layer 1, no fakes. CP-685
   says that *Running now* "lists the change's step lines in the order of its stones … so the parts
   say what the scene shows (UX-A12)". The design's first atomic-landing edge exists because stones
   and lines with different keys give the desk's movements to the wrong stone. The change tested the
   scene and *Running now* separately, each on one or two plain steps. No test laid the two side by
   side. This test feeds Example 7's answers with a final step that has two runs. It checks that each
   stone's key suffix, step name and done flag match its step line's key suffix, words and state, in
   order: `0` plan done, `1` review done, `2` close, `2-1` close. Probe: with the scene keying stones
   by their position in the list, the test failed on the suffixes.
3. **Added: `a_nameless_held_answer_lists_only_its_own_steps_and_no_done_line`** in the same file.
   Layer 1, no fakes. CP-677 says that for "a change with no name" … "the scene draws no stone and
   *Running now* no line for a kept step". Example 16 says "No stone and no line for a kept step".
   The scene side had a test. The *Running now* side had none, because the held-back test there only
   reads the keys the answer holds back. This test expects the line "A change is in flight, but its
   name can't be shown." with only `Step: close` under it, keyed `step-unnamed-0`, and with no state.
   Probe: with `shown` drawing the kept steps for a nameless answer too, the test failed with
   `left: ["Step: plan", "Step: close"]`.
4. **Added: `a_step_giving_way_publishes_its_done_line_marked_updated_beside_its_done_stone`** in
   `crates/ka-desk-core/src/domain/desk/tests/change_marks.rs`. Layer 1, with the desk's ports as the
   file's existing checked mocks. This is Example 1 in the published view: `plan` gives way to
   `review`, so `plan` is "a blue stone nearest, with `Step: plan` and `done` and the mark
   `Updated · just now`", and `review` is a running stone "with `Step: review` and the mark
   `New · just now`". The change's desk-level edits assert `New` on `review` and the scene's
   movements. No test anywhere asserts `Updated` on the line that turned done, once the running part
   and the ledger work together. The test reads the published *Running now* step lines (key, words,
   state word, mark) and the published stones (key, name, done, running). Probe: with the ledger
   ignoring a line's state when it decides whether to keep the line's mark, the test failed with
   `plan`'s mark `None`.

## The finding

No issues. No bug was found. The code already held every behaviour the four new tests prove, and every
behaviour the change's own tests prove. Nothing was moved and no file was split. Also checked:

- The done rule in `KeptSteps::take` was walked by hand against every Example row of the spec. A step
  is turned done before the answer's own steps are recorded, so an answer never turns done a step it
  gives. A done step is left out of the done check, so it stays done until it is given again. The
  record is emptied only by a running answer that names another change.
- The ledger's held-back store keeps a done line's record through a nameless or ended answer. It is
  taken back only on the same key, words and state kind, and taken back before the store is trimmed
  to the keys the answer still lists. So Example 17's line comes back with its first-shown mark, which
  `a_held_back_line_drawn_again_carries_its_earlier_mark_at_its_first_shown_age` proves.
- No collaborator is built inside a unit, and no unit test touches a real resource. The kept steps
  reach no clock, file or process (CP-692), and clippy over the core reports nothing.
- The word reaches the page through `textContent` and its kind through `dataset` (CP-694). The stone's
  look is a class toggled from the view's flag, and the page sorts and filters nothing (CP-691).

**Runs, from the change worktree.** Each step below was run before and after the tests were added.
The counts are from after.

- From `products/ka-desk`: `cargo test -p ka-desk-core --lib` gave 596 passed and 0 failed.
  The change's own 592 tests passed before the four were added. `cargo test -p ka-desk-core --doc`
  gave 28 passed. `cargo test -p ka-desk-core --test architecture` gave 9 passed.
  `cargo clippy -p ka-desk-core --all-targets -- -D warnings` reported nothing.
  `cargo fmt --all --check` passed.
- From `products/ka-desk/web`: `pnpm exec tsc --noEmit` reported no error.
  `pnpm exec vitest run tests/ui/project-view.test.ts tests/ui/text-only.test.ts tests/ui/scene.test.ts tests/ui/scene-look.test.ts tests/ui/reflow-and-contrast.test.ts tests/ui/styles.test.ts`
  gave 6 files and 108 tests passed.
- The card's whole `Test command:`, the Behave scenarios and `tests/e2e/look-and-read.spec.ts` were
  not run. They are the close's whole-suite run.

## Calls made

1. **What `KeptSteps::shown` draws for a running held answer that names a change the record does not
   keep.** The design's sub-job B lists three cases. A held answer that names the record's change
   draws the kept steps, then "any step `held` gives that the record does not keep … (that only
   happens to a value set without `take`)". A nameless held answer draws its own steps. "Any other
   `held`: empty." But a value set without `take` meets a record that names no change. Read
   literally, it falls under "any other": nothing drawn. Yet the same sentence says it is drawn as
   running. *Readings weighed:* (a) draw nothing for it; (b) draw its own steps as running, from
   place 0, with no kept step. *Taken:* (b), the developer's reading, recorded in the closing marker's
   Developer Review Notes, which this review confirms. *Why:* the design's own parenthesis names this
   case and says its steps are drawn as running. CP-677 forbids drawing only *kept* steps for another
   change, and these are the answer's own. Reading (a) would also blank the scene of every existing
   test that sets a held value directly. In the running product the case never comes up, because the
   record is fed from every valid answer the held value comes from.
   `a_held_value_the_record_never_took_is_drawn_as_running_in_the_answers_order` pins it. *Whose
   document:* the Architect's, in `change_design.md` § Sub-job B. *If ruled the other way:*
   `shown` returns nothing in that case, and the tests that set a held value without feeding the
   record would have to feed it.

## Placement

The parts table is `products/ka-desk/docs/SDD.md` § 3. Each piece of new logic was walked to its
owning part:

- The kept-step record, the done rule, the drawn order and each entry's key suffix belong to
  `project-view`, which owns "validated readings … and renderable view records". They are in
  `crates/ka-desk-core/src/domain/project/kept_steps.rs`, so they were already there.
- Feeding the record only from a valid answer belongs to `project-view`. It is in
  `domain/project.rs`, so it was already there.
- Carrying the record through the same project opened again belongs to `desk-dispatch`, beside the
  journey reading's change it already carries. It is in `domain/desk/opening.rs`, so it was already
  there.
- The state kind on a drawn line's record, the held-back store and the "keep the mark" check belong
  to `project-view` (marks are view records). They are in `domain/change_marks/`, so they were
  already there.
- The stones, the step lines from the kept-step list, and no movement for a done stone belong to
  `project-view`. They are in `domain/scene.rs`, `domain/scene/moves.rs` and
  `domain/project_screen/running.rs`, so they were already there.
- The view's new fields and the done word belong to `project-view`. They are in
  `domain/view/project.rs` and `domain/words.rs`, so they were already there.
- The bridge types belong to `surface-bridge`. They are in `web/src/bridge/`, so they were already
  there.
- Drawing the state word, the done look on a stone and the two looks belong to `view-renderer`. They
  are in `web/src/view/project-view.ts`, `web/src/view/scene.ts` and `web/src/style.css`, so they were
  already there.

No placement commit was made.

## Split

None. No touched file is over its budget, so none needed a split. The largest files are
`desk/tests/change_marks.rs` at 727 of 800 test lines after this review's addition,
`project_screen/running.rs` at 259 of 400, and `project.rs` at 316 of 400. CSS and the public-items
list have no budget.

## Language resolution

- **Rust.** Declared in `project.md` `Languages:`, so step 1 of the chain answered. The packet was
  opened at `languages/rust/README.md`, and all seven concerns were read: `toolchain.md`,
  `layout.md`, `quality_gates.md`, `conventions.md`, `errors_logging.md`, `testing.md` and
  `environment.md`. The review applied the closed set as an `enum` (`LineStateKind`), the doc
  example on each new public item, one module per file with the layer-1 tests in a child
  `tests.rs`, `mockall` mocks through the desk's ports, and the file and test budgets.
- **TypeScript.** Declared in `project.md` `Languages:`, so step 1 of the chain answered. The
  packet was opened at `languages/typescript/README.md`, and all seven concerns were read:
  `toolchain.md`, `layout.md`, `quality_gates.md`, `conventions.md`, `errors_logging.md`,
  `testing.md` and `environment.md`. The review applied the closed set as a union of string literals
  (`LineStateKind = "done"`), `readonly` on the new fields, text set through `textContent` and
  `dataset`, layer 4 in Vitest Browser Mode, and the budgets.
- **Floor and doctrine.** The review also read `developer_standards.md`, `arch_defaults.md` and
  `testing_doctrine.md`. No packet answer disagreed with the surrounding code, so no divergence is
  recorded.
