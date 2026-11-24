# 宿場 Shukuba refine — `2026-11-23_webkit-start-press-and-date-field`

*Unit `2026-11-23_webkit-start-press-and-date-field`, halted Tobiishi, reviewed 2026-11-24. Key named by the caller.
Station `2026-11-22_carried-e2e-through-browsers` (root). Seed `2026-11-17_run-the-suite-in-four-browsers-offline`.*

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | the owner's act | owner | none — the walk refuses this unit at its red closing marker (`stopped at implementation: red-suite`), so have its developer step run again by hand in the unit's worktree: empty the date field in a way WebKit's form accepts, so `test_browser_edit_controls_and_keyboard_focus[webkit]` passes, and bring the 18 added lines past 100 columns within them; then resume with `<CORE>/launchers/build-idea/launcher.sh tracker18` | — | Moves row 1; Considered rows 1, 2 and 9 |

## Read

| Artifact | Where | What it said, in a line |
|---|---|---|
| flow findings | absent — no `flow_findings/` on branch `2026-11-23_webkit-start-press-and-date-field`; the walk halted at implementation, before the audit | — |
| code-integrity report | absent — the walk halted before `code-integrity` | — |
| security report | absent — the walk halted before `security` | — |
| the halt report | absent — none in the four places the engine looks (the change folder on the branch, its `trail/` form, the change folder on `main`, `journey/tobiishi/` and the instance root); the halt is the engine's own, `system/logs/chain-walk-tracker18-state.json` `ended_reason`: `stopped at implementation: red-suite`, after one `dependency-repair` that left no report | — |
| developer's closing commit | `92e69c30` | `Suite: red`, 16 `Failing: … [webkit] — no task` lines, the e2e layer at 34 passed and 16 errors, every one `StartPressMissed` after 5 launches. Divergences: 18 added lines past 100 columns (conventions.md:17), left for the integrity step; `tests/e2e/starting.py` carries no `__version__`, like its twenty siblings; task 3 (the WebKit date-field fill) unproven, because the press never reached the field, and the developer's own probe found the emptied field left `form.checkValidity()` false; task 12's red commit miscounts its failing cases |
| deferred decisions | absent — no `deferred_decisions.md` on the branch | — |
| the closing commit's `Deferred:` lines | `92e69c30` | one line, `Deferred: none`. No task was deferred, so nothing is routed |
| corrections owed | `tl_instruction.md` § Corrections owed while there (`change_design.md` reads `**Needs a plan:** yes`), off the branch | `tests/conftest.py:34`'s count of walks rode Task 5 (`8c162797`). Owed outside this change's reach: none |
| work handed on | `change_spec.md` § Out of Scope, off the branch | the page-requests test and network-off run → `network-off-run`, and the README → `setup-text`, both on the route. QC-11's entry points → already recommendation 1 of the refine of `tracker18 · tobiishi · 2026-11-23_carried-e2e-through-browsers`, not raised again. The `playwright` pin move → the change that measures a release that delivers the press, a condition with no occurrence now (Considered row 6). ADR-0009's *Dependence* and *Binds* → the record that supersedes it, as NFDR QC-89 and § 9 state. The lines' words → CONTENT, which the content step followed. The count on the failure line of a leg that fails before any launch → NFDR v28 now settles it (Considered row 5). The design's choices, tracker17's other e2e files and the surface's tests → fences |

## Upstream

Seed first committed 2026-11-17T22:31:39+01:00 (`5a23b85b`). Since the last refine, `git log
--since=2026-11-23T00:00 -- products/tracker18/docs/` adds CONTENT version 4 (`f944b68a`), SDD
version 9 (`9361bc6a`), NFDR version 27 (`031caa2a`), CONTENT version 5 (`5ae6af6c`) and NFDR version
28 (`b15d24d7`). Every one lands before the unit's spec (`de86a13e`, 2026-11-24T02:33), and the unit's
branch point is `db0587f9`, `main`'s tip, so the unit was specified and built against all of them.
Nothing moved under it. Live `*_open_issues.md`: none (`find products/tracker18/docs -name
'*_open_issues.md'`, outside `trail/`, printed nothing).

## Held

None. `system/logs/chain-tracker18-state.json` reads `ended: settled`, `pending: null`, so no chain is
in flight. The one open unit is the halted unit under review, which holds neither its station nor its
seed.

## Moves

| Move | On | Why | Source | Commit |
|---|---|---|---|---|
| modify a station | `tracker18 · shukuba · 2026-11-22_carried-e2e-through-browsers` (line 7, line 30) | *What it is* named the architecture companion § 3.1 as open. It was folded into NFDR version 27 and its file removed, and the next companion numbers its items afresh. It also did not say that the third unit halted with the start press passing and the date field still red, or that the unit's setter script does not repair the field. Both now stand there. The bars are unchanged, so this is not a re-aim | `products/tracker18/docs/trail/architecture/cycle-23.md` § 3.1; `031caa2a`; measured in a disposable clone at `92e69c30`: `uv run --locked pytest tests/e2e -k webkit`, run twice, `1 failed, 15 passed` each time, `WebKit release: 27.2 (playwright 1.65.2), 1 launch`, the failure `test_tasks.py:155`, `WaitedPastBound` after 15 seconds for "a new page to replace this one and load completely"; the same test at `db0587f9`, `1 failed`, same line; a WebKit probe on a two-field form: after `fill("")` or the unit's `FILL_SCRIPT` on the date field, `validity.valid` true, `badInput` false, and `form.checkValidity()` false with the date input matching `:invalid`; a date field served empty, `form.checkValidity()` true | `f3879972` |

