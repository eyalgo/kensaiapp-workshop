# 宿場 Shukuba refine — `2026-11-21_timed-run-out-of-the-suite`

*Unit `2026-11-21_timed-run-out-of-the-suite`, halted Tobiishi, reviewed 2026-11-21. The key was named by
the caller, and is also the one `CONTEXT_PM.md` names (status `Open`, the walk state `ended: halted`,
reason "stopped at implementation: red-suite"). Station `2026-11-21_timed-run-out-of-the-suite` (root).
Seed `2026-11-17_run-the-suite-in-four-browsers-offline`.*

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | sweep the product's companions | owner | `<CORE>/launchers/product-docs/launcher.sh tracker18` | — | Moves row 1, the companion item raised |
| 2 | cut a seed | Principal PM | none — answered by `nemawashi-refine` after the seed's retire, which writes new product work onto the product's documents for `seeds-from-product-docs` to cut, and cuts work no document should state through `seeds-from-idea` | — | recommendation 1 |
| 3 | walk the next change | owner | `<CORE>/launchers/walk/launcher.sh tracker18` | 1, 2 | Considered row 1 |

## Read

| Artifact | Where | What it said, in a line |
|---|---|---|
| flow findings | absent — the unit halted at `development-implementation`, before any audit ran (`git ls-tree` of branch `2026-11-21_timed-run-out-of-the-suite` lists no `flow_findings/`) | none |
| code-integrity report | absent — the walk stopped before `development-code-integrity` (walk state `history` ends "launched repair") | none |
| security report | absent — the walk stopped before `development-security` | none |
| the halt report | absent — none of the four places `DiskReader.halt_report` looks holds `halt_report.md` (branch folder, branch trail folder, main folder, `tobiishi/` root; and the instance root) | the walk state's `ended_reason` stands in for it: "stopped at implementation: red-suite"; the dependency-repair run it launched found `main`'s dependency audit clean and changed nothing |
| developer's closing commit | `6d8a1f5a` | six tasks landed, the diff is exactly the walk module and the two test files, harness and card unedited; suite red with two failures it names as not this change's: `test_the_readme_holds_only_what_exists_now` and `test_the_readme_says_nothing_of_drivers_end_to_end_tests_themes_or_the_pause` in `tests/integration/test_start.py`, both failing the same way at the merge base; the by-hand `python3 tests/timed_run.py` exited 1 twice under a load average of 26 to 30 after an earlier exit 0, harness and tracker unchanged |
| deferred decisions | absent — no `deferred_decisions.md` on the branch | none |
| the closing commit's `Deferred:` lines | `6d8a1f5a` — none; its two `Failing:` lines are under "no task" and are not `Deferred:` lines | none to route; the two failures are read as a shape 4 finding (Considered row 1, recommendation 1) |
| corrections owed | branch `tl_instruction.md` § *Corrections owed while there* | line 1, that QC-48's "The walk is written with the change that takes the measurement out…" goes false **when this change lands**: not false yet, since the halted unit landed nothing on `main` (Considered row 3); line 2, that "because each defaults to `time.perf_counter`" is false at the base: measured true in this run with a different count, five of seventeen, and raised as a companion item (Moves row 1) |
| work handed on | branch `change_spec.md` § *Out of Scope* | the browser legs, the carried e2e tests, the README text and the card's e2e run: each already on a station line of the seed (`browser-harness`, `carried-e2e-through-browsers`, `setup-text`); QC-80's load test: placed by NFDR QC-80 in the change that writes it, which the design seeds own (seed's *Out* line); a timer built at run time and what a handed-in timer is: fenced, held by review at `development-design`, nothing handed on; the wording of QC-48 and RN-28: handed to the document owner, carried by Moves row 1 |

## Upstream

`git log --since=2026-11-17T22:31:39+01:00 -- products/tracker18/docs/` gives 86 commits. Outside
`docs/trail/`, they touch the NFDR (18), the architecture companion, the SDD and its companion, the
FDR and its companion, ADR-0005, ADR-0008, the ADR index, and the PRD, SRS and UXD once or twice each.
Every one of those documents now reads **Settled**: SDD version 7, FDR version 5, SRS version 4, UXD
version 3, and NFDR version 21. Since the last refine of this seed, two things moved: SDD version 7
places `images/` and adds Shell to the card's languages, and NFDR version 21 places `images/` under
QC-1 (`95768ee7`). Neither changes a station on this route. Before this run, no `*_open_issues.md` was
live under `products/tracker18/docs/` (`ls products/tracker18/docs/*open_issues*` → no match). This
run opened one: `architecture_open_issues.md` (Moves row 1).

## Held

None. `system/logs/chain-tracker18-state.json` shows `ended: settled` and `pending: null`, so no chain
is in flight. The only open unit is the one under review, and it holds neither its station nor its
seed.

## Moves

| Move | On | Why | Source | Commit |
|---|---|---|---|---|
| raise a companion item | `products/tracker18/docs/architecture_open_issues.md` § 3.1, on `nfdr.md` QC-48 | the plan's second correction owed outside its reach: QC-48 gives as its reason that every harness function defaults its timer, which is false. The plan's count was 5 of 18, and this run measured 5 of 17 | `products/tracker18/docs/nfdr.md:500-503`; an `ast` walk of `products/tracker18/tests/timed_run.py` for `main`/`measure_*`/`timed_*` → 17 functions, `timer` defaults to `time.perf_counter` at lines 582, 643, 807, 814 and 1821, and is required in the other 12; branch `tl_instruction.md` § *Corrections owed while there* | `39e847ba` |

## Considered, not moved

| Seed, station or document | Why it stays | Source |
|---|---|---|
| `tracker18 · shukuba · 2026-11-21_timed-run-out-of-the-suite` | Shape 6 on bar 5, "The project card's **Test command** exits 0". The defining clause is the card's whole command. It cannot pass where it stands, because `main` is red on two README tests, and neither this station nor any station before it lands their fix. The cause is `f3ffde5d`, a product-card commit that added the README's Shell line ("…the two browser images the end-to-end tests run Chrome and Firefox in"). Two FR-4 tests forbid the words "Chrome" and "end-to-end". The commit just before it passes both. This is not reordered here. The halted unit's spec fences off the README, so a station amendment would not reach the resumed unit. The README line was written outside the route. The fix is small and belongs on `main` before the walk resumes (recommendation 1). Bars 1 to 3 are the unit's own work and are on its branch. Bar 4 is the owner's machine under load (next row) | a disposable clone at `07ee548a`: `uv run --locked pytest tests/integration/test_start.py -k "readme_holds_only_what_exists_now or readme_says_nothing_of_drivers"` → `2 failed, 99 deselected`, `AssertionError: Chrome`, `AssertionError: end-to-end`; the same at `f3ffde5d^` → `2 passed, 99 deselected`; `git show f3ffde5d -- products/tracker18/README.md`; `system/projects/tracker18/project.md` **Test command** |
| the halted unit `tracker18 · tobiishi · 2026-11-21_timed-run-out-of-the-suite` | not dropped: none of move 6's four cases holds. The product still owes the work, QC-48 and RN-28 still ask for it, the four bare calls exist on `main`, and the spec did not halt `multiple-changes`. It halted on a red suite it did not cause, and a halt that needs only a fix and a re-run is not a drop | closing commit `6d8a1f5a` body; `grep -n 'harness\.main(tmp_path)' products/tracker18/tests/integration/test_timed_run.py` on `main` → lines 90, 221, 502, 803; walk state `ended_reason` |
| `tracker18 · shukuba · 2026-11-21_timed-run-out-of-the-suite`, bar 4 | not moved: the by-hand timed run exited 0 before the pause and exited 1 twice under a load average of 26 to 30, with the harness and the tracker unchanged. QC-48 runs it on the owner's machine, and a loaded machine neither meets nor breaks it (spec CP-521). That calls for a re-run on a quiet machine, not a route change | closing commit `6d8a1f5a`, Developer Review Notes, Task 6 lane (c); `nfdr.md:497-499` |
| `nfdr.md` QC-48, the plan's first correction owed | no item: the sentence "The walk is written with the change that takes the measurement out of `tests/integration/test_timed_run.py`…" goes false only when the unit lands, and nothing has landed on `main` | branch `tl_instruction.md` § *Corrections owed while there*, line 1; `git log main..2026-11-21_timed-run-out-of-the-suite` → 17 commits, none on `main` |
| `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`, `setup-text` line | not amended: it already carries narrowing `test_start.py`'s README check to its themes-and-pause half, and the README text it names. The red on `main` is a line written outside the route, ahead of that station. Moving `setup-text`'s work forward would bring the whole README rewrite ahead of the browser legs it describes | `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline` (line 50) |
| `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`, `browser-harness` and later lines | sources unchanged since the last refine. SDD version 7 and NFDR version 21 only place `images/`, which no later station's bar reads. No re-aim of the open station has been made by any refine, so no owner's-act row is owed | `95768ee7`, `22ab98a3`; the open station has no dated refine amendments, and the seed has no move-1 divergence line for it beyond the line that added it |
| the five seeds in `unpicked/` | not touched: each is a design seed after this one, and no document they cite moved under them in this run | `ls system/projects/tracker18/journey/nemawashi/unpicked` |
| re-run the card | no row: a halted unit landed no test file on `main` | `git log main..2026-11-21_timed-run-out-of-the-suite` holds every commit of the unit |

## Absent

Flow findings, the code-integrity report, the security report, `deferred_decisions.md` and
`halt_report.md`: the unit halted at `development-implementation`, before any step that writes them.
The closing commit carries no `Deferred:` line.
