# 宿場 Shukuba refine — `2026-11-21_timed-run-out-of-the-suite`

*Unit `2026-11-21_timed-run-out-of-the-suite`, sealed Tobiishi, reviewed 2026-11-21. The caller named the
key. `CONTEXT_PM.md` names the same key, with status `Sealed`. Station `2026-11-21_timed-run-out-of-the-suite` (root).
Seed `2026-11-17_run-the-suite-in-four-browsers-offline`. This review replaces the one written while the
unit was halted. That earlier review stays in git.*

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | close the reached station | Scrum Master | `<CORE>/launchers/skill/launcher.sh shukuba-retire tracker18 2026-11-21_timed-run-out-of-the-suite` | — | Considered row 1 |
| 2 | sweep the product's companions | owner | `<CORE>/launchers/product-docs/launcher.sh tracker18` | — | Moves row 1, the companion item raised |
| 3 | the owner's act | owner | none — is `browser-harness` done as its bar now reads, after two refines re-aimed it? | 1 | Considered row 2 |

Row 3 does not wait on the sweep. The item the sweep folds is QC-48's wording, and `browser-harness`'s
bar does not read QC-48.

## Read

| Artifact | Where | What it said, in a line |
|---|---|---|
| flow findings | `flow_findings/development-specs.md`, `development-design.md`, `development-plan.md`, `development-implementation.md` | 0 blocking, 0 skill-general. 8 + 2 + 3 + 3 change-local, each about that step's own record: uncounted cases, planted cases not written for an assignment, a `*` argument and the syntax forms, evidence that rests on reading rather than running, a missing Task 6 dependency edge. None names work that is left with no owner. The specs and design findings that QC-48's reason was stale, and that its count disagreed (17 or 18), are moot. NFDR version 22 gives no count (Considered row 4) |
| code-integrity report | `code-integrity-report.md` | `Integrity: pass`. One gap was fixed in place: a fixture that overrides one above it and requests it now binds the way pytest binds it. Three tests were added and one helper was made stronger. The card's command exited 0 (3615 passed, 2 skipped). It notes the two QC-48 corrections as the NFDR seat's |
| security report | `security-report.md` | `Security: clean`. § *Left for the PM*: none. § *Why the run stopped*: none |
| developer's closing commit | `99b866a8` | the six tasks landed and the diff is the three test files. `python3 tests/timed_run.py` exited 0 under a load average of about 40. That settles the two exit-1 runs of the earlier closing commit `6d8a1f5a` |
| deferred decisions | absent — the sealed folder holds no `deferred_decisions.md` | none |
| the closing commit's `Deferred:` lines | `99b866a8` — none. `git show -s --format=%B 99b866a8 \| grep -E '^(Deferred\|Failing):'` prints nothing | none to route |
| corrections owed | `tl_instruction.md` § *Corrections owed while there*. `change_design.md` has no `**Needs a plan:**` line, so the plan is the source | line 1: QC-48's "The walk is written with the change … whose four tests at lines 90, 221, 502 and 803 run it today" is now false on `main`, and `nfdr.md` (lines 504–506) still says it. This became a companion item (Moves row 1). Line 2: "because each defaults to `time.perf_counter`" is already corrected at NFDR version 22 (`66f19004`, from `main`; inside the unit's range only the merge `128b24fc` touches `nfdr.md`). No item (Considered row 4) |
| work handed on | `change_spec.md` § *Out of Scope* | the browser legs, the images' start and the card's e2e run (`browser-harness`), the carried e2e tests (`carried-e2e-through-browsers`) and the README text (`setup-text`) are each on a station line of the seed already. QC-80's load test is placed by NFDR QC-80 in the change that writes it, which is the design seeds' (the seed's *Out* line). A timer name built at run time, what a handed-in timer is, and edits to other tests are fences that hand nothing on. The NFDR wording is the document owner's, and Moves row 1 and Considered row 4 carry it |

## Upstream

`git log --since=2026-11-17T22:31:39+01:00 -- products/tracker18/docs/` lists 90 commits, the seed's
first commit being `5a23b85b`. Since the halted-unit review, the NFDR moved to version 22 (`66f19004`).
That version gives QC-48's reason with no count, marks RN-28's bullet corrected, and closes the
architecture companion. No other document moved. Before this run, no `*_open_issues.md` was live under
`products/tracker18/docs/`. This run opened `architecture_open_issues.md` (Moves row 1).

## Held

None. `system/logs/chain-tracker18-state.json` reads `ended: settled`, `pending: null`, so no chain is
in flight. `journey/tobiishi/` holds only `drop/` and `trail/`, so no unit is open.

## Moves

| Move | On | Why | Source | Commit |
|---|---|---|---|---|
| raise a companion item | `products/tracker18/docs/architecture_open_issues.md` § 3.1, on `nfdr.md` QC-48 | the plan's first correction owed outside its reach. QC-48 still says the walk is to be written and that the four tests run the timed run. The walk is now `tests/architecture/test_harness_timers.py`, and the four calls hand in `_run_readings()` | `products/tracker18/docs/nfdr.md:504-506`; `grep -n 'harness\.main(tmp_path)' products/tracker18/tests/integration/test_timed_run.py` → no output, exit 1; `tl_instruction.md` § *Corrections owed while there*, line 1 | `34dd9f2a` |

## Considered, not moved

| Seed, station or document | Why it stays | Source |
|---|---|---|
| `tracker18 · shukuba · 2026-11-21_timed-run-out-of-the-suite` | reached: all five bars hold on `main` now. The close is the Scrum Master's (Next moves row 1) | in a disposable clone at `3e05b193`: (1) the bare-call grep prints nothing, exit 1; (2) `uv run --locked pytest -q tests/architecture/test_harness_timers.py` → `41 passed`, and with line 90 of `test_timed_run.py` set back to `harness.main(tmp_path)` → `FAILED …::test_no_test_in_the_suite_calls_the_harness_with_no_timer`, `1 failed, 40 passed`; (3) `STAND_IN_DEADLINE_SECONDS = 30` at `tests/integration/test_fresh_clone.py:456`; (4) `python3 tests/timed_run.py` → exit 0, load average 25; (5) the card's **Test command** → exit 0, `3615 passed, 2 skipped in 917.81s`. The clone was removed |
| `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`, `browser-harness` line (line 47) | not moved, and sent to the owner. Once the close lands this is the next station to walk. Two refines have re-aimed its bar: the refine of `2026-11-19_pin-selenium-and-fetch-drivers` rewrote it (seed line 25), and the refine of `2026-11-20_browser-images` added the `# tracker18-image:` name and the `DOCKER_HOST` reading (seed line 27). No earlier report holds an owner's-act row for it. Under shape 6, everything the bar requires is either this station's own work or already landed by `browser-images` (the image definitions and `images/build.sh`). Nothing upstream that it reads moved | `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline` (lines 25, 27, 47); the `## Next moves` of the three earlier reports beside the seed, none an owner's act |
| recommendation 1 of the halted-unit review (bring `main` back to green) | no longer owed. `364e3f92` changed the README's Shell line so that it names neither a browser nor the end-to-end tests, and the card's command is green on `main` (row 1) | `git log --oneline f3ffde5d..HEAD -- products/tracker18/README.md` → `364e3f92`; row 1's run (5) |
| `nfdr.md` QC-48, the plan's second correction owed | already said. Version 22 reads "some of those functions default `timer` … and the rest take it with no default", and no commit of the unit's own changed `nfdr.md` | `products/tracker18/docs/nfdr.md:500-503`; `git log 3e05b193^1..3e05b193^2 -- products/tracker18/docs/nfdr.md` → only the merge from `main`, `128b24fc` |
| `nfdr.md` RN-28, the "owed now" on raising the stand-in deadline | no item. It is a dated review note, kept as history. The constant now reads 30 | `products/tracker18/docs/nfdr.md:1452-1460` |
| `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`, `carried-e2e-through-browsers`, `network-off-run`, `setup-text` | sources unchanged. NFDR version 22 moved only QC-48's reason and RN-28, which none of these lines reads | `66f19004` |
| the five seeds in `unpicked/` | not touched. Each is a design seed after this one, and no document they cite moved under them | `ls system/projects/tracker18/journey/nemawashi/unpicked` |
| re-run the card | no row. The merge added `tests/architecture/test_harness_timers.py`, and the card's `pytest products/tracker18/tests/` covers that folder | `git diff --name-only --diff-filter=A 3e05b193^1 3e05b193 -- products/tracker18`; `system/projects/tracker18/project.md` **Test command** |

## Absent

`deferred_decisions.md`: the unit wrote none. The closing commit has no `Deferred:` line. The design has no
`**Needs a plan:**` line, so the plan's corrections were read instead.
