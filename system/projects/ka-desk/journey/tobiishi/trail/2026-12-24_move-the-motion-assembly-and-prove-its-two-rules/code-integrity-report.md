# Code integrity report — 2026-12-24_move-the-motion-assembly-and-prove-its-two-rules

Integrity: pass

Lane check: small

## What was reviewed

The branch's three product files against `main`:

- `products/ka-desk/web/src/motion/controller.ts` — new, 68 lines: `createMotion`, `Motion` and
  `MotionPage`, moved out of the area's `index.ts`.
- `products/ka-desk/web/src/motion/index.ts` — now 5 lines: a header comment and three re-export lines.
- `products/ka-desk/web/tests/ui/motion.test.ts` — two new cases, 769 lines at the base and 800 now.

I read the code the tests exercise in full: `src/motion/effects.ts`, `ambient.ts`, `turn.ts` and
`state.ts`. The branch's other changed files are pipeline records (`review_result.md`,
`gate_inputs.md` and `changelog-report.md` in this folder). They hold no code.

## The intent it was checked against

This is a small change (`**Lane:** small`). It has no `tl_instruction.md` and no `change_spec.md`, so
the intent is the **Request** in this folder's `change_request.md`. It has two parts and names what
must not be weakened:

1. Move `createMotion`, `Motion` and `MotionPage`, with their doc comments, unchanged into a new
   `src/motion/controller.ts`. `index.ts` then only re-exports `createMotion`, `Motion`, `MotionPage`
   and `MotionState`, every importer keeps its import, and no behaviour changes.
2. Add two tests to `tests/ui/motion.test.ts`, each of which must fail when its rule is removed:
   - a finished fill-forwards turn is still stopped, by pause and separately by reduced motion: the
     element ends back where reduced motion draws it, with no animation held for it;
   - attaching a new scene cancels the recurring motions of the scene that left the page: the old
     scene's marked elements have no running animation, and `document.getAnimations()` holds only
     the new scene's.

To place the code (Step 0) and to judge lane clause 6, I read the product's `docs/SDD.md` § 3 parts
table and `docs/nfdr.md` QC-8, QC-9, QC-13 and QC-47. I did not read `docs/fdr.md`, which this kind of
change does not need.

## Deferrals

**None.** The newest `developer: … — implementation complete` marker (`c631ac21`) carries no
`Deferred:` line.

## Lane check — the six clauses of the small lane, against the request and the branch's diff

1. **Holds.** The work is a move that keeps behaviour, plus tests only.
2. **Holds.** The request names the new module, exactly what it holds, the four names `index.ts`
   re-exports, and what each test asserts and must fail on. The developer settled three choices the
   request does not mention, all about how the test is written (Developer Review Notes): waiting a
   frame after `finish()`; writing out the stop table instead of hoisting the existing one; and running
   one case once per stop. These are the developer's choices, as on every change. They do not decide
   what the product does or what a test checks. No production file holds a choice the request left
   open. The only words that are not the request's are `index.ts`'s one header comment, which ships no
   behaviour.
3. **Holds.** Every premise holds on `main`:
   - `index.ts` held `createMotion`, and the fill guard and `forgetRemoved` sit where the request says
     (`effects.ts` 28–31, `ambient.ts` 82–92).
   - `src/main.ts` imports `./motion`, and five view modules import `../motion/index`.
   - The diagnosis holds too. I ran `main`'s copy of `motion.test.ts` (40 cases) once with the fill
     guard removed and once with `forgetRemoved`'s cancel loop removed. All 40 passed both times, so no
     test on the base missed either rule.
4. **Holds.** `controller.ts` is the one file the move needs, inside the existing `src/motion/` area.
   No package, part or layer is added.
5. **Holds.** No saved data, security or credential code is touched. No timing code changes: the new
   tests only drive the existing animations.
6. **Holds.** These are the product entries that govern these places, and the request carries each:
   - QC-9: the motion area imports nothing of the product but the logger;
   - QC-13: animations start only in motion, and pause or reduced motion stops all of them;
   - QC-47: no import cycle, and the web package's public items, which number none, are unchanged.
   QC-8 lets the view import `src/motion/`, and the five view importers keep their paths. The SDD's
   `motion-controller` row owns what moved. Nothing else in the definition documents applies.

## Tests added or fixed

- **Fixed: the second assertion of
  `attaching_a_new_scene_cancels_the_recurring_motions_of_the_one_that_left_the_page`.**
  - **What was wrong.** The assertion was
    `expect(new Set(document.getAnimations())).toEqual(new Set(fresh.scene.getAnimations({ subtree: true })))`.
    When a member is missing from the other Set, Vitest 4.1.12's `toEqual` looks for a deep-equal
    member instead. An `Animation` has no own enumerable keys, so any two animations compare equal.
    The assertion therefore checked only that the two Sets were the same size, not that the document
    held the new scene's motions and nothing else, which is what the request says.
  - **How I confirmed it.** I read `eq` and the Set branch of `iterableEquality` in
    `@vitest/expect` 4.1.12's `dist/index.js`. I also ran a scratch browser case, deleted afterwards:
    two different animations on two elements passed `expect(new Set([one])).toEqual(new Set([other]))`
    and `expect([one]).toEqual([other])`.
  - **Rewritten from the request.** The new scene's own animations are collected as `kept`. The test
    asserts there are six of them, one per marked element, so "only the new scene's" cannot pass
    vacuously on an empty document. It also asserts that no animation in `document.getAnimations()`
    is outside `kept`. `includes` compares by identity. Lines replaced: 3, so the file stays at 800
    lines.
  - **What still catches the rule.** The first assertion, that the old animations are `idle`, is
    unchanged. It is the one that fails when the cancel loop is removed. I checked this again on the
    corrected test with the whole loop removed: 1 failed, 42 passed. With the loop restored, all
    passed.
