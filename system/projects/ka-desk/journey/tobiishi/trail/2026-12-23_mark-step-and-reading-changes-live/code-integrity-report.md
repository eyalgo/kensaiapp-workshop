# Code integrity report — 2026-12-23_mark-step-and-reading-changes-live

Integrity: pass

Reviewed 2026-12-24 by the Senior Engineer, running `development-code-integrity` in the change
pipeline's workflow mode. The code does what its intent says. Nine tests the intent asks for were
missing, and all nine pass on the code as the developer left it. One kept acceptance step was
wrong: it could read a line's own entrance as a movement. It now waits for the entrance to end
before it watches. One doc comment sat on the wrong function, and it was put back.

## Deferrals

None. The newest closing marker, `d81af6a1` (`developer: 2026-12-23_mark-step-and-reading-changes-live
— implementation complete`), carries no `Deferred:` line.

## What was reviewed

The code this change wrote under `products/ka-desk`, `main..2026-12-23_mark-step-and-reading-changes-live`:

- **Core, `crates/ka-desk-core/src/domain/`:**
  - `desk.rs`: publishing compares views with the moves stripped, and stamps first-shown marks.
  - `desk/following.rs` and `desk/opening.rs`: they carry the reading changes through an answer and
    through an opening.
  - `project/reading_changes.rs` (new): withdrawal and return of `read_change_step` and
    `read_walk_states`.
  - `project_screen/changed.rs`, `project_screen/running.rs` and `project_screen/words.rs`: the four
    *Running now* lines, where they stand, and their templates.
  - `change_marks.rs`: `Marked.first_given`.
  - `scene/place.rs` and `scene/moves.rs`: the mark key on a part, and `with_moves`.
  - `screen/project.rs` and `view/project.rs`: the wiring, and `SceneObject.moves`.
- **Web, `web/src/`:**
  - `port.ts`.
  - `motion/move.ts` (new), `motion/index.ts` (`Motion.move`) and `motion/timings.ts`
    (`MOVE`, 8px over 240ms).
  - `view/scene.ts`: hands the moves over after the first drawing.
- **The tests this change wrote,** in the core, in the web and in `.behave`.

## The intent it was checked against

- The primary intent: `tl_instruction.md`, tasks 1 to 13, each with its *Behaviours to verify*.
- The spec behind it: `change_spec.md` (CP-570 to CP-585), read with `change_design.md` (the parts,
  the blast radius and § 5's cases) and `change_request.md` (what must not be weakened, and what is out
  of scope).
- Context: `docs/fdr.md` (R-61) and `docs/SDD.md` § 3.

## The tests added or fixed

Added in commit `5896d0da` (`… — tests`). All nine pass on the developer's code.

| Test | File | Why |
|---|---|---|
| `a_step_added_after_plan_is_marked_new_and_moves_only_its_own_stone` | `desk/tests/change_marks/moves.rs` | CP-570 Example row 2. Until now it was proved only on a hand-built part, never through the real ledger. |
| `the_change_in_flight_replaced_moves_every_stone_by_the_change_lines_mark` | same | CP-570 Example row 3. Nothing proved it. |
| `a_running_walks_step_changing_marks_its_line_and_moves_no_stone` | same | CP-570 Example row 4 and CP-584 ("A step line of a running walk moves no stone"). A change is in flight, so the test can tell. |
| `lost_with_a_standing_mark_and_answering_with_the_same_steps_draws_it_again_and_moves_nothing` | same | CP-570 Example row 9. The existing `lost_and_answering_with_the_same_steps_gives_none` has no standing mark, so it could not tell a kept key from no key. |
| `a_walks_return_line_stands_after_the_walks_lines_and_before_nothing_is_running` | `project_screen/tests/change_lines.rs` | CP-575 items 4 to 6, and CP-584 Order. |
| `with_both_readings_drawing_lines_each_return_line_follows_its_own_readings_lines` | same | CP-575 items 2 to 5, with both readings' own lines drawn. |
| `no_template_has_a_slot_for_a_name_the_journey_gives_only_the_age` | same | CP-578: a line says only that a reading went or came back, and how long ago. |
| `a_newer_view_100_ms_into_a_stones_movement_neither_restarts_nor_stops_it` | `web/tests/ui/move.test.ts` | CP-571 Example row 2, on the page wired to the real motion controller. |
| `with_pause_or_reduced_motion_a_view_that_moves_a_stone_and_adds_a_reading_line_starts_no_animation` | same | CP-572 Example row 1, CP-585 Stopped and FDR R-61. Both ways of stopping motion: the Pause button and reduced motion. |

