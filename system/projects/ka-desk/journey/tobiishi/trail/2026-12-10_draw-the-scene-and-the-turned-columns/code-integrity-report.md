# Code Integrity Report — draw-the-scene-and-the-turned-columns

Integrity: pass

The change does what its intent says. No test went red against the code, so no code was fixed. The
review added three tests for rules of the spec that no test proved. One of them closes a real gap:
no test could see whether the scene is painted over the parts, because the scene is inert and every
hit test passes through it. Paths below are relative to the product's folder, `products/ka-desk`,
unless they start with `system/`.

---

## Deferrals

**None.** The newest closing marker, `developer: 2026-12-10_draw-the-scene-and-the-turned-columns —
implementation complete` (b7ac216e), carries no `Deferred:` line, so there were no deferrals to check.

## What was reviewed

The change's production code, on the branch against `main`:

- `crates/ka-desk-core/src/domain/scene.rs` (new) — `scene_of`, which builds the scene record.
- `crates/ka-desk-core/src/domain/project_screen.rs`, `project_screen/running.rs`,
  `project_screen/stands.rs` — the three shared helpers `journey_status`, `change_status` and
  `is_open`, and the parts routed through them.
- `crates/ka-desk-core/src/domain/view.rs`, `view/project.rs`, `screen/project.rs`, `domain.rs` —
  `Scene`, `SceneObject`, `SceneKind`, the `scene` field on `Body::ProjectView`, and where it is
  filled.
- `web/src/bridge/port.ts`, `web/src/bridge/index.ts` — the scene's port types.
- `web/src/view/scene.ts` (new), `web/src/view/project-view.ts` — drawing the scene record.
- `web/src/style.css` — the scene's look, the layer order and the frame of the five parts.
- `web/package.json` — madge, and TypeScript 6's API beside TypeScript 7.

And the change's tests: `domain/scene/tests.rs`, `domain/view/tests.rs`, `domain/screen/tests.rs`,
`web/tests/architecture/cycles.test.ts` and `imports.test.ts`, `web/tests/ui/scene.test.ts`,
`frame.test.ts`, `reflow-and-contrast.test.ts` with its support fixtures, and
`web/tests/e2e/look-and-read.spec.ts` with the scripted server's support. QA's Behave features and
steps were read only to learn how they check that nothing covers a line (§ *The tests added or
fixed*); they are QA's layer 7, run by the close.

## The intent it was checked against

- `system/projects/ka-desk/journey/tobiishi/2026-12-10_draw-the-scene-and-the-turned-columns/tl_instruction.md`
  — the primary intent, Tasks 1 to 7, with its TL Review Notes.
- `change_spec.md` in the same folder — CP-441 to CP-471 and the Examples table.
- `change_design.md` in the same folder — § 3's page contract, § 4's hints and the Architect Review
  Notes.
- `docs/DESIGN.md` § Layout and § Elevation & Depth — the values the stylesheet must carry: the
  320px to 372px columns at the outside edges, the 5 degree turn at 1400px perspective, the 1100px
  scene perspective from the horizon at 30%, the water-stroke mask, and the layer order.
- `docs/fdr.md` exists. It was not opened: the spec cites the FDR rules it rests on, and no question
  of this review turned on them.

## The tests added or fixed

No test was fixed: every existing test reads as the intent says. Three were added. All three passed
on the code as it stands.

**Added — `domain::scene::tests::posts_keep_the_seeds_order_and_stand_past_every_gate`** (layer 1, no
fakes needed: a pure function over values). CP-445 says the posts keep the server's order and every
post is farther than every gate. The developer's tests drew only one post, and only from a station
the seed lists after the open one. This test lists a station ahead before the open one and another
after it: the scene is gate "Walk it", post "Zeta", post "Alpha". It would fail if posts were sorted,
or interleaved with the gate in the seed's order.

