# 宿場 Shukuba refine — `2026-11-19_timing-under-load`

*Unit `2026-11-19_timing-under-load`, halted Tobiishi, reviewed 2026-11-19.
Station `2026-11-19_timing-under-load` (root). Seed `2026-11-18_steady-the-timed-run-tests`.*

The key was named by the caller. It matches the change the project's PM context named, open, with its walk ended `halted` (`chain-walk-tracker18-state.json`: `key` this unit, `ended: halted`).

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | close the reached station | Scrum Master | `<CORE>/launchers/skill/launcher.sh shukuba-retire tracker18 2026-11-19_timing-under-load` | — | Considered row 1 |
| 2 | retire a seed | Scrum Master | `<CORE>/launchers/skill/launcher.sh nemawashi-retire tracker18` | 1 | recommendation 1 |

## Read

| Artifact | Where | What it said, in a line |
|---|---|---|
| flow findings | absent — the unit halted at `development-specs`, before any step wrote findings (`git ls-tree` of branch `2026-11-19_timing-under-load` holds only `change_request.md` and `halt_report.md`) | — |
| code-integrity report | absent — the unit never reached integrity | — |
| security report | absent — the unit never reached the security step | — |
| developer's closing commit | absent — `git log main..2026-11-19_timing-under-load` holds one commit, `8cfaf77`, whose `Role:` is Product Owner | — |
| deferred decisions | absent — not on the branch | — |
| the closing commit's `Deferred:` lines | absent — there is no closing commit | — |
| corrections owed | absent — no `tl_instruction.md`; the unit stopped before the plan | — |
| work handed on | absent — no `change_spec.md`; the spec halted | — |
| halt report | branch `2026-11-19_timing-under-load`, `halt_report.md` (`8cfaf77`) | `too-vague`, used as the nearest closed reason: the load failure does not reproduce at base `dab409a`. The two cases passed three loaded runs alone (loads 13.48, 20.25, 29.35) and the whole suite passed three loaded runs (29.87, 99.37, 110.51; 3473 passed, 2 skipped each). So the station's item 2 already held and item 5 could not be met. It handed back to the PM whether the station is reached, re-aimed or parked. |

## Upstream

`git log --since=2026-11-18T20:10:48+01:00 --name-status -- products/tracker18/docs/` (the seed's first commit date) prints the same six commits the previous refine of this seed read: NFDR versions 8 and 9 (`5010f6e`, `52f774e`), the architecture companion moved to `docs/trail/architecture/cycle-5.md` and `cycle-6.md`, and self-answer reports 10 to 12. All of it concerns the fresh-clone test. Nothing has moved since. `find products/tracker18/docs -name '*_open_issues.md'` prints nothing, so there is no live companion.

## Held

None. `chain-tracker18-state.json` reads `ended: settled`, `pending: null`, so no definition chain is in flight. `chain-change-tracker18-state.json` does not exist. The only open unit was the halted one under review, which holds neither its station nor its seed.

## Moves

| Move | On | Why | Source | Commit |
|---|---|---|---|---|
| modify a station | `tracker18 · shukuba · 2026-11-19_timing-under-load` | The failure it was opened to fix no longer happens, so its reached-when is narrowed to the loaded-suite run, the cases still being collected, and the timed run still exiting 0 with neither file changed. The design choice, the gate move and the failing-base check are dropped because no run can meet them now. | halt report runs table (`8cfaf77`); this run's own check, Considered row 2 | `f9b1415` |
| modify a seed | `tracker18 · nemawashi · 2026-11-18_steady-the-timed-run-tests` (line 42) | The station's line is rewritten to the same bar. The divergence line is logged under the checklist, and the stale "fail under load" fact in What it is is marked as past. | same | `f9b1415` |
| drop the halted unit | `tracker18 · tobiishi · 2026-11-19_timing-under-load` | The product has nothing for it to build. The failure it targets does not occur at its base, so re-running it hits the same halt. Its branch is kept at `8cfaf77`. | halt report runs table; Considered row 2 | `45f2ef1` |

## Considered, not moved

| Seed, station or document | Why it stays | Source |
|---|---|---|
| `tracker18 · shukuba · 2026-11-19_timing-under-load` | Its amended reached-when holds now, so the close is owed to the Scrum Master. It is not closed here. Shape 6 passes: everything the bar asks for exists on `main`. `main` is still `dab409a`, the commit the halt report measured, with nothing under `products/` since. This is the first refine to re-aim this bar (the previous report beside this seed says none had), so no owner's-act row is owed. | halt report: three loaded whole-suite runs exit 0 at loads 29.87, 99.37 and 110.51; `--collect-only` lists both cases among 3475; `python3 tests/timed_run.py` exit 0. `git log --oneline dab409a..45f2ef1 -- products/` prints nothing. |
| The two timing cases under load, re-measured | Done to check the halt report against the world before re-aiming. Both passed every run. | Throwaway clone at `dab409a`, from `products/tracker18`, 24 busy shell loops on a 16-core machine: load 21.05 → `2 passed in 66.07s`; load 29.47 → `2 passed in 15.60s`; load 30.53 → `2 passed in 14.48s`. Loops stopped afterwards, `pgrep -f 'while :'` → 0. |
| Park the station instead | Not owed. A park leaves the seed's last item unwalkable, while the claim the station exists for (the suite holds under load) is true and checkable now. | as above |
| `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline` | It names this failure as one that can stop its full-suite bar (`tracker18 · nemawashi · 2026-11-18_steady-the-timed-run-tests`, Relation to existing work). It states nothing about the failure itself, so it has no stale fact to repair. | `grep -rln "timing-under-load\|fail when the machine" system/projects/tracker18/journey` outside `trail/` finds only this seed, its report, the station and the unit |
| Every other seed in `unpicked/` | None takes its source from this unit, and nothing upstream moved under any of them since the last refine. | § Upstream |
| The previous refine's two recommendations (the `.behave/` Playwright pin by 2026-12-11; the Python packet's composition-root rule) | They are still with the Principal PM, who answers them at the seed's retire through `nemawashi-refine`. This unit adds nothing to either. | the previous refine of this seed's recommendations file |

## Absent

Flow findings, code-integrity report, security report, developer's closing commit, deferred decisions, `Deferred:` lines, corrections owed and work handed on are all absent, because the unit halted at `development-specs` (see § Read).
