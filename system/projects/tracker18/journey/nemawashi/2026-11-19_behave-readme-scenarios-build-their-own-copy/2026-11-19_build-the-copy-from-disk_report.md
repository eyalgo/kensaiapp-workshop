# 宿場 Shukuba refine — `2026-11-19_build-the-copy-from-disk`

*Unit `2026-11-19_build-the-copy-from-disk`, sealed Tobiishi, reviewed 2026-11-19. Station
`build-the-copy-from-disk` (root). Seed `2026-11-19_behave-readme-scenarios-build-their-own-copy`.
The key was named by the caller; `CONTEXT_PM.md` names the same unit, status Sealed. This review
replaces the one written when the unit had halted at the close (c378560a); the owner landed it since
(merge f02e3d0e).*

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | sweep the product's companions | owner | `<CORE>/launchers/product-docs/launcher.sh tracker18` | — | Moves row 1 |
| 2 | close the reached station | Scrum Master | `<CORE>/launchers/skill/launcher.sh shukuba-retire tracker18 2026-11-19_build-the-copy-from-disk` | — | Considered row 1 |
| 3 | retire a seed | Scrum Master | `<CORE>/launchers/skill/launcher.sh nemawashi-retire tracker18` | 2 | recommendation 1 |

## Read

| Artifact | Where | What it said, in a line |
|---|---|---|
| flow findings | absent — a small-lane unit writes none; the unit's trail folder holds four files: the request, the changelog, integrity and security reports | — |
| code-integrity report | `tracker18 · tobiishi · 2026-11-19_build-the-copy-from-disk`, `code-integrity-report.md` (0cfa7074) | `Integrity: pass`, clean; it added one scenario and fixed a Ruff format failure and three over-long lines in place. Left for others: NFDR § 9's "The scenario still clones the commit" is now false → companion item 3.2 (Moves row 1); QC-62 gated at a suite that runs no Ruff → already item 3.1 on the same companion, answered by the owner (9c7c63d3), awaiting the sweep (Considered row 4) |
| security report | the same folder, `security-report.md` (5845612e) | `Security: clean`; § Left for the PM: none |
| developer's closing commit | 2773e11e | divergences: a patched `TRACKER_FOLDER` for the check, no ports for `git` in a layer-7 helper, Git's background upkeep off for the copy (5acc5290); all accepted by the integrity pass's Calls 1–4 |
| deferred decisions | absent — not in the unit's folder | — |
| the closing commit's `Deferred:` lines | 2773e11e — absent; no line of its body begins `Deferred:` or `Failing:` | — |
| corrections owed | absent — a small-lane unit has no `tl_instruction.md` | — |
| work handed on | absent — a small-lane unit has no `change_spec.md`; the request's fence hands NFDR § 9's sentence to the Principal Architect once the work lands, now carried by item 3.2 (Moves row 1) | — |

## Upstream

`git log --since=2026-11-19T15:32:09+01:00 --name-status -- products/tracker18/docs/` prints two
commits, both on `products/tracker18/docs/architecture_open_issues.md`: 671ea5f0 (A, the previous
refine opened it with item 3.1) and 9c7c63d3 (M, the owner answered 3.1: "point the records"). No
settled document moved. Live companions: `products/tracker18/docs/architecture_open_issues.md` only
(`find products/tracker18/docs -name "*_open_issues*"`), now holding 3.1 (answered) and 3.2 (raised
here).

## Held

None. `system/logs/chain-tracker18-state.json` reads `ended: settled`, `pending: null`, so no chain is
in flight. No unit is open at `journey/tobiishi/`'s root (it holds only `trail/` and `drop/`).

## Moves

| Move | On | Why | Source | Commit |
|---|---|---|---|---|
| raise a companion item | `products/tracker18/docs/architecture_open_issues.md` § 3.2, on NFDR § 9's README-copy bullet | The bullet says the scenarios still clone the commit and that it drops the sentence when that changes; it has changed, so the record is now false. | `products/tracker18/docs/nfdr.md:578-581`; `grep -n "rev-parse" products/tracker18/.behave/features/readme_copy.py` prints nothing; the Behave run in Considered row 1 | a0290173 |

## Considered, not moved

| Seed, station or document | Why it stays | Source |
|---|---|---|
| `tracker18 · shukuba · 2026-11-19_build-the-copy-from-disk` | Reached on `main`; the close is the Scrum Master's. Bar 1: the new check passes on `main` and failed against the old `readme_copy.py` on both cases (integrity report, Test evidence). Bar 2: the `rev-parse` grep prints nothing. Bar 3: the `commit` grep prints lines 45, 50, 216, none saying the copy is made at the checkout's commit. Bar 4: exits 0 with the tracker17 scenario. | In a disposable clone at f02e3d0e, from `products/tracker18/.behave`, `uv run --locked behave` → exit 0, "11 features passed … 17 scenarios passed … 92 steps passed", the features `the_readme_copy_is_built_from_the_files_on_disk.feature` and `the_readme_runs_tracker17_beside_tracker18.feature` among them; `grep -n "rev-parse"` / `grep -n "commit"` on `readme_copy.py` at f02e3d0e |
| `tracker18 · nemawashi · 2026-11-19_behave-readme-scenarios-build-their-own-copy` | Not modified: its one station is the one found reached, so once closed the seed is fully walked; its retire is recommended (recommendation 1). Its prose still describes `clone_repository` as it was, but that is its Source and What-it-is at the cut, and the retire files it as a record. | the seed (line 39), its only station line |
| the six seeds in `unpicked/` | No shape found: nothing settled moved upstream, no work of this unit lands on them, and none names `readme_copy`, `rev-parse` or the NFDR § 9 clone sentence. | `grep -rn "still clones\|rev-parse\|readme_copy"` over tracker18's `journey/` outside trail and drop → only the active seed and its station |
| QC-62's rows (NFDR § 10) | Already carried: item 3.1 on the architecture companion, answered by the owner; the sweep (Next moves row 1) folds it. No new item. | `products/tracker18/docs/architecture_open_issues.md` § 3.1; 9c7c63d3 |
| re-run the card | Not owed: the merge adds two Behave files under `.behave/features/`, which the card's `Behave: behave` line gates at the close, and which held eleven features before this unit; no layer gets its first test here. | `git diff --name-only --diff-filter=A f02e3d0e^1 f02e3d0e` → `.behave/features/steps/readme_copy_steps.py`, `.behave/features/the_readme_copy_is_built_from_the_files_on_disk.feature` and three trail records; `system/projects/tracker18/project.md:11` |
| re-aim count for the open station | Zero: no refine has amended the station or the seed's line for it, and it closes now. | `tracker18 · nemawashi · 2026-11-19_behave-readme-scenarios-build-their-own-copy` (line 41), the one divergence line, written at the route cut |
| `check_test_isolation.py` not reading `readme_copy.py` | No move: NFDR § 9 states the gap and gives no obligation, and the seed fences it out. | `products/tracker18/docs/nfdr.md:582-584`; the seed's Out |

## Absent

Flow findings, deferred decisions, `Deferred:` lines, corrections owed and the spec's Out of Scope —
each stated in `## Read` with why. The two findings for the development KensaiApp (ce3a8a56) are
about the machinery, not this route, and are not read as route work.
