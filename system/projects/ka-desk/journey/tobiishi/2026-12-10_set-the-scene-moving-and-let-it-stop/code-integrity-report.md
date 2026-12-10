# Code integrity report — 2026-12-10_set-the-scene-moving-and-let-it-stop

Integrity: pass

A clean pass. The code does what the change's plan, spec and design say it should do, and no test
went red. This review added six test cases for four behaviours of the spec that no test proved
yet. It changed no code, moved nothing and split nothing.

## The deferrals

None. The newest closing marker (b8549d4a, "implementation complete") reads "All 8 tasks have
landed; none is deferred." and carries no `Deferred:` line, so there was nothing to check.

## What was reviewed

The product `products/ka-desk`, at the branch's tip 1f7fc97d against its base e38729aa: every
production and test file the change's code commits touched. That is the core's new port, the view's
new fields, the change-line keys and the reduced-motion read in `crates/ka-desk-core`; the
`reduced_motion` adapter and its wiring in `crates/ka-desk-app`; and the bridge types, the new
`web/src/motion/`, the view, the stylesheet and `web/src/main.ts` in `web`. The QA files under
`.behave/` are QA's step and were not reviewed as code, though they were counted for Step 0b.

## The intent it was checked against

- `tl_instruction.md` — the primary intent: tasks 1 to 8, each task's *Behaviours to verify*, its
  *Held by review* lines, its hints and the TL Review Notes.
- `change_spec.md` — CP-472 to CP-501 and its Examples and Locked Answers.
- `change_design.md` — the parts table, the sub-jobs, the code strategy and § 5 test additions.
- `docs/DESIGN.md` § Components, *Motion* and § Elevation & Depth, *Pointer turn* — the values
  `timings.ts` is held to by review.
- `docs/fdr.md` exists and was not needed: the spec quotes every rule this change is held to.

## The tests added or fixed

All six cases are in `web/tests/ui/motion.test.ts`, layer 4. No test was wrong, so none was fixed.

1. `the_scene_returns_unturned_when_the_pointer_leaves_by_%s` — three cases: a `pointerleave` on
   the document's root, a `mouseleave` on the document, and a `mouseout` that moved to nothing. Each
   checks that the scene ends with no animation and no transform. CP-478 says "When the pointer
   leaves the window, the scene returns to its unturned pose". The design's hint for `turn.ts` names
   four ways a browser reports this, and the existing test sent only the fourth, a `mouseleave` on
   the root.
2. `a_pointer_passing_from_one_element_to_another_keeps_the_turn` — a `mouseout` into another
   element of the page does not return the scene to unturned. The pointer has not left the window, so
   by CP-478 the scene still faces it. Without this case, code that treated every `mouseout` as
   leaving would pass.
3. `with_reduced_motion_on_pressing_pause_on_and_off_starts_nothing_and_its_word_stays` — CP-486:
   "While the setting is on, the control still toggles … but turning it off starts no motion, and
   'Motion reduced by macOS' stays beside it". This is the spec's Example "Reduced motion is on; the
   owner presses 'Pause motion' twice". The unit test covered the state's decision, and no test
   covered the page acting on it.
4. `a_confirmation_open_over_the_project_view_runs_no_entrance_and_leaves_pause_last_and_usable` —
   CP-479 says opening or closing "a confirmation" runs no entrance. CP-482 says that while one is
   open over the project view, the control "stays visible and usable". The existing tests covered the
   list layer and not a confirmation inside it.

**Each new case fails when its behaviour breaks.** The proof is three changes made to the code and
then undone, with the code checked byte for byte afterwards:

- With the `mouseleave` listener on the document removed, the document case failed.
- With every `mouseout` counted as leaving, the case for passing between elements failed.
- With motion resumed on every toggle, case 3 failed.

## The finding

**No issues.** The code does what its intent says. Every behaviour in the plan, spec and design now
has a test that matches it, and every test that reaches the change passes.

What was checked beyond the tests:

- **The timings against DESIGN.md.** These values are held by review. Each value in `timings.ts`
  and `ambient.ts` matches the *Motion* table:
  - water lines: 46px over 9 s, linear;
  - clouds: periods 38, 47, 53 and 60 s, up to 90px each way, ease-in-out;
  - the running ball: a 36px hop over 1.1 s, ease-in-out;
  - the lanterns: 5° each way over 3.4 s;
  - the entrance: 22px over 0.8 s with `cubic-bezier(0.2, 0.7, 0.2, 1)`, a 60 ms stagger capped at
    300 ms;
  - the rise: 8px over 240 ms;
  - the turn: at most 7° over 300 ms, ease-out, from *Pointer turn*.
- **The release reader.** This is held by review. `WorkspaceReducedMotion` makes the one `NSWorkspace`
  call inside `autoreleasepool`, has no `unsafe`, and writes no `warn` line.
- **Endless animations left on a removed scene.** When a screen with no scene replaces the project
  view, the scene's endless animations are never cancelled one by one. A probe in Chromium found
  that the browser reports none of them: the removed scene's elements list no animation, and
  `document.getAnimations()` went from 11 to 0. Nothing on screen moves and no stopped-motion check
  can see them, so this is not a defect against CP-483 or CP-487. The probe was a throwaway case and
  was removed.
