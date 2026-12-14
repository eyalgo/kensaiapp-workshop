# Code integrity report — 2026-12-10_mark-every-change-of-state-live

Integrity: pass

**Mode:** workflow, ka-desk.
**Reviewed revision:** `e79248ad8957a7455449a09ad64c04067e14c0ff`, including the developer's
newest closing marker `42fc7c40030da805553c03e8996df6ad4b3bfce6`.
The intent is the amended Tasks 1–13, including independent mark lifetimes and successful reopening.

## The deferrals

None. The newest closing marker above carries no `Deferred:` line, checked with
`git log -1 main..2026-12-10_mark-every-change-of-state-live --grep='2026-12-10_mark-every-change-of-state-live — implementation complete' --format=%B`.
All thirteen tasks remain in scope.

## What was reviewed

The production changes and their focused tests under `products/ka-desk/`, read against the
branch diff from `main`:

- Core domain: `age.rs`, `change_marks.rs` and its `snapshot`, `compare` and `place`
  children; `project_screen.rs` and its `running`, `stands` and `changed` children;
  `view.rs`, `view/project.rs`, `screen.rs`, `screen/project.rs`, `session.rs`,
  `desk.rs`, `words.rs` and `domain.rs`.
- Web: `view/change-mark.ts`, `view/project-view.ts`, `view/header.ts`,
  `view/list-layer.ts`, the bridge types and exports, and `style.css`.
- Tests: ledger, age, Desk publication, project-screen grouping and wording, wire serialization;
  browser marks, list reopening, project view, motion, text-only rendering, reflow and contrast;
  web architecture and the two live-update timing cases.

## The intent it was checked against

The change is `ka-desk · tobiishi · 2026-12-10_mark-every-change-of-state-live`.

- Its `tl_instruction.md`, Tasks 1–13, is the primary intent. Tasks 10–13 cover independent
  lifetimes, publication and reopening, the required opening serial, and DOM/motion continuity.
- Its `change_spec.md`, CP-502–CP-525 and Examples, and `change_design.md`, contracts and
  independent lifetimes, supply the behavioural boundaries.
- Its `change_text.md` supplies the exact mark and return words, checked against
  `products/ka-desk/crates/ka-desk-core/src/domain/words.rs`.
- Product context: `products/ka-desk/docs/fdr.md` rules on focus, motion and readability;
  `docs/SDD.md` § 3 for ownership; `docs/nfdr.md` § 1.2 and RN-31/RN-33 for imports and
  the explicitly separated architecture-test work.

## The tests added or fixed

Four tests added; no existing assertion weakened or corrected.

| Test | Intent and the observation it adds |
|---|---|
| `a_changed_parent_and_its_changed_child_each_carry_their_own_mark` in `crates/ka-desk-core/src/domain/change_marks/tests/running_now.rs` | Task 2's paired-parent comparison and CP-503/CP-518: changing an existing parent's words does not suppress its changed child's own mark; each has a distinct key, and neither is a removal. |
| `recovery_keeps_the_removal_and_station_marks_at_their_independent_ages` in `crates/ka-desk-core/src/domain/change_marks/tests/header_and_ends.rs` | Task 10 and CP-508/CP-509: server loss hides both a removal line and an independently dated station mark without erasing their memory; recovery retains their original keys and their different ages. |
| `with_reduced_motion_a_new_header_mark_shows_its_words_without_animation` in `web/tests/ui/change-marks.test.ts` | CP-513/CP-519: a newly given header mark remains readable under reduced motion, with no animation. |
| `an_age_update_during_the_header_rise_keeps_its_original_animation` in the same file | CP-507/CP-512/CP-519: updating the age during a rise retains the same element, animation and current time; it does not restart or cancel the rise. |

The Rust cases are layer 1, supplying values and explicit times. The web cases are layer 4,
using the existing checked bridge mock and real Chromium renderer/motion integration; their animation
assertions control time directly rather than waiting for elapsed wall time.

## The finding

No production defect found in this review. All four added tests passed against the reviewed
production code; the focused results below contain no failure. This run changes three test files
and this report, with no production-code edit and no red state.

The coverage additions distinguish simultaneous parent/child updates, independently aged recovery,
and header motion edge cases that were not directly asserted by the existing cases.

The reviewed implementation also holds these boundaries:

- The core compares answer-derived lines, and the renderer compares only core-issued mark keys
  (`change_marks/compare.rs`, `web/src/view/project-view.ts`).
- Desk stores the returned ledger with the published view, while a non-project screen retains
  it (`domain/desk.rs`, `domain/screen.rs`; focused Desk tests).
- List dismissal follows successful opening identity, including a same-project reopen, rather
  than an acknowledgement alone (`web/src/view/list-layer.ts`; focused list-layer tests).
