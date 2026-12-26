# Code integrity report — 2026-12-25_both-panel-columns-stand-straight

Integrity: pass

The code does what its intent says. In a wide window all five parts face straight out of the window,
and the two tests that pinned the old turn now pin the straight stance. Each of them fails against
`main`'s stylesheet, where a left part leans 0.0871557, and passes at the branch's tip. No test was
missing and none was wrong, so this review added no test, fixed none and changed no code. No logic
was misplaced and no touched file needed a split. No calls were made.

## Deferrals

None. The newest closing marker (`266ea7eb`, `developer: 2026-12-25_both-panel-columns-stand-straight — implementation complete`)
carries no `Deferred:` line.

## What was reviewed

The change's branch against `main` at the merge base `0efbfac2`, in the product `products/ka-desk`:

- The developer's code commits: `e10c315e` (red, the two test files) and `9c0cba9c` (green, the
  stylesheet).
- `web/src/style.css`: the rule for `.part[data-part="waits"]`, `running` and `next` inside
  `@container (min-width: 60rem)`, which loses its `transform` and `transform-origin`, and the
  comment above `.project-view`, reworded.
- `web/tests/ui/frame.test.ts`: the case renamed
  `all_five_parts_face_straight_out_and_the_margins_match_at_1440_and_960`.
- `web/tests/e2e/look-and-read.spec.ts`: the test renamed
  `the_parts_stand_in_two_straight_columns_with_the_trail_band_below`.
- QA's red commit `19d270f6` under `products/ka-desk/.behave/` was read and run, not changed. It is
  QA's (CP-668).

## The intent it was checked against

- `change_design.md`, the primary intent, because it reads `**Needs a plan:** no`: § 1, § 2, § 4
  *Code Strategy*, § 5 *Test Additions* and its spec mapping, and the Architect Review Notes.
- `change_spec.md`: CP-657 to CP-671 and its Examples.
- `change_request.md`, for what must not change and what is out of scope.
- `docs/fdr.md` was not needed for any question.

Each rule was checked like this:

- **CP-657** (each left part leans sideways by less than 0.001 at 1440 by 900 and 960 by 900): the
  frame case's loop over all five parts, the browser test's left-part assertion, and QA's scenario
  `ka_desk_stands_both_panel_columns_straight.feature`.
- **CP-658** (the right part and the trail band straight; each part's lean up or down under 0.001,
  facing the viewer, unmirrored): the frame case, with `face.y` now bounded at 0.001 and `z`,
  `across` and `down` still asserted for each part.
- **CP-659 to CP-662, CP-669 and CP-670**: the unchanged frame, project-view and motion cases the
  design maps them to, and QA's kept scenarios. They passed in the runs below.
- **CP-663, CP-664**: the two renamed tests. Each name says straight, each asserts `< 0.001`, and
  every other assertion the spec says they keep is still there.
- **CP-666**: read. The comment above `.project-view` now says both columns face straight out of
  the window. A search of `web/src`, `web/tests` and `crates` for a turned or centre-facing column
  finds only the scene's own turn (`style.css:441`) and the fixture text
  "Station: draw the scene and the turned columns" at `frame.test.ts:249`, which the spec puts out
  of scope.
- **CP-668**: none of the developer's commits (`72762461`, `e10c315e`, `9c0cba9c`, `e010a4c7`,
  `266ea7eb`) names a path under `products/ka-desk/.behave/`.
- **CP-665, CP-671**: the close's whole-suite run. This review runs no whole suite.

## The tests added or fixed

None. Every behaviour in the intent already had a test that matches it:

- The frame case fails if any part turns about either axis, whether the turn sits on the part or on
  any element above it, because `facing` composes every transform up the tree.
- The browser test reads only each part's own computed transform. A turn placed on the grid around
  the parts would pass it, and that case is covered by the frame case. The design keeps the two
  measures as they are (Architect Review Notes, "The two measures differ, and that is kept").

