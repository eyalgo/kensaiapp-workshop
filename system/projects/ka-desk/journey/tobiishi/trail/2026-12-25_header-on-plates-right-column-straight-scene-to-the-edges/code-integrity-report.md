# Code integrity report — 2026-12-25_header-on-plates-right-column-straight-scene-to-the-edges

Integrity: pass

The code does what its intent says. No bug was found, so the pass is clean, with no red state to
commit. Three of the change's tests did not hold the intent tightly enough. Each would have stayed
green over a wrong result, and each is now tightened. One behaviour the design names had no test:
the published view carrying the kind the screen chose. It now has one. Every test added or tightened
here was checked against a deliberately broken version, and it fails there (§ *The tests added or
fixed*).

## Deferrals

None. The newest closing marker (`752b8e2e`, `developer: 2026-12-25_header-on-plates-right-column-straight-scene-to-the-edges — implementation complete`) carries no `Deferred:` line.

## What was reviewed

The change's code on its branch, against `main` at the merge base `b4e21749`, in the product
`products/ka-desk`:

- The core: `crates/ka-desk-core/src/domain/view/project.rs` (`StateKind`),
  `domain/view.rs` and `domain.rs` (its field and re-exports), `domain/project_screen.rs` (the kind
  chosen with the words), `domain/screen/project.rs` (the body filled from the screen), and the
  committed public-items list.
- The page: `web/src/bridge/port.ts` (the `StateKind` union and the required field),
  `web/src/view/header.ts` (`data-kind` written through `dataset`), and `web/src/style.css` (the
  header's plates, the right column standing straight, and the scene's bleed and backstop).
- Every test the change added or changed in `crates/ka-desk-core` and in `web/tests/`. QA's Behave
  scenarios under `.behave/` are QA's and the close's, and were read, not run.

## The intent it was checked against

- `tl_instruction.md`: Tasks 1 to 9 and each task's *Behaviours to verify*.
- `change_spec.md`: CP-631 to CP-656 and its Examples.
- `change_design.md`: the sub-jobs, § 5 *Test Additions* and the Architect Review Notes.
- `docs/fdr.md` was not needed for any call.
- `deferred_decisions.md`: its one entry, the CP-641 reading for the scene's ink lines in a narrow
  window. It was read and left standing. It is the design step's entry, for `shukuba-refine`.

## The tests added or fixed

Each one comes from the intent, and none was read off the implementation.

1. **Added: `the_published_state_kind_is_walk_running_exactly_while_the_words_read_walk_running`**
   in `crates/ka-desk-core/src/domain/desk/following/tests/lost_and_withdrawn.rs`. Layer 1, with
   the desk's ports as the file's existing mocks. The design's sub-job A says the view "reads
   `"walk_running"` exactly when `state` is "Walk running", and `"other"` otherwise. This also holds
   while the server is lost". The change's own tests proved this for the screen record
   (`ProjectScreen`) and for serializing a body built by hand. No test proved that the published
   view carries the screen's kind, so a body assembled with a fixed kind would have passed them all.
   The test reads the published view at a running walk, after the walks are withdrawn, and at four
   lost ticks. With `screen/project.rs` changed to write `StateKind::Other` for a moment, it failed
   with `left: ("Walk running", Other)`. The file was put back unchanged afterwards.
2. **Fixed: `no_screen_draws_in_either_waiting_colour_including_the_removal_confirmation_buttons`**
   in `web/tests/ui/styles.test.ts`. The plan says the waiting colours are allowed "in the custom
   property's declaration and in the one rule whose selector is the header's waiting-count chip, and
   in no other stylesheet rule". The developer's scan matched only a colour written out. It missed a
   rule that reads the colour through `var(--waiting)`, and it let any rule declare a `--waiting…`
   property. It now flags both, and allows the custom property only as `:root`'s `--waiting`.
   Probe: a rule `button:active { outline-color: var(--waiting); }` was added to the stylesheet for
   a moment. It draws nothing in the fixtures. The developer's version passed over it, and this one
   fails. The stylesheet was put back unchanged afterwards.
3. **Fixed: `the_turned_scene_covers_every_edge_of_the_window`** (its eight corner cases) in
   `web/tests/ui/scene-edges.test.ts`. CP-647's checked case is "the full turn toward each of the
   window's four corners (both axes at 7 degrees)". The test moved the pointer and measured the
   cover. It never checked that the scene had turned. A scene that never turned stands at rest,
   where the cover always holds, so the corner cases would pass with no turn at all. Each corner
   case now asserts the scene's turn is 7 degrees on both axes before it measures. Probe: with motion
   stopped (`reduced_motion: true`), the developer's version passed all eight corner cases, and this
   one fails them.