- `web/src/logger.ts` contains no imports, satisfying the review check CP-520 names for QC-48.
- No new core import cycle is introduced: the ledger's children depend on snapshot/view/words/age
  values and do not import the ledger root or its screen/session/Desk callers. The three
  project-screen parent/child cycles and the separate Rust architecture-test work are explicitly
  accounted for by `docs/nfdr.md` RN-31 and the plan's TL Review Notes; this review claims no
  whole-core cycle-test result.
- The reviewed code constructs no external collaborator inside the unit under test. Core tests
  supply mocked ports or pure values; the renderer receives its bridge and motion services.
  Browser and end-to-end checks remain explicitly separate from unit tests.

## Calls made

None in this run.

The prior integrity call remains recorded by `df47451f1375b3706dc45713e52b91846b23b603`:
optional bridge mark fields are `readonly`, following the TypeScript packet instead of the
mutable type sketch. The Tech Lead owns the plan and the Architect the sketch; reversing that
call would remove those modifiers without changing runtime behaviour. This run retains them.

## Placement

Walked against `products/ka-desk/docs/SDD.md` § 3:

| Logic | Owning part | Location and result |
|---|---|---|
| Compare answers, retain independent mark stamps, draw marks/removals, express ages | project-view | Core domain ledger and age modules; already there |
| Identify answer groups and render marked view records | project-view | Core project-screen and screen modules; already there |
| Retain the ledger and successful opening identity across session operations | instance-session | Core session and Desk wiring; already there |
| Publish the view and ledger atomically | Core session service; SDD § 3 names no separate part for Desk | Existing Desk update path; no new part introduced |
| Carry mark fields and successful opening serial across the bridge | surface-bridge | Web bridge types; already there |
| Keyed DOM marks, previous-view mark keys, header and list continuity | view-renderer | Web view modules; already there |
| Perform a rise with pause/reduced-motion handling | motion-controller | Existing injected motion service; unchanged |

No misplaced logic; no placement commit.

## Split

None. The branch size guard passed both before the added tests and afterward (exit 0, no
findings), applying the Rust and TypeScript production/test budgets of 400/800 counted lines.
The moved-tests guard also exited 0 with no findings. No split or test move was required.

Commands, using the resolved core and change worktree:

- `<CORE>/tools/locked_python.sh <CORE>/tools/kensai/entrypoints/check_size_guard.py --branch 2026-12-10_mark-every-change-of-state-live --repo <worktree>`
- `<CORE>/tools/locked_python.sh <CORE>/tools/kensai/entrypoints/check_moved_tests.py --branch 2026-12-10_mark-every-change-of-state-live --repo <worktree>`

## The language resolution

Rust and TypeScript resolve at step 1 from the project card's `Languages:` declaration.
For each packet, the reviewed concerns are `toolchain.md`, `layout.md`, `quality_gates.md`,
`conventions.md`, `errors_logging.md`, `testing.md` and `environment.md`, routed by the
language's `README.md`. The shared bar also includes `arch_defaults.md`,
`testing_doctrine.md` and `languages/developer_standards.md`.

Applied checks include explicit dependencies, pure core tests and checked port doubles,
child test-file layout, readonly mark fields, exact shared words, public Rust examples,
and the file budgets. No new code-level packet departure was found.

**Verification environment limitation:** these focused checks ran directly on the host. They
are not evidence of the packets' prescribed container/guest gates or CI alignment. No whole-suite
environment was selected or claimed by this review.

## How the tests were run

Commands below ran from `products/ka-desk/` in the change worktree, using the card's runners.
The counted results are this run's captured observations, not the developer's closing evidence.

| Command | Actual result |
|---|---|
| `cargo test --locked -p ka-desk-core --lib -- domain::age domain::change_marks domain::project_screen domain::desk domain::screen domain::session domain::view` | 285 passed; 0 failed; 85 filtered out |
| `pnpm --dir web exec vitest run tests/ui/change-marks.test.ts tests/ui/list-layer.test.ts tests/ui/project-view.test.ts tests/ui/motion.test.ts tests/ui/text-only.test.ts tests/ui/reflow-and-contrast.test.ts tests/architecture` | 9 files passed; 117 tests passed |
| `pnpm --dir web exec playwright test tests/e2e/project.spec.ts --grep a_change_on_disk` | 2 passed; both committed input sizes, with the mark and preserved field/focus assertions |
| `cargo fmt --all --check` | Exit 0 |
| `cargo clippy --locked -p ka-desk-core --all-targets -- -D warnings` | Exit 0 |
| `pnpm --dir web exec tsc --noEmit` | Exit 0 |
| `pnpm --dir web exec oxlint --type-aware --deny-warnings` | Exit 0 |
| `pnpm --dir web exec oxfmt --check` | Exit 0; all matched files use the correct format |

The first focused test outputs were unavailable after session compaction; the same commands were
run again with captured output for the results above. No production edit intervened and no known
failing result was discarded.

The card's whole `Test command:`, QA's Behave scenarios, code-quality measurement and owner-observed
real-Mac acceptance were not run by this review; these results make no claim for them.