The desk's test script gained two settings, test support only: the change's key and a walk's step.
With their defaults it serves the existing tests exactly as before.

Fixed in the green commit:

| Test step | File | Why |
|---|---|---|
| `watch_noted_until_age` | `.behave/features/steps/reading_line_motion_steps.py` | The age watch started while the line could still be rising into place, 8px over 240ms. The watch reads the line's position on the page, so an entrance still under way read as a movement the age made. CP-576 and CP-579 ask that the line not move when its age changes, and say nothing about its entrance. See **Calls made**, 1. |
| `watch_mark_until_age` | `.behave/features/steps/change_mark_watch_steps.py` | The same race in a step kept from an earlier change. It was fixed by the boy-scout rule. See **Calls made**, 4. |

## The finding

The code had no bug. Every behaviour the intent names now has a test that matches it, and the
suites below pass. Three things were found and fixed in place:

1. **A wrong acceptance step: a race.** The scenario "A withdrawal line keeps its age … goes on a
   project switch", in `ka_desk_says_when_a_running_now_reading_stops_being_given_or_is_given_again.feature`
   at line 113, failed twice on unchanged code. It then passed six times in a row. The failure message
   was not kept, so the cause is reasoned, not seen:
   - The failing step was "the mark's age went from "just now" to "1 min ago" while it was watched,
     and the mark did not move".
   - The run took 66 seconds, so the age change was read and the movement check is the part that
     failed.
   - The watch reads absolute positions and allows 0.5px of movement, so an entrance still rising
     when the watch starts fails it.

   Both age-watch steps now wait for a named settle of 0.4 seconds before they watch: the DESIGN row's
   240ms, with room for the browser's frames. This removes the cause by construction. The failure was
   never brought back on demand, so the fix is not proved by a red turning green.
2. **A doc comment on the wrong function.** In `crates/ka-desk-core/src/domain/desk.rs`, the
   developer put `without_moves` between `read_setting`'s doc comment and `fn read_setting`. That left
   the setting's doc (CP-32, CP-33, CP-39) on `without_moves`, and `without_moves`'s own doc sat above
   it. The two were put back in order, with no change in behaviour. This is a found-while-walking fix.
3. **One test file split by topic** to make room for the added tests (see **Split**). No file was over
   its budget.

The request also asked for the missing key check across pending, refused and superseded openings
(task 9). It is present:
`pending_refused_and_superseded_openings_keep_the_published_opening_serial` asserts that the mark on
"Step: review" keeps its key.

## Calls made

1. **The flaky acceptance scenario: was the test wrong, or the product?**
   - The readings: (a) the line moves when its age changes, a product bug; (b) the watch starts during
     the line's entrance, a test bug.
   - Taken: (b). The product draws the age text in place, and the unit and page tests that prove the
     line stays still pass. The failure came and went on unchanged code, and the only movement a line
     makes is its entrance. The spec asks that the age change move nothing, and says nothing against an
     entrance.
   - The fix is the smaller one and easy to undo: a named settle, as `testing_doctrine.md` asks of a
     read that proves an absence. It changes no assertion.
   - Whose call: QA, who owns the scenario's steps, can confirm or reverse it. If QA rules the other
     way, the settle comes out and the age movement is chased in `web/src/view/` as a product defect.
2. **The motion assembly left in `web/src/motion/index.ts`.**
   - The question: this change added `Motion.move` to a file that still assembles the controller, which
     departs from the TypeScript packet's `layout.md`. Should the review move it?
   - Taken: no. `change_request.md` puts "moving the motion assembly out of `web/src/motion/index.ts`"
     out of scope and leaves it with the station for later units. `change_design.md` § 3 lists the file
     at about 72 lines, far under its 400. Moving it here would change what the request says.
   - Whose call: the PM, who owns the station's later units. If the PM wants it moved now, it is a split
     inside `motion-controller`, with no interface change.
3. **A topic split of a test file that was under its budget.**
   - The question: adding the desk tests would have taken `desk/tests/change_marks.rs` (767 lines) over
     the 800-line test budget. The readings: add the tests elsewhere, or split by topic first.
   - Taken: split first, moving the movement tests into `change_marks/moves.rs` with every assertion
     unchanged, so the new tests sit beside the ones they extend.
   - Whose call: the Senior Engineer's own. It is layout, inside one part.
