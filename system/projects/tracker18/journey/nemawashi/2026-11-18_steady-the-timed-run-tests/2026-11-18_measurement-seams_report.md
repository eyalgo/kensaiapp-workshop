# 宿場 Shukuba refine — `2026-11-18_measurement-seams`

*Unit `2026-11-18_measurement-seams`, sealed Tobiishi, reviewed 2026-11-19.
Station `2026-11-18_measurement-seams` (root). Seed `2026-11-18_steady-the-timed-run-tests`.*

The key was named by the caller. It matches the sealed change the project's PM context names.

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | close the reached station | Scrum Master | `<CORE>/launchers/skill/launcher.sh shukuba-retire tracker18 2026-11-18_measurement-seams` | — | Considered row 1 |
| 2 | walk the next change | owner | `<CORE>/launchers/walk/launcher.sh tracker18` | 1 | Considered row 2 |
| 3 | cut a seed | Principal PM | none — answered by `nemawashi-refine` after the seed's retire, which writes new product work onto the product's documents for `seeds-from-product-docs` to cut, and cuts work no document should state through `seeds-from-idea` | — | recommendation 1 |
| 4 | route across projects | Principal PM | none — a `principal-pm:` session, on that recommendation | — | recommendation 2 |

## Read

| Artifact | Where | What it said, in a line |
|---|---|---|
| flow findings | `flow_findings/development-specs.md` | 0 blocking, 2 change-local (CP-451 has no Locked Answer; CP-450's mypy claim was read, not run), 0 skill-general. Both end with the unit. |
| flow findings | `flow_findings/development-design.md` | 0 blocking, 1 change-local (`main()` with no arguments is held only by the operator's run, the CP-442 row). Ends with the unit. |
| flow findings | `flow_findings/development-plan.md` | 0 blocking, 3 change-local. Line 8: `main`'s defaults depart from the packet with no TL note (became the deferred entry below). Line 9: the plan's "owed outside: none" dropped the design's QC-40 browser-build item owed by 2026-12-11 (became recommendation 1). Line 10: no recorded baseline for two Task 2 checks; ends with the unit. |
| flow findings | `flow_findings/development-implementation.md` | 0 blocking, 3 change-local (the JavaScript packet answered in one line; no single wiring rule shown red alone; "the action's own site" pinned only as 16 distinct objects). All end with the unit; none names unowned work. |
| code-integrity report | `code-integrity-report.md` | `Integrity: pass`. Added one assertion (16 distinct sites), changed no code. Calls made 2 hands `main`'s defaults on to this refine. Surfaced no candidate seed. |
| security report | `security-report.md` | `Security: clean`. § Left for the PM: none. Its note that the NFDR names no advisory exception record is marked "not as an item"; see Considered row 7. |
| developer's closing commit | `d2d0797` | Divergences: the Summary input is `summary_open`, not `project_summary` (a standing guard refuses the bare oracle name); `contextlib.ExitStack` for the no-directory branch; `main`'s defaults handed on. Its "most likely to bite": the two new whole-run tests add about 30 s each. |
| deferred decisions | `deferred_decisions.md` (lines 7–12) | One entry: `main`'s 16 defaults depart from `conventions.md:141-142`. Owner none. It gets one now: recommendation 2. |
| the closing commit's `Deferred:` lines | `d2d0797` | absent — no line of the body begins `Deferred:`, and the integrity report says the same. |
| corrections owed | `tl_instruction.md` § Corrections owed while there | "Owed outside this change's reach: none." No companion item comes from it. |
| work handed on | `change_spec.md` § Out of Scope (lines 147–160) | The two timing tests go to the station `timing-under-load`, which the seed's item 2 already carries. Every other line only fences work out. |

The carry unit's deferred entry *The timed-run test's patched measurements* (`tracker18 · tobiishi · 2026-11-18_carry-tracker17-code`, its `deferred_decisions.md` line 45) is answered by this unit: the grep for the four patches prints nothing (Considered row 1). That entry is in `trail/` and stays as written.

## Upstream

`git log --since=2026-11-18T20:10:48+01:00 --name-status -- products/tracker18/docs/` (the seed's first commit is that date): NFDR version 8 (`5010f6e`) and version 9 (`52f774e`), the architecture companion answered and moved to `docs/trail/architecture/cycle-5.md` and `cycle-6.md`, and self-answer reports 10 to 12. All of it is about the fresh-clone test. This seed's sources are the carry unit's records and the testing packet, not the NFDR. The seed `tracker18 · nemawashi · 2026-11-18_fresh-clone-test-builds-its-own-repository` was first committed at 2026-11-18T22:31:45 (`5988945`), after version 9 (22:25:29), so it was cut against the current NFDR.

`find products/tracker18/docs -name '*_open_issues.md'` prints nothing, so there is no live companion.

## Held

None. The definition chain's state file reads `ended: settled`, `pending: null`, so no chain is in flight. The one walk in flight is this refine's own (`chain-walk-tracker18-state.json`, `pending.refine`). No change unit is open at `journey/tobiishi/`'s root.

## Moves

None — no move was owed; see below.

## Considered, not moved

| Seed, station or document | Why it stays | Source |
|---|---|---|
| `tracker18 · shukuba · 2026-11-18_measurement-seams` | Its reached-when holds on all four points, so the close is owed to the Scrum Master. It is not closed here. | Throwaway clone at `c4ca934`, from `products/tracker18`: (1) the grep printed nothing, exit 1. (2) `main` has 16 keyword-only measurement parameters, `project_creates` to `project_delete`, `tests/timed_run.py` `def main(`. The four tests hand fakes in, as the integrity report confirms. (3) `python3 tests/timed_run.py` exit 0, 106 lines, 0 reading `over` or `refused`. (4) `uv run --locked pytest tests/` exit 0, "3473 passed, 2 skipped in 432.73s", 1-minute load 3.99 before and 8.20 after. |
| `tracker18 · nemawashi · 2026-11-18_steady-the-timed-run-tests` (line 22), station `timing-under-load` | Shape 6 passes: it is the next station to walk once item 1 closes, and everything its bar requires exists now or is its own work. `main`'s reshaped entry, which it builds on, now exists. `os.getloadavg()` and the suite exist. Moving the two tests to a gate of their own, or keeping them in the suite, is the station's own call. The defining clause is the NFDR § 5 opening and the QC-48 row, where the timed run is `python3 tests/timed_run.py`, gated at `development-implementation`. The two pytest timing tests sit under the suite's `pytest tests/`. No refine has re-aimed this bar, so no owner's-act row is owed. | `products/tracker18/docs/nfdr.md:394-397`, `:645`; this run's suite, the row above |
| The developer's "most likely to bite" (two new whole-run tests add about 30 s each) | It names a longer suite, not a failure. The timing-under-load bar already asks for three loaded runs in a row to pass, so a longer suite under load is tested there. | `d2d0797`, Developer Review Notes, "Honest handoff" |
| `products/tracker18/docs/` (the Summary input is named `summary_open`) | It differs from the design's and the plan's `project_summary`. Those are the unit's own records, and no product document names the input. | `code-integrity-report.md` § Calls made, call 1; `grep -rn "project_summary\|summary_open" products/tracker18/docs` printed nothing |
| The flow findings marked change-local (specs lines 11–12, design line 8, plan line 10, implementation lines 8–10) | Each is about how this unit's steps recorded their work. None names work that now has no owner, and none is a failure in the product as it stands. | the flow findings files named in § Read |
| `products/tracker18/docs/nfdr.md`, QC-40's browser build | The design's dated item is work: move the `.behave/` Playwright pin, or record a dated exception. It is not something a document fails to say. QC-40 already states the window and the exception path. So it is recommendation 1, not a companion item. | `change_design.md` lines 285–296; `products/tracker18/.behave/pyproject.toml:8` (`"playwright==1.65.1",`); `products/tracker18/docs/nfdr.md:304-330` |
| `products/tracker18/docs/nfdr.md`, no *Advisory exception record* line | The security report raises this only as background, and the form does not occur: the product has no exception record, and no advisory has needed one. | `security-report.md` § Exceptions and upkeep rows; `find products/tracker18 -iname '*exception*' -not -path '*/.venv/*' -not -path '*/node_modules/*'` printed nothing |
| Every seed in `unpicked/` | None takes its source from this unit's records, and none was cut against a document that moved after it (see § Upstream). None carries the QC-40 pin: `grep -n "playwright\|QC-40"` finds only `.behave/` in `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline` (line 48), about Behave scenarios. | `grep -ln "playwright\|\.behave\|QC-40"` over every seed file in this project's `unpicked/` |
| `shukuba/parked/` | Empty, so there is nothing to amend. | `ls` of this project's `shukuba/parked/`, which printed nothing |

## Absent

- The closing commit's `Deferred:` lines: the developer's closing commit `d2d0797` has none.
- A halt report: a sealed unit has none.
- A live `*_open_issues.md` under `products/tracker18/docs/`: there is none.
