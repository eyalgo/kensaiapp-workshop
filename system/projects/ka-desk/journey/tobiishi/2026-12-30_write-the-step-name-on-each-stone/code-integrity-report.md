# Code integrity report — 2026-12-30_write-the-step-name-on-each-stone

Integrity: pass

The code does what its intent says, with one small fix. The review found two places where the tests
did not hold the code to the intent, and it closed both:

1. The proof that every stone's words can be read whole drew its paths with stones only. So the
   check that no gate, post or plate covers a stone's words checked nothing. The paths now carry
   the gate and the posts a real walk draws. That turned one case red by a 1px box overlap. The
   pixels show that nothing of the gate is painted over the words, so the box measure was too
   strict for things that stand behind a stone. It became a painted measure, and a new case shows
   that measure failing (§ *Calls made*, call 1).
2. *Running now* named the run of a lone running audit even when the server gave the run empty, so
   the panel read "Identified as " with nothing after it. The change text says that case gets no
   line. A new test went red on it, and `step_lines` was fixed.

Nothing was misplaced, and no touched file is over its budget.

## Deferrals

None. The newest closing marker (`ce742a99`, `developer: 2026-12-30_write-the-step-name-on-each-stone — implementation complete`) carries no `Deferred:` line, so the four checks had nothing to run on.

## What was reviewed

The change's code on its branch, against `main` at the merge base `8d5fa80b`, in the product
`products/ka-desk`:

- The core's stone words rule: `crates/ka-desk-core/src/domain/scene/stone_words.rs` (new) and its
  tests, its declaration in `domain/scene.rs`, and the audit words in `domain/words.rs`.
- The words on the scene object: `SceneObject.words` in `domain/view/project.rs`, `running_stones`
  and `objects_of` in `domain/scene.rs`, every literal that builds a `SceneObject`, and the
  public-items list.
- The panel's lone-audit run line: `step_lines` in `domain/project_screen/running.rs`.
- The page: `web/src/bridge/port.ts`, `drawWords` in `web/src/view/scene.ts`, the stone places in
  `web/src/view/scene-place.ts`, and the stone and words rules in `web/src/style.css`.
- Every test the change added or changed in `crates/ka-desk-core` and in `web/tests/`, the test
  support in `web/tests/ui/support/`, and the two document edits, `docs/DESIGN.md` (version 13,
  RN-18) and `docs/CONTENT.md` (version 5, RN-12).
- QA's scenarios under `.behave/` belong to QA and to the close. They were read for the panel's
  run line and were not run. No scenario gives an audit an empty run.

## The intent it was checked against

- `tl_instruction.md`: Tasks 1 to 8, each task's *Behaviours to verify* and *Held by review*, the TL
  Review Notes and the corrections owed.
- `change_spec.md`: CP-700 to CP-714 and the Locked Answers, Gaps 1 to 7.
- `change_design.md`: sub-jobs A to G, § 4 *Code Strategy*, § 5 *Test Additions* and the Architect
  Review Notes.
- `change_request.md`: items 1 to 9, "What must not be weakened", and "Not in this change".
- `change_text.md`: every string the stone and the panel show. The words in `words.rs` and the
  examples the core's tests use match it as written.
- `docs/fdr.md` was not needed for any call.

## The tests added or fixed

Each one comes from the intent, and none was read off the implementation.

1. **Fixed: the three paths of the readability proof** in `web/tests/ui/scene-words.test.ts`.
   Layer 4, the real renderer, no fakes. CP-707 and request item 5: "Nothing in the scene hides any
   part of it ... no other stone, gate, post, plate, ball or name". The paths drew stones only, so
   the overlap check's gate, post and plate half held for any layout. A change walk runs inside an
   open station, so a real scene of its stones also draws that station's gate, with its name on its
   plate, and the posts of the stations still ahead. Each path now carries one gate, whose name is
   long enough to fill its plate on two lines, and four posts. The motion-stopped case compares the
   words of the stones only. This went red in one case (commit `5772ce47`, below).
