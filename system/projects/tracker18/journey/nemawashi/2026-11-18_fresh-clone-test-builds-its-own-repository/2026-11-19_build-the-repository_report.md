# 宿場 Shukuba refine — `2026-11-19_build-the-repository`

*Unit `2026-11-19_build-the-repository`, sealed Tobiishi, reviewed 2026-11-19. Key named by the caller.
Station `2026-11-19_build-the-repository` (root). Seed `2026-11-18_fresh-clone-test-builds-its-own-repository`.*

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | close the reached station | Scrum Master | `<CORE>/launchers/skill/launcher.sh shukuba-retire tracker18 2026-11-19_build-the-repository` | — | Considered row 1 |
| 2 | sweep the product's companions | owner | `<CORE>/launchers/product-docs/launcher.sh tracker18` | — | Moves rows 1–2 |
| 3 | walk the next change | owner | `<CORE>/launchers/walk/launcher.sh tracker18` | 1, 2 | Considered row 2 |

## Read

| Artifact | Where | What it said, in a line |
|---|---|---|
| flow findings | `tracker18 · tobiishi · 2026-11-19_build-the-repository`, `flow_findings/development-specs.md` | 0 blocking, 5 change-local (a case count of twelve that is thirteen, the staged-deletion extension with no Locked Answer, CP-464 against CP-467, mechanism words in CP-457, no probe for CP-460/CP-461), 0 skill-general; all end with the unit |
| flow findings | same unit, `flow_findings/development-design.md` | 0 blocking, 2 change-local (link and mode copy semantics no case proves, and no Architect note for them), 0 skill-general; end with the unit |
| flow findings | same unit, `flow_findings/development-plan.md` | 0 blocking, 1 change-local (Task 2 not a dependency of Task 3), 0 skill-general; ends with the unit |
| flow findings | same unit, `flow_findings/development-implementation.md` | 0 blocking, 3 change-local (JavaScript concerns rolled into two lines, a staged-edit case that could not fail, fixed by the integrity pass, a baseline count corrected without a note), 0 skill-general; end with the unit |
| code-integrity report | same unit, `code-integrity-report.md` | `Integrity: pass`, clean; two intent tests added, both green; nothing surfaced that it could not fix, no candidate seed |
| security report | same unit, `security-report.md` | `Security: clean`; § Left for the PM is "none" |
| developer's closing commit | `75f3a1c` | two packet divergences (conventions.md:92, testing_python.md:31): the test runs real `git`, under NFDR § 9 RN-18 |
| deferred decisions | absent — the unit wrote no `deferred_decisions.md` | — |
| the closing commit's `Deferred:` lines | `75f3a1c` — absent: no line begins `Deferred:` | — |
| corrections owed | same unit, `tl_instruction.md` § Corrections owed while there (lines 42–46) | four lines on `docs/nfdr.md` § 9 → companion item 3.1 (Moves row 1); one line on `.behave/features/readme_copy.py` → companion item 3.2 (Moves row 2) |
| work handed on | same unit, `change_spec.md` § Out of Scope (lines 150–165) | the data read → already the seed's item 2, `drop-the-data-read`; the NFDR rewrite → the Principal Architect, now asked through item 3.1; the rest only fence |

## Upstream

`git log --since=2026-11-18T22:31:45+01:00 --name-status -- products/tracker18/docs/` (the seed's first
commit date): `docs/nfdr.md` moved to version 10 (`0030e46`) and version 11 (`954f4bf`), both on QC-40 and
the `.behave/` browser build (RN-19, RN-20). § 9's fresh-clone bullet is unchanged since version 9
(`git diff 52f774e HEAD -- docs/nfdr.md` touches no line of it). The seed's source still reads as cut.
No live `*_open_issues.md` before this run; this run opened `docs/architecture_open_issues.md` (`3bca888`).

## Held

None. `system/logs/chain-tracker18-state.json`: `ended` is `settled`, `pending` null — no chain in
flight. No change unit is open at `journey/tobiishi/`'s root (only `drop/` and `trail/`).

## Moves