Proof that the two re-pinned tests catch the old turn: with `main`'s `web/src/style.css` put in
place for a moment, the frame case failed with
`waits at 1440: expected 0.0871557 to be less than 0.001`, and the browser test failed with
`Expected: < 0.001, Received: 0.0871557`. The branch's stylesheet was then put back from git, and
`git status --porcelain` printed nothing.

## The finding

No issues. No bug was found, no logic was misplaced, no touched file needed a split, and every
behaviour already had a correct test. Everything that reaches the change passed:

- `pnpm exec vitest run tests/ui` from `products/ka-desk/web`: 21 files, 364 tests passed.
- `pnpm exec playwright test tests/e2e/look-and-read.spec.ts` from `products/ka-desk/web`: 10 passed.
- `uv run --locked behave` from `products/ka-desk/.behave`, on
  `ka_desk_stands_both_panel_columns_straight.feature` and
  `ka_desk_stands_the_project_view_in_its_frame.feature`: 2 features, 12 scenarios, 240 steps
  passed.
- The same command on `ka_desk_draws_the_approved_gate_post_and_stones.feature`, the plate-clear
  check of CP-669, which the developer named as the most likely to change once the left parts'
  boxes move: 1 feature, 9 scenarios, 109 steps passed.

## Calls made

None.

## Placement

No new logic. The developer's code commits delete two declarations from one stylesheet rule and
reword one comment, all in `web/src/style.css`. That file belongs to `view-renderer`
(`docs/SDD.md` § 3, `Lives in: web`). Nothing moved, and no placement commit was made. The step
definitions under `.behave/features/steps/` are QA's scenario code, not product logic in a part.

## Split

None. Each touched file ends within its budget or smaller than at the base:

| File | Language and budget | At the base | At the tip |
|---|---|---|---|
| `web/src/style.css` | CSS, not a registered language, so no budget | 1014 | 1012 |
| `web/tests/ui/frame.test.ts` | TypeScript test file, 800 | 407 | 405 |
| `web/tests/e2e/look-and-read.spec.ts` | TypeScript test file, 800 | 448 | 448 |
| `.behave/features/steps/panel_column_steps.py` (QA's) | Python production file by path, 400 | 0 | 135 |
| `.behave/features/steps/scene_and_frame_steps.py` (QA's) | Python production file by path, 400 | 996 | 952, over budget but smaller than at the base, so no split is owed |
| The three `.feature` files (QA's) | not a registered language | — | — |

`right_column_steps.py` and the old turned-left feature are removed. `check_size_guard.py --branch`
and `check_moved_tests.py --branch` both exited 0 over the change branch.

## The language resolution

- **Rust and TypeScript**, from step 1 of the chain, the `Languages:` line in
  `system/projects/ka-desk/project.md`.
- **The TypeScript packet** (`languages/typescript/README.md`) was read, with all seven concern
  files: `toolchain.md`, `layout.md`, `quality_gates.md`, `conventions.md`, `errors_logging.md`,
  `testing.md` and `environment.md`. The changed test lines follow it. They add no `as` cast, no `!`
  and no `any`. They keep the `<subject>.test.ts` and `<flow>.spec.ts` names. Both files stay
  within the 800-line test budget. The layer-4 case still receives the mock bridge and fixture view
  through `mountRenderer`, and the layer-5 test drives the real app through the `desk` fixture.
- **The Rust packet** (`languages/rust/README.md`) was read, with its seven concern files. No Rust
  file changed, so none of them applied to this change.
- `languages/developer_standards.md`, `arch_defaults.md` and `testing_doctrine.md` were read beside
  them. The change builds no collaborator, and no unit test touches a real resource: the two changed
  tests are layer 4 and layer 5, and the stylesheet is no unit.
- `languages/python/conventions.md` § *File and function budget* was read for QA's step files' size
  only. Python is not declared on the card, and those files are QA's.
- No packet departure.