**Added — `the_columns_stand_at_the_windows_outer_edges_with_the_landscape_between_them`**
(`web/tests/ui/frame.test.ts`, layer 4, the bridge faked as the file's other tests fake it). CP-454
says "the columns stand at the window's outer edges, with the scene's centre between them", and
DESIGN.md § Layout says "The columns remain at the outside edges, leaving the extra width to the
landscape." The developer's tests checked only which side of the centre each part stands on, so a
frame with both columns pushed toward the centre would have passed. At 1440 and at 960 pixels wide,
this test asserts that the three left parts share one left edge, that the left column's margin
equals the right column's within 1 pixel, and that the margin is smaller than the space between the
columns (Calls made 3).

**Added — `the_scene_is_painted_under_every_line_and_control_of_the_view_and_the_list_layer`**
(`web/tests/ui/frame.test.ts`, layer 4, run at 1440 wide, 320 wide and 200% text). CP-460 says no
scene object is drawn over any part's text or control, and DESIGN.md's layer order puts the scene at
the back. Every test that checks it, the developer's and QA's Behave steps alike, hit-tests with
`elementFromPoint`. An inert element takes no part in hit testing, so those tests pass through the
scene wherever it is painted, in front of the parts or behind them. The new test lets the scene
answer hit tests inside the test only. It removes `inert` and turns pointer events back on for the
scene's elements. Then it checks that, at the centre of every element of the view and of the open
list layer that shows text or is a control, the hit is not in the scene. To check that the test can
fail, the scene's `z-index` was set from `-1` to `10` for one run and then put back. The new test
failed at all three sizes, and the other 35 tests of `frame.test.ts`, `scene.test.ts` and
`reflow-and-contrast.test.ts` all passed with the scene painted in front of the parts (Calls made 2).

## The finding

**No issues.** Every behaviour of the intent now has a test that proves it, and the code passes all
of them. No piece of logic was misplaced, and no file is over its budget. The three tests above were
added. The tests run:

- `cargo test --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core --lib -- domain::scene:: domain::view:: domain::screen:: domain::project_screen::`
  — 118 passed, 0 failed; `--doc Scene` — 3 passed.
- `pnpm --dir products/ka-desk/web exec vitest run tests/ui/frame.test.ts tests/ui/scene.test.ts tests/ui/reflow-and-contrast.test.ts tests/ui/project-view.test.ts tests/ui/list-layer.test.ts tests/ui/styles.test.ts tests/ui/reduced-motion.test.ts tests/architecture`
  — 10 files, 83 tests passed.
- `pnpm --dir products/ka-desk/web exec tsc --noEmit` exits 0, and `tsc --version` prints `Version
  7.0.2`, as Task 1's held-by-review line asks. `oxfmt --check` and `oxlint --type-aware
  --deny-warnings` pass over the edited `frame.test.ts`. `cargo fmt --all --check` passes, and
  `cargo clippy --workspace --all-targets -- -D warnings` exits 0.

The held-by-review lines of the plan were read against the code and hold:

- the three public records carry a `///` worked example each, and the three doc tests pass;
- `scene.rs` imports `project_screen`, and `project_screen` does not import `scene`, so it adds no
  cycle;
- `scene.ts` sets `--scene-place` and `--scene-count` through `style.setProperty` and `data-scene-for`
  through `dataset`, and writes no `style` attribute and no markup;
- the stylesheet colours scene objects by kind, names neither waiting colour, and has no soft
  shadow, blur or glow. Its one soft edge is the water-stroke mask, at the values DESIGN.md
  § Elevation & Depth gives ("ellipse 52% by 90%, centred at 50% 62%; fully opaque through 30%,
  fading to transparent at 78%"). It names no `url()`, so it fetches nothing;
- a missing madge fails `cycles.test.ts`: `spawnSync` returns an error and
  `expect(run.error).toBeUndefined()` fails. Nothing in the file skips or returns early.

**Collaborators and real resources.** No unit this change wrote builds a collaborator: `scene_of`
is a pure function of the open project and the offers, and `createScene` is handed its `Document`.
No unit test touches a real resource. `cycles.test.ts` starts madge and reads the package's files,
but it is the layer-6 architecture test, not a unit test, and it reads only what is committed beside
it.

**Handed on, already written.** `deferred_decisions.md` holds the packet departure for
`crates/ka-desk-core`'s required architecture test, written by `development-design`. This review
found it there and wrote no new entry.

**Noted, not changed.** Two comments wrap badly after an edit. One is the comment on
`createProjectView` in `web/src/view/project-view.ts`, where "The page decides" ends a short line.
The other is in `web/src/style.css`, over `.scene-stone`, where one line runs past the others. They
are cosmetic and no test reaches them, so a clean pass leaves them as they are.

## Calls made

1. **Is QA's new Behave steps file a production file under the 400-line budget?**
   `.behave/features/steps/scene_and_frame_steps.py` has 1,038 lines. Read literally, the Python
   guide's test-file rule (`<CORE>/doctrine/engineering/languages/python/conventions.md` § *File and
   function budget*: a path with a `tests/` folder, or a file named `test_*.py` or `conftest.py`)
   does not match it, so it would count as production and Step 0b would split it. **Taken:** it is
   test code, layer 7, and has no budget. The reasons: it is a QA-owned acceptance test
   (`testing_doctrine.md` § *Layers 6–7*). Behave fixes its folder as `features/steps/`, which the
   rule's path test did not foresee. Python is not one of the product's declared languages. The
   product's own `code-quality.json` measures only `crates/ka-desk-app`, `crates/ka-desk-core` and
   `web`. And the earlier units' step files, `project_steps.py` at 1,012 lines and `ka_desk_steps.py` at
   902, stand on `main` unsplit after their own integrity reviews. The
   question belongs to the owner of the Python guide. **If ruled the other way**, this file and the
   two older ones are split into several step modules under `features/steps/`. That is QA's file,
   and the split is QA's to make.
2. **What does "nothing is drawn over" in CP-460 mean for an inert scene?** One reading is hit
   testing, which every existing check uses. The other is what is painted on top. **Taken:** what is
   painted on top. The spec says "drawn over", and DESIGN.md's layer order is about painting. Hit
   testing cannot see an inert scene at all, so it cannot prove either reading. The test reads the
   paint order through hit testing, after making the scene hit-testable inside the test only. The
   code is unchanged. The question is the spec's, the Product Owner's. **If ruled the other way**,
   the new test is redundant and can be removed.
3. **What can a test measure for "the columns stand at the window's outer edges"?** The spec names
   no measure. **Taken:** the weakest measure that would still catch columns pulled inward. The left
   column's parts share one outer edge, the two outer margins are equal within 1 pixel, and each
   margin is smaller than the space between the columns, which is where DESIGN.md puts "the extra
   width". The exact margin stays DESIGN.md's. The question is the spec's, the Product Owner's, with
   the values the design seat's. **If ruled tighter**, the test asserts DESIGN.md's margin.
4. **With scrollbars that take room, does the 960-pixel threshold count the window or the content?**
   The developer recorded that the root reserves the scrollbar gutter on both edges, so where
   scrollbars take room, two columns start a little above 960 pixels of window width. CP-454 sets
   two columns "at every width at which DESIGN.md § Layout sets two columns", and DESIGN.md says
   "At widths below 960 CSS pixels, use one column". **Taken:** the developer's reading is kept. The
   flattening has to follow enlarged text, which only a container query on the content does
   (design § 4, D). macOS's default scrollbars take no room, and there the threshold is the window's
   960 pixels; the test browser behaves the same, and `two_columns_hold_at_960_pixels_wide` passes.
   Any other threshold would guess at a scrollbar's width, and with overlay scrollbars it would set
   two columns below 960 pixels. The question is DESIGN.md's, the design seat's. **If ruled that the
   window's width governs even with scrollbars that take room**, the flattening needs a way to
   follow both the window's width and the root font size, which is a design change and not a fix.

## Placement

The parts table is `docs/SDD.md` § 3. Each piece of new logic was walked to its owning part:

- Which objects the scene draws, in what order, and whether a path runs through them
  (`crates/ka-desk-core/src/domain/scene.rs`) → `project-view`, which owns "renderable view
  records". Already there.
- The three shared reading helpers (`project_screen.rs`) → `project-view`. Already there.
- The scene's port types (`web/src/bridge/port.ts`, `index.ts`) → `surface-bridge`, which owns the
  "typed … view delivery". Already there.
- Drawing the scene record as page elements (`web/src/view/scene.ts`, `project-view.ts`) →
  `view-renderer`, which owns "keyed DOM updates … layers". Already there.
- The scene's static look, the frame and the layer order (`web/src/style.css`) → `view-renderer`.
  SDD § 3 gives `motion-controller` the "CSS scene". `change_design.md` § *Records this change makes
  false* already names that row, so this is a record to correct, not a misplacement. With nothing
  moving there is no effect for `motion-controller` to own, and NFDR QC-9 forbids `web/src/motion/`
  the bridge's types the scene record needs. Already there.

No move was made, so there is no placement commit.

## Split

**None.** No production file the change touched, or this review touched, is over its language's
budget of 400 counted lines (Rust and TypeScript `conventions.md` § *File and function budget*). The
largest are `project_screen.rs` at 240 lines, `running.rs` at 206, `port.ts` at 183,
`project-view.ts` at 163 and `stands.rs` at 139. `scene.rs` is 76 lines and `scene.ts` is 60.
`web/src/style.css`, `package.json` and the lockfile are of no registered language and have no
budget. The Behave steps file is test code (Calls made 1).

## Language resolution

- **Rust** — step 1 of the chain, `project.md` `Languages:`. Packet
  `<CORE>/doctrine/engineering/languages/rust/README.md` opened, with its seven concern files:
  `toolchain.md`, `layout.md`, `quality_gates.md`, `conventions.md`, `errors_logging.md`,
  `testing.md` and `environment.md`.
- **TypeScript** — step 1, `project.md` `Languages:`. Packet
  `<CORE>/doctrine/engineering/languages/typescript/README.md` opened, with its seven concern files,
  the same seven names.
- Read beside them: `<CORE>/doctrine/engineering/languages/developer_standards.md`,
  `<CORE>/doctrine/engineering/arch_defaults.md` and
  `<CORE>/doctrine/engineering/testing_doctrine.md`. The code was held to all of them. Two lines
  bore on the review: `testing_doctrine.md` § *The required architecture test*, which is met for
  the web package and handed on for the core, and the budget sections, which Calls made 1 reads.