| Move | On | Why | Source | Commit |
|---|---|---|---|---|
| raise a companion item (3.1) | `products/tracker18/docs/nfdr.md` § 9 | Four sentences of the fresh-clone bullet now say the test clones the checkout's commit and reads `HEAD`, which it no longer does; the `data/` read stays. | `tracker18 · tobiishi · 2026-11-19_build-the-repository` `tl_instruction.md` lines 42–45; `products/tracker18/tests/integration/test_fresh_clone.py:185-210`; `grep -n "rev-parse"` on that file prints nothing; `docs/nfdr.md:509-552` | `3bca888` |
| raise a companion item (3.2) | `products/tracker18/docs/nfdr.md` § 9 | The Behave README copy still clones the checkout's commit, and § 9 turns that read down only for the pytest test; the record must say whether it binds the Behave scenario before any seed can carry the work. | `tl_instruction.md` line 46; `products/tracker18/.behave/features/readme_copy.py:158-164` (`rev-parse HEAD`, then `git clone`) and lines 1–6 | `3bca888` |

## Considered, not moved

| Seed, station or document | Why it stays | Source |
|---|---|---|
| `tracker18 · shukuba · 2026-11-19_build-the-repository` | Its reached-when holds now, so the close is owed to the Scrum Master. (1) the stand-in cases sit in the file: `test_a_tracked_file_edited_on_disk_is_in_the_clone_as_it_is_on_disk` (3 ids) and `test_a_tracked_file_deleted_on_disk_is_absent_from_the_clone` (2 ids), red at `ee32c22` and green at `bc2d920`; (2) the guard `test_an_ignored_file_on_disk_is_absent_from_the_clone` is at line 682; (3) `grep -n "rev-parse"` prints nothing, and `_clone`'s docstring (lines 186–192) names no commit; (4) the suite is green. | `grep -n -E "^def test_" products/tracker18/tests/integration/test_fresh_clone.py`; a disposable clone at `7477b81`, `uv run --locked --project products/tracker18 pytest products/tracker18/tests/` → "3482 passed, 2 skipped in 429.17s"; `close_verdict.md` "close passed — 13 scenarios passed at 6cb5f0f" |
| `tracker18 · nemawashi · 2026-11-18_fresh-clone-test-builds-its-own-repository` (line 30), item `drop-the-data-read` | Shape 6: reachable where it stands. Its bar asks that `_data_state` go (lines 459, 523, 536 today — its own work), that the docstrings name no `data/` read (its own work), and that the first-line, first-run-page and two `DEFAULT_LOCATION` checks still fail for a run that writes there (they exist now: lines 419 and 435, and the defining clause `docs/nfdr.md:533-537`, "whose case the test's checks … already fail"), and that the suite exits 0 (the card's `Test command:`). No later station is needed. It reads NFDR § 9, which the sweep may move, so the walk waits on the sweep. Never re-aimed by a refine. | `docs/nfdr.md:533-537`; `grep -n "_data_state" products/tracker18/tests/integration/test_fresh_clone.py` |
| `tracker18 · nemawashi · 2026-11-18_fresh-clone-test-builds-its-own-repository` (line 6) | Its "What it is" describes the before-state ("Today it clones the checkout's own latest commit"); it is the seed's motive, not a current claim another station reads, so it is left as written. | `tracker18 · nemawashi · 2026-11-18_fresh-clone-test-builds-its-own-repository` (line 6) |
| the project card's `Test command:` | The merge added no test file to the product, so no `re-run the card` is owed. | `git diff --name-only --diff-filter=A 7477b81^1 7477b81 -- products/` prints nothing |
| every seed in `unpicked/` | None is sourced from NFDR § 9 or the fresh-clone test; nothing the unit did moves them. | `grep -l "fresh-clone\|test_fresh_clone"` over the `unpicked/` seeds prints nothing |
| `shukuba/parked/` | Empty — no parked station to amend. | listing the project's parked stations → `.gitkeep` only |

## Absent

- `deferred_decisions.md` — the unit wrote none.
- `Deferred:` lines — the closing commit `75f3a1c` carries none.
- The halt report — a sealed unit produces none.