- **Kept as written: `a_turn_that_finished_holding_its_end_is_still_stopped` (both stops).** It runs
  the turn to its end, waits for the `finish` event, stops, and asserts that the element holds no
  animation and is drawn untransformed. Its array assertion is against `[]`, which a length mismatch
  fails, so the Set weakness does not reach it. With the guard removed (always forget on `finish`),
  both cases failed and the other 41 passed. With the guard restored, all passed.
- **The move.** It needs no new test. I compared `controller.ts` with `main`'s `index.ts` with its
  `MotionState` re-export line taken out, and they are identical apart from one blank line. The 133
  cases of every test file that reaches the motion area pass, and so does the type gate. These check
  that every importer still resolves and that behaviour is kept.

## The finding

**No code bug.** The code does what the request says.

One test was wrong: it asserted less than its own words. I corrected it from the request, and it
passes against the code, so this run has no red commit. Nothing was misplaced, and no file needed a
split.

## Calls made

1. **Was the count-only assertion a wrong test, given that the test's first assertion already fails
   without the rule?**
   - **Readings weighed:** (a) leave it, since the test already discriminates; (b) correct it,
     because the request names two things the test asserts, and the second one did not assert what it
     says.
   - **Taken:** (b). It was the smaller fix, and it makes the test mean what the request's words mean.
     I did not claim more for it than that. A mutation where only the new scene's motions fail to start
     also fails the old version, at the earlier `only(...)` call, so no mutation I tried separates the
     two versions. The correction rests on the equality proof above.
   - **Whose call:** the PM's request.
   - **If ruled the other way:** the old line goes back. No production code changes either way.
2. **Must the motion tests move to a test file mirroring `controller.ts`, since a moved piece's tests
   move with it?**
   - **Readings weighed:** (a) move or rename `tests/ui/motion.test.ts` so it mirrors `controller.ts`;
     (b) keep it.
   - **Taken:** (b). The request names `tests/ui/motion.test.ts` as where the new tests go. In this
     product a layer-4 file is named for its component and imports through the area's public surface:
     `motion.test.ts` and `move.test.ts` both import `../../src/motion`, and that surface is unchanged.
     The moved-tests check over the branch lists nothing.
   - **Whose call:** the PM's request, against `testing_doctrine.md`, "A moved piece's tests move with
     it".
   - **If ruled the other way:** the file is renamed to mirror `controller.ts`, every assertion
     unchanged, in a later change.

## Placement

The one piece of logic walked is `createMotion`, with its types. Its owning part in `docs/SDD.md` § 3
is `motion-controller` ("the scene's effects, its turn toward the pointer, state transitions and
pause/reduced-motion cancellation"), which lives in `web`. The code was already there, in
`src/motion/`, and it stays there in `controller.ts`.

**No new logic. Nothing moved, so there is no placement commit.**

## Split

**None.** No touched file ends over its budget. The TypeScript budgets are 400 counted lines for a
production file and 800 for a test file.

| File | Lines at the base | Lines now | Budget |
|---|---|---|---|
| `src/motion/controller.ts` | 0 (new) | 68 | 400 |
| `src/motion/index.ts` | 70 | 5 | 400 |
| `tests/ui/motion.test.ts` | 769 | 800, at its budget | 800 |

`check_size_guard.py --branch` and `check_moved_tests.py --branch` over the change branch both exited
0 and listed nothing.

## Runs, from the web package root

| Run | Result |
|---|---|
| `pnpm exec vitest run tests/ui/motion.test.ts tests/architecture`, as the developer left the tests | 4 files, 57 passed |
| The same motion file with the fill guard removed | 2 failed (the new case, by the toggle and by reduced motion), 41 passed |
| The same motion file with `forgetRemoved`'s whole cancel loop removed, before and after the correction | 1 failed (the new scene case), 42 passed |
| `main`'s motion file with each rule removed | 40 passed, both times |
| `pnpm exec vitest run tests/ui/motion.test.ts tests/ui/move.test.ts tests/ui/renderer.test.ts tests/ui/scene.test.ts tests/ui/reduced-motion.test.ts tests/architecture`, after the correction | 8 files, 133 passed |
| `pnpm exec oxfmt --check` · `pnpm exec oxlint --type-aware --deny-warnings` · `pnpm exec tsc --noEmit` | clean · exit 0 · clean |

Every removal was restored with `git checkout -- <file>`, and the source tree was clean before the
commit. In workflow mode this run does not run the card's whole `Test command:`. The close runs the
whole suite.

## The language resolution

- **Languages:** Rust and TypeScript, declared on the project card's `Languages:` line (step 1 of the
  resolution chain).
- **TypeScript packet:** its router and all seven concern files (toolchain, layout, quality gates,
  conventions, errors and logging, testing, gate environment). It bore on these points:
  - `layout.md`: `index.ts` holds re-exports and nothing else, and one module per file is named for
    what it exports. Both are met.
  - `conventions.md`: a type-only re-export says so. Met by `export type`.
  - `conventions.md` § *File and function budget*. Met (§ Split).
  - `testing.md`: layer 4 runs in a real browser, and test files mirror their module (Call 2).
  - `quality_gates.md`: the three gates, run as above.
- **Rust packet:** its router and all seven concern files. It bears on nothing here: no Rust file is
  touched, and no `cargo` command ran.
- **Floor documents:** `arch_defaults.md`, `testing_doctrine.md` and `developer_standards.md`, read
  beside the packets.
  - No unit here builds its own collaborator. `createMotion` is the motion area's own assembly of its
    modules, unchanged by the move.
  - No unit test touches a real resource. The new cases are layer-4 browser tests.