2. **Fixed: how a gate, a post or a plate is judged over a stone's words**, same file. The box
   check is replaced by `paintedOver`. That function shoots the scene with the gates and posts and
   again with them hidden, with every running animation held still for both shots. Any pixel inside
   a words box that differs between the two shots counts as the gate's or the post's. It runs at
   rest, with each stone lifted, turned toward each corner, and with motion stopped. Stones, balls
   and other words keep the box check, which is stricter and still passes. Why: § *Calls made*,
   call 1.
3. **Added: `the_painted_check_of_gates_and_posts_fails_on_a_gate_standing_before_words`**, same
   file. Layer 4. The new measure has to be seen failing, or it could pass by measuring nothing,
   which was the very fault of item 1. The gate is moved one step nearer than the seventh stone. The
   check must then report words, and every stone it reports must stand farther than the gate.
   Measured while writing it: it reported stones 9, 10 and 15, with 266, 49 and 31 pixels painted.
4. **Added: `a_lone_running_audit_with_an_empty_run_names_no_run`** in
   `crates/ka-desk-core/src/domain/project_screen/tests/running_now.rs`. Layer 1, no fakes.
   `change_text.md`, under the run line of *Running now*, says: "A running audit alone, with no run
   given — No line ... neither the panel nor the stone names an audit the server did not name." The
   server's run is a required string (`StepRun.run` in `ports/readings.rs`, read by
   `string(step, "run")` in the app's `journey_server/shapes.rs`, which accepts an empty one), so a
   run given empty is the one run not given. For it the stone already reads "Audit". The test went
   red on the code as it stood (commit `8da2719b`): left `["Identified as ", "Its place in the chain
   can't be shown yet."]`, right `["Its place in the chain can't be shown yet."]`.

No other test was found wrong. The rest of the change's tests already prove a sentence of the
intent each, and they were left as they are. Two items the plan holds by review were read on the
diff: CP-712's old reading (`a_lost_server_keeps_the_objects_it_held` compares whole scene objects,
words included), and the scene's `aria-hidden` and `inert`, which the diff does not touch.

## The finding

- **A proof that measured nothing, fixed.** See items 1 to 3 above. No layout fault was found: with
  the gate and posts in place, every name in both windows is read whole and unpainted over, at
  rest, lifted, turned toward each corner, at the top of every hop and with motion stopped.
- **A bug, fixed.** A lone running audit given an empty run showed "Identified as " with nothing
  after it. The fix in `step_lines` names the run of a step with several entries as before, and
  names an audit's lone run only when the server gave one. No other panel word changes.
- **One cast cleaned up in this review's own lines.** The TypeScript guide avoids `as` outside a
  validated boundary, so this review's two new index reads in `scene-words.test.ts` use a guard
  instead. The developer's one `as` in `outsideTheirStone` reads an index straight after `drawnOf`
  has checked that the two lists have the same length. That is a validated boundary, so it stays.

## Calls made

1. **What "nothing in the scene hides" a stone's words means for a gate, a post or a plate.**
   Readings weighed: (a) their element box must not meet the words' box at all; (b) nothing of them
   may be painted inside the words' box. Taken: (b). Why: CP-708 says CP-707 is "proved by what is
   painted, not only by element boxes". A gate and a post stand farther than every stone, and the
   nearer stone is drawn over them. With the scene turned 7 degrees toward the top-left corner,
   the box of the farthest stone's words ("Implementation Audit") meets the gate's box by 1px down,
   at 1440 and at 960. Yet hiding the gate changes not one pixel inside that box in either window,
   so nothing of the gate is seen over those words. Reading (a) would fail a layout that meets the
   requirement. Reading (b) also fails a gate that really stands over words, which the new item 3
   case shows. Whose: the Product Owner's spec (CP-707, CP-708). If they rule for (a), then stone
   16's place or the gate's place has to move enough to clear the 1px under the full turn, and the
   box check goes back into `covered` for gates, posts and plates.