4. **Fixing a kept acceptance step from an earlier change.**
   - The question: `change_mark_watch_steps.py::watch_mark_until_age` has the same race as call 1, but
     an earlier change wrote it.
   - Taken: fixed in place under `found_while_walking.md`. The fix is a few lines, in a file this
     change's acceptance run reaches, and it is the same fix as call 1.
   - Whose call: QA. If QA reverses it, only the settle line comes out.

## Placement

Every new piece of logic is in the part `docs/SDD.md` § 3 gives it, so no move was made and there is
no placement commit.

- `project-view` (crates/ka-desk-core):
  - `project/reading_changes.rs`, `project_screen/changed.rs`, `project_screen/running.rs`,
    `project_screen/words.rs`;
  - `change_marks.rs` (`first_given`), `scene/place.rs`, `scene/moves.rs`, `view/project.rs`
    (`SceneObject.moves`);
  - `screen/project.rs`. All of this is renderable view records and their readings.
- `desk-dispatch` (crates/ka-desk-core): `desk.rs` (`without_moves`, `stamp_first_shown`),
  `desk/following.rs` and `desk/opening.rs`.
- `surface-bridge` (web): `port.ts`, the view record's type.
- `view-renderer` (web): `view/scene.ts`. It hands the moves to motion after the first drawing.
- `motion-controller` (web): `motion/move.ts`, `motion/index.ts` and `motion/timings.ts`.

## Split

None was owed. Every file the change touched ends within its budget: the production budget is 400
lines and the test budget is 800. One test file was split by topic to make room for the review's own
tests (**Calls made**, 3), in commit `f66303f2` (`… — split`).

- `crates/ka-desk-core/src/domain/desk/tests/change_marks.rs`, against the 800-line test budget:
  - At the change's base it was 485 lines. Before the split it was 767.
  - It became:
    - `desk/tests/change_marks.rs`, 628 lines: tests that the desk publishes, keeps and ages the
      change marks.
    - `desk/tests/change_marks/moves.rs`, 145 lines: tests that the desk says which stone moves.
  - After this review's added tests they are 644 and 224 lines.
- Tests run before and after the split, from `products/ka-desk`:
  `cargo test --locked -p ka-desk-core --lib -- desk::tests::change_marks` gave 19 passed, 0 failed
  each time.
- Branch checks: `check_size_guard.py` and `check_moved_tests.py` over the branch exit 0, both after
  the split and again before the green commit.

## Language resolution

- **Languages:** Rust and TypeScript, taken from `project.md` `Languages:`. Step 1 of the chain in
  `core/doctrine/engineering/languages/README.md` answered.
- **Packets read:** the Rust packet and the TypeScript packet, each with the concern files it routes.
- **Also read:** `developer_standards.md`, `core/doctrine/engineering/arch_defaults.md` and
  `core/doctrine/engineering/testing_doctrine.md`.
- **Python:** the `.behave` steps are Python, and were held to `testing_doctrine.md` (a settle named as
  a settle, and no run repeated until it passes).
- **Departures:** none from the packets, apart from the `index.ts` layout point handed to the PM
  (**Calls made**, 2).
- **Collaborators and real resources:** no unit builds its own collaborator. The core reaches the clock,
  the journey and the settings through `DeskPorts`. No unit test touches a real resource.

## Commands and counts

All commands run from `products/ka-desk`, or its `web/` or `.behave/` folder, on the final tree:

- `cargo test --locked -p ka-desk-core --lib`: 437 passed, 0 failed. The baseline before the review
  was 430.
- `cargo test --locked -p ka-desk-core --test architecture`: 9 passed.
- `cargo test --locked -p ka-desk-core --doc`: 22 passed.
- `cargo clippy --locked -p ka-desk-core --all-targets -- -D warnings`: clean.
- `cargo fmt --check`: clean.
- `npx vitest run tests/ui/move.test.ts tests/ui/scene.test.ts tests/ui/project-view.test.ts
  tests/ui/motion.test.ts tests/ui/reflow-and-contrast.test.ts tests/architecture`: 8 files,
  121 passed. The baseline for the UI files was 105.
- `npx tsc --noEmit`: clean. `oxfmt` on the edited test file: clean.
- `uv run --locked behave` on the change's five features (`ka_desk_keeps_a_header_mark_…`,
  `ka_desk_keeps_stones_still_…`, `ka_desk_marks_each_change_of_state_…`,
  `ka_desk_moves_the_stone_of_a_step_that_changes`, `ka_desk_says_when_a_running_now_reading_…`):
  - Before the settle: 35 passed and 1 failed, the race above.
  - After the settle: 5 features, 36 scenarios and 603 steps passed, 0 failed.

The card's whole `Test command:` was not run. The close runs it once, after the security step.