## Considered, not moved

| Seed, station or document | Why it stays | Source |
|---|---|---|
| `tracker18 · shukuba · 2026-11-22_carried-e2e-through-browsers` (open), close | Not reached, so no close is owed. Bar 4 needs every carried test PASSED under `webkit`, and one is red on every run; bar 5, the card's Test command, follows it. Shape 6: what bar 4 requires is the date-field fill, which is this station's own work in its open unit, and the start press, which QC-82 now defines and the unit built. Nothing a later station lands is needed. Re-aims since the owner was last asked: one, the refine of `tracker18 · tobiishi · 2026-11-22_carried-e2e-through-browsers` (reviewed again), which rewrote bars 2 to 4. This run changed no bar, so the re-aim rule writes no owner's-act row | this run's two `-k webkit` runs (Moves row 1); `tracker18 · shukuba · 2026-11-22_carried-e2e-through-browsers` § Amended; `products/tracker18/docs/nfdr.md:577-600` (QC-82) |
| `tracker18 · tobiishi · 2026-11-23_webkit-start-press-and-date-field`, drop | Not owed. The halt needs a fix, and none of move 6's four conditions holds. The product still has the date field to build, a measured failure. NFDR v27 and v28 and CONTENT v5 settled before the spec, so nothing moved away from it. The form occurs, as the measured failure shows, and the spec did not halt `multiple-changes`. The unit's other work holds: the start press reached the page on 1 launch in this run | Moves row 1's runs; Upstream; `92e69c30` |
| the 16 start failures in `92e69c30` | They did not reproduce. Every `[webkit]` test but one passed on 1 launch in both of this run's runs, at a load average of 4.8, and the caller's interactive session reports the same on the whole e2e layer (49 passed, 1 failed, each leg 1 launch); that layer was not re-run here. While the fault is present, QC-82 makes the leg's failure the correct result, and NFDR § 9 records the dependence. So there is no new work and no document gap. Load is a likely cause, not a measured one | `uptime` at this run's start: `load averages: 4.80 4.34 4.38`; `products/tracker18/docs/nfdr.md:577-600` |
| the 18 added lines past 100 columns | The unit's own work on its branch, not the route's. It goes with the developer re-run in Next moves row 1. Ruff does not select E501 here, so no gate catches them | `git diff -U0 db0587f9 92e69c30 -- products/tracker18`, added lines longer than 100 columns, counted: `18`; `core/doctrine/engineering/languages/python/conventions.md:17` |
| the count on the failure line of a leg that fails before any launch (the spec's Out of Scope) | NFDR v28's QC-82 now says that such a browser made no launch and prints no count, which is what the base's line already does and CP-833 keeps. Nothing is owed | `products/tracker18/docs/nfdr.md:577-600`; `b15d24d7` |
| the `playwright` pin move (the spec's Out of Scope) | Handed to the change that measures a release delivering the press. No later release exists, and the pinned one delivered the press in this run, so there is no occurrence to carry | NFDR § 9, as quoted in the spec; this run's `1 launch` lines |
| `tests/e2e/starting.py` carries no `__version__` | A house-doctrine call on harness modules, already read in the previous refine (integrity Call 3), with no product document wrong | `92e69c30` language block, conventions.md:163 |
| `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`, `network-off-run` and `setup-text`; the five seeds in `unpicked/` | Unchanged. Nothing this unit left, and nothing upstream, bears on their lines | `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline` (lines 56 and 57); Upstream |
| Next moves row 1's kind | `walk the next change` would start a walk that refuses this unit before it launches anything: the red marker is still the branch's latest developer close, and the engine skips no bad verdict. So the next move is a person's act, written as `the owner's act`. The gap is filed as a machinery finding, `docs/findings/2026-11-24_a-red-suite-halt-the-refine-keeps-has-no-way-back-into-the-walk.md` | `core/tools/chain_development.py` `DevelopmentChain._key_and_entry` and `DiskReader.entry_step`, read, not run; `a0087877` |
| re-run the card | Not owed: a halted unit landed nothing on `main` | `git log main..2026-11-23_webkit-start-press-and-date-field` holds every unit commit |

## Absent

The flow findings, the code-integrity report, the security report, `deferred_decisions.md` and
`halt_report.md`. The walk halted at implementation, before the steps that write the first three, and
the engine's red-suite halt writes no report. The full e2e layer was not re-run in this review.