4. **Fixed: `at_320px_and_at_200_percent_text_every_header_plate_is_one_box_and_a_long_state_wraps_inside_its_chip`**
   in `web/tests/ui/reflow-and-contrast.test.ts`. CP-636 says "every line lies inside the chip's
   box". The test bounded each line's left and right edges only. It now bounds their top and bottom
   too.
5. **The language guide's casts, in the change's own test lines.** TypeScript `conventions.md`
   § *The constructs this packet avoids* lists "`as` outside a validated boundary". The change's new
   test lines held 17 such casts, most of them `querySelector(…) as HTMLElement`. They are replaced:
   - A new support function, `elementIn(within, selector)` in `web/tests/ui/support/dom.ts`, throws
     when nothing matches, and replaces the `querySelector` casts in `header.test.ts`,
     `change-marks.test.ts`, `reflow-and-contrast.test.ts`, `scene-edges.test.ts` and
     `scene-look.test.ts`.
   - An `instanceof KeyframeEffect` check replaces the effect cast.
   - A thrown error replaces the cast in the ground test's walk to a plate, and in the edge test's
     quad index.
   - `scene-look.test.ts` reads each layer's box directly, which replaces its tuple cast.
   The assertions are unchanged.
6. **Moved: `turnOf`**, the test helper that reads the scene's turn in degrees, from
   `web/tests/ui/motion.test.ts` into `web/tests/ui/support/scene.ts`, unchanged. The edge test now
   reuses it rather than copying it (the floor's DRY rule). `motion.test.ts` goes from 800 to 791
   lines.

**Runs, from the change worktree.** Rust, from `products/ka-desk`:

- `cargo test -p ka-desk-core --lib state_kind`: 4 passed, 0 failed.
- `cargo test -p ka-desk-core --doc`: 25 passed.
- `cargo test -p ka-desk-core --test architecture`: 9 passed.
- `cargo clippy -p ka-desk-core --all-targets --locked -- -D warnings`: no warning.
- `cargo fmt --all --check`: clean.

Web, from `products/ka-desk/web`:

- `pnpm exec vitest run` over `tests/ui/header.test.ts`, `change-marks.test.ts`,
  `reflow-and-contrast.test.ts`, `styles.test.ts`, `frame.test.ts`, `scene-look.test.ts`,
  `scene-edges.test.ts`, `scene.test.ts` and `motion.test.ts`: 9 files, 203 tests, all passed. They
  were 203 and all passed before this review too.
- `pnpm exec oxfmt --check`, `pnpm exec oxlint --type-aware --deny-warnings` (exit 0) and
  `pnpm exec tsc --noEmit`: all clean.

The card's whole `Test command:` was not run. The close runs it, with every Behave scenario.

**Branch checks.** `check_size_guard.py` and `check_moved_tests.py` over the branch printed no line
and exited 0 before this review's edits.

## The finding

No bug. The code matches its intent at every place reviewed:

- The kind is chosen from the same `running` fact as the words, and is assembled into the body.
- The header writes it through `dataset` and derives nothing.
- The stylesheet draws each plate, chip and look as CP-631 to CP-640 give them.
- The right column has no turn, and the left column's rule is untouched.
- The scene's layers bleed past the window, the scene no longer clips, and a still backstop stands
  behind it.

What this review changed is the tests: one added and four tightened, as listed above. Each of the
tightened tests and the added one was shown to fail against a broken version. No code was moved and
no file was split.

## Calls made

1. **The casts in older lines of the test files this change edits.** The question: should this
   review also replace the `as` casts in the test cases this change did not write, about 45 across
   `change-marks.test.ts`, `frame.test.ts`, `scene-look.test.ts`, `styles.test.ts`,
   `reflow-and-contrast.test.ts`, `motion.test.ts`, `support/scene.ts` and `look-and-read.spec.ts`?
   The two readings weighed:
   - They are a defect found while walking (`found_while_walking.md`), to fix on this branch.
   - They are not a defect.

   The call taken: not a defect, so nothing is fixed or cut. Many of them sit directly after an
   assertion that checked the element (for example `expect(found).toHaveLength(1)` in
   `support/scene.ts`), which the guide allows as a cast "immediately after the code that validated
   the shape". In a test, the rest can only crash the test when the element is missing. A crash fails
   the test, so none of them can let a test pass falsely, which is the harm the guide names.
   `found_while_walking.md` § *A module the change edits is brought up to the standard* reaches
   collaborators and real resources, not casts. The change's own new lines were held to the guide
   (item 5 above).

   Whose call it is: the Tech Lead's, as owner of how the TypeScript guide is applied to this
   product. If they rule the other way, the casts become a sweep across the web suite's test files,
   which is its own change, since most of them sit in files this change does not touch.
2. **The 320-pixel and 200% reflow case is one window.** The plan says "at 320 by 700 and at 200%
   text". The developer read it as one window at both, and this review keeps that reading: it is the
   strictest case for wrapping, because the most plates wrap there. The plates staying whole at 1440
   wide and at 200% is also held by the unchanged reflow tests' checks that nothing is cut. Whose call
   it is: the Tech Lead's (the plan). If they rule the other way, the test gains a second window at
   1440 by 900 and 200% text.
3. **What the waiting scan allows.** The plan names "the custom property's declaration". This review
   reads that as `:root`'s `--waiting` alone, and reads a rule that reads the colour through
   `var(--waiting)` as holding it. That fits the plan's "in no other stylesheet rule" as written.
   Whose call it is: the Tech Lead's (the plan) and the Architect's (`change_design.md` § 5, the
   `styles.test.ts` row). If they rule the other way, the scan loosens back to colours written out.

## Placement

Every piece of new logic is in the part that owns it (`docs/SDD.md` § 3), so nothing was moved:

- **The header state's kind and the choice of it:** `project-view` ("header priority … and
  renderable view records"). It is in `crates/ka-desk-core/src/domain/view/project.rs` and
  `domain/project_screen.rs`. Already there.
- **Filling the body's `state_kind` from the screen:** `project-view` ("renderable view records"),
  in `domain/screen/project.rs`. Already there.
- **The `StateKind` union and the required field:** `surface-bridge` ("typed commands and ordered
  view delivery"), in `web/src/bridge/port.ts`. It is a type, and derives nothing. Already there.
- **Writing `data-kind` on the state element:** `view-renderer` ("keyed DOM updates"), in
  `web/src/view/header.ts`. It derives nothing, so it keeps clear of `view-renderer`'s *Must not own*
  ("guessing state"). Already there.
- **The plates, the chip looks, the right column and the scene's cover:** `view-renderer`'s drawing,
  in `web/src/style.css`. No animation is started there. Already there.

No `… — placement` commit.

## Split

None. Every touched production file and test file is within its budget:

- The largest touched production file is `crates/ka-desk-core/src/domain/project_screen.rs`,
  within the Rust budget of 400.
- The largest touched test file is `web/tests/ui/change-marks.test.ts`, at 770 against the
  TypeScript test budget of 800.
- `web/tests/ui/motion.test.ts` went from 800 to 791 with this review's move.
- `web/src/style.css` is CSS, which is not a registered language, so it has no budget.

`check_size_guard.py` and `check_moved_tests.py` over the branch passed.

## The language resolution

- **Languages:** Rust and TypeScript, from step 1 of the chain, the `project.md` `Languages:` line.
- **Rust:** the packet `languages/rust/` was opened, with its `README.md` and the seven concern files
  it routes: `toolchain.md`, `layout.md`, `quality_gates.md`, `conventions.md`, `errors_logging.md`,
  `testing.md` and `environment.md`.
- **TypeScript:** the packet `languages/typescript/` was opened, with its `README.md` and the same
  seven concern files.
- **Also read:** the floor, `languages/developer_standards.md`, and beside the packets
  `arch_defaults.md` and `testing_doctrine.md`.

What the bar found:

- **No unit builds its own collaborator,** and no unit test touches a real resource. The new core
  test hands the desk its ports' checked mocks (`mockall`), as the file's other tests do.
- **Closed sets:** `StateKind` is an `enum` in Rust (`rust/conventions.md`, "A value with a closed set
  of possibilities is an `enum`") and a string-literal union in TypeScript
  (`typescript/conventions.md`, "A closed set of values is a union of string literals").
- **Doc example:** the Rust `///` on `StateKind` carries a worked example, which runs as a doc test.
- **Where the packet beat the file's habit:** TypeScript's "`as` outside a validated boundary" is
  applied to the change's own test lines. The files' existing habit of casting after `querySelector`
  is left in older lines (Calls made, item 1). This divergence from the surrounding files is
  recorded here, as `languages/README.md` § *Precedence* asks.