2. **Whether an empty run is a run "not given".** Readings weighed: (a) the server always gives a
   run, so the change text's "no run given" case cannot happen and needs nothing; (b) a run given
   empty is that case. Taken: (b). Why: the run is a required string that the app accepts empty,
   so an empty run is the only form "no run given" can take. Reading (b) also keeps the panel and
   the stone saying the same thing, as the change text asks: the stone reads "Audit" for an empty
   run (CP-701, "no readable run"). A run of only hyphens is still a run given, so the panel shows
   it as given ("in any form"). The fix reaches only the lone-audit case, so a step with several
   entries shows its runs exactly as before. Whose: the Content Editor's `change_text.md` and the
   Product Owner's CP-711. If they rule for (a), the fix in `step_lines` and its test are undone
   and nothing else moves.

## Placement

The parts table is `products/ka-desk/docs/SDD.md` § 3. Each piece of logic the change's code
commits added was walked:

- The stone words rule (`stone_words`, `plain_words`, `audit_words`): `project-view`, which owns
  "renderable view records". It is in `crates/ka-desk-core/src/domain/scene/stone_words.rs`, so it
  was already there.
- The audit words: `project-view`, in `domain/words.rs`. Already there.
- The words on each stone (`running_stones`, `objects_of`): `project-view`. Already there.
- The lone-audit run line (`step_lines`), with this review's fix: `project-view`. Already there.
- The scene object's `words` type: `surface-bridge`, in `web/src/bridge/port.ts`. Already there.
- Drawing the words (`drawWords`), the stone places and the words' look: `view-renderer`, in
  `web/src/view/scene.ts`, `web/src/view/scene-place.ts` and `web/src/style.css`. Already there.

Nothing was moved, so there is no placement commit.

## Split

None. `check_size_guard.py` and `check_moved_tests.py` over the branch listed nothing, before this
review's commits and after them. The files this review changed stay within their budgets:
`running.rs` 264 lines (budget 400), `tests/running_now.rs` 545 (budget 800), and
`scene-words.test.ts` 408 (budget 800).

## Language resolution

- **Rust and TypeScript**, both from step 1 of the chain, the card's `Languages: Rust, TypeScript`.
- **Rust packet** opened at `README.md`, and every concern file it routes read: `toolchain.md`,
  `layout.md`, `quality_gates.md`, `conventions.md`, `errors_logging.md`, `testing.md`,
  `environment.md`.
- **TypeScript packet** opened at `README.md`, and every concern file it routes read:
  `toolchain.md`, `layout.md`, `quality_gates.md`, `conventions.md`, `errors_logging.md`,
  `testing.md`, `environment.md`.
- Read beside them: `languages/README.md`, `languages/developer_standards.md`, `arch_defaults.md`
  and `testing_doctrine.md`.
- What the bar found: no code builds its own collaborator (`stone_words` is a pure function, and
  `drawWords` is handed its document), and no unit test touches a real resource (the Rust tests and
  `scene-place.test.ts` build plain data; the browser cases are layer 4). Constants sit at module
  scope, as `rust/conventions.md` asks, and the new scene field is `readonly` and optional, as
  `typescript/conventions.md` asks. One divergence was fixed: § *The finding*, the cast.
- Gates run on the finished branch: `cargo fmt --all --check`; `cargo clippy -p ka-desk-core
  --all-targets --locked -- -D warnings`, which reported nothing; `pnpm exec oxfmt --check src
  tests`; `pnpm exec oxlint --type-aware --deny-warnings`, exit 0; `pnpm exec tsc --noEmit`.

## How the tests were run

The tests this review adds, fixes or reaches, from the product's change worktree, with the runners
the card's `Test command:` names. The card's whole `Test command:` was not run, because that run
belongs to the close.

- Before any edit: `cargo test -p ka-desk-core --lib -- domain::scene domain::view
  domain::project_screen` 195 passed; `--test architecture` 9 passed; `--doc SceneObject` 1
  passed; `pnpm exec vitest run` over `tests/unit/scene-place.test.ts`, `tests/ui/scene-words`,
  `scene-look`, `scene`, `scene-edges`, `move`, `reflow-and-contrast` and `styles` 138 passed.
- Red 1 (`5772ce47`): `scene-words.test.ts` 8 passed and 1 failed.
- Red 2 (`8da2719b`): `domain::project_screen` 127 passed and 1 failed.
- After the fix: the same Rust filters 196 passed, architecture 9, the doc test 1. The same eight
  web files 139 passed, and `scene-words.test.ts` 10 of 10 on three runs in a row.