- **Collaborators.** No unit builds its own collaborator:
  - `index.ts` makes the one effects object and hands it to `ambient`, `turn`, `entrance` and `rise`;
  - `main.ts` alone calls `createMotion(window)`;
  - the desk takes `MotionSetting` through `DeskPorts`.
- **Unit tests and real resources.** No unit test touches a real resource:
  - `motion-state.test.ts` is pure;
  - the core's desk tests hand `MockMotionSetting` in through `DeskPorts`;
  - `tests/reduced_motion.rs` is layer 2 and uses a temporary folder it makes for itself.

## Calls made

None.

## Placement

Every piece of new logic is already in the part that owns it, by `docs/SDD.md` § 3. Nothing was
moved, so there is no placement commit.

- **The `MotionSetting` port** (`ports/native.rs`) — the Core ↔ `native-services` seam ("motion
  preference"). Already there.
- **Reading macOS's setting** (`adapters/reduced_motion.rs` and its `scripted.rs`) — `native-services`
  ("reduced motion"). Already there.
- **Wiring the two readers** (`main.rs`) — `app-entry`. Already there.
- **Following the setting into the session** (`domain/desk/motion.rs`, with one call in
  `following.rs`) — no part's *Owns* names it. The design records this as kind (e): the desk owns it,
  beside the window-title handoff. It is placed as the design says.
- **The view's new fields, the words, the running mark on stones and the keys and mark of change
  lines** (`view.rs`, `view/project.rs`, `screen.rs`, `scene.rs`, `project_screen/changed.rs`,
  `words.rs`) — `project-view` ("renderable view records"). Already there.
- **The bridge types** (`bridge/port.ts`) — `surface-bridge`. No new logic.
- **The pause state, every animation, the turn, the entrance and its first-input finish, the rise,
  and the cancel on stop** (`web/src/motion/`) — `motion-controller`. Already there.
- **The pause control, the still clouds, water lines, lanterns and balls, each body's `panels()`,
  and the calls that tell motion a screen opened or a change line appeared** (`web/src/view/`,
  `style.css`) — `view-renderer`. Already there. It starts no animation, and the layer-6 check holds
  `animate(` inside `motion/`.

## Split

None. Every touched production file ends within its 400-line budget, or smaller than at the base:

- **Largest Rust file:** `domain/desk/following.rs`, 339 lines.
- **Largest TypeScript file:** `view/setup-screens.ts`, 226 lines.
- **Two Python files over budget, both QA's Behave files and both smaller than at the base:**
  `.behave/features/steps/scene_and_frame_steps.py` (1038 at the base, 1019 now) and
  `.behave/features/ka_desk.py` (565 at the base, 495 now). The rule asks for no more.

## The language resolution

- **Languages:** Rust and TypeScript, declared in `project.md` `Languages:` (chain step 1).
- **Rust packet:** `README.md`, with all seven concerns it routes: `toolchain.md`, `layout.md`,
  `quality_gates.md`, `conventions.md`, `errors_logging.md`, `testing.md` and `environment.md`.
- **TypeScript packet:** the same: `README.md` and its seven concern files.
- **Read beside them:** `arch_defaults.md`, `testing_doctrine.md`, `languages/developer_standards.md`
  and `languages/README.md` § *Precedence*, with its § *A fix that hands a collaborator in is not a
  topology decision*.

The lines that bore on this review:

- `typescript/conventions.md` § *The constructs this packet prefers*: "A unit is given its
  collaborators through a type". This holds, as § *The finding* says.
- `rust/conventions.md`: "A unit is given its collaborators through a trait". This holds for
  `DeskPorts.motion`.
- `testing_doctrine.md` § *A unit test hands its unit fakes and touches nothing real*. This holds,
  as § *The finding* says.
- `typescript/testing.md`: "Layer 4 runs in a real browser". The new cases run in Chromium.
- `typescript/layout.md`: "`index.ts` holds re-exports and nothing else". `web/src/motion/index.ts`
  departs from it by assembling `createMotion`, as the design's file list requires. The developer
  already handed this on as a packet departure in `deferred_decisions.md`, and this review leaves it
  there.
- **The format, lint and type gates over the test file this review changed:** `oxfmt --check`,
  `oxlint --type-aware --deny-warnings` and `tsc --noEmit` all pass.

## Tests run

Each run was made from the change worktree, by the test ids that reach the change. The card's whole
`Test command:` was not run, because the close runs it.

| Run | Result |
|---|---|
| `cargo test --manifest-path products/ka-desk/Cargo.toml -p ka-desk-core` | 303 passed; 13 doc tests passed |
| `cargo test … -p ka-desk-app --features test-bridge --test reduced_motion --test architecture --test native_fakes --test responsiveness --test configuration --test settings_file` | 4, 10, 8, 2, 8 and 14 passed |
| `pnpm exec vitest run` over `tests/unit/motion-state.test.ts`, `tests/unit/view-feed.test.ts`, `tests/ui/{motion,header,scene,frame,reflow-and-contrast,reduced-motion,renderer,project-view}.test.ts` and `tests/architecture`, run before the additions | 13 files, 137 passed |
| `pnpm exec vitest run tests/ui/motion.test.ts`, run after the additions and the format | 38 passed |
