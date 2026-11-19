# 宿場 Shukuba refine — `2026-11-19_drop-the-data-read`

*Unit `2026-11-19_drop-the-data-read`, sealed Tobiishi, reviewed 2026-11-19. Key named by the caller.
Station `2026-11-19_drop-the-data-read` (root). Seed `2026-11-18_fresh-clone-test-builds-its-own-repository`.*

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | close the reached station | Scrum Master | `<CORE>/launchers/skill/launcher.sh shukuba-retire tracker18 2026-11-19_drop-the-data-read` | — | Considered row 1 |
| 2 | sweep the product's companions | owner | `<CORE>/launchers/product-docs/launcher.sh tracker18` | — | Moves row 1 |
| 3 | retire a seed | Scrum Master | `<CORE>/launchers/skill/launcher.sh nemawashi-retire tracker18` | 1 | recommendation 1 |
| 4 | cut a seed | Principal PM | none — answered by `nemawashi-refine` after the seed's retire | 3 | recommendation 2 |

## Read

| Artifact | Where | What it said, in a line |
|---|---|---|
| flow findings | absent — small lane; the unit holds no `flow_findings/` | — |
| code-integrity report | `tracker18 · tobiishi · 2026-11-19_drop-the-data-read`, `code-integrity-report.md` | `Integrity: pass`, clean; no test added (Call 1: no guard grep-test, the request asks none); three docstrings rewrapped to 100 columns (Call 2, the Tech Lead's to confirm); names NFDR § 9's "until it lands" sentence as now false → companion item 3.1 (Moves row 1); no candidate seed |
| security report | same unit, `security-report.md` | `Security: clean`; § Left for the PM is "none" |
| developer's closing commit | `3345a35` | no divergence from the request; greps and suite run in the change worktree, not a disposable copy; did not read the NFDR § 9 sentence, left to the Principal Architect |
| deferred decisions | absent — the unit wrote no `deferred_decisions.md` | — |
| the closing commit's `Deferred:` lines | `3345a35` — absent: no line begins `Deferred:` | — |
| corrections owed | absent — small lane, no `tl_instruction.md` | the one record the unit made false is named by the integrity report instead, and became companion item 3.1 |
| work handed on | absent — small lane, no `change_spec.md`; the request's own boundary (`change_request.md`) hands the NFDR § 9 sentence to the Principal Architect | → companion item 3.1 |

## Upstream

`git log --since=2026-11-18T22:31:45+01:00 --name-status -- products/tracker18/docs/` (the seed's first
commit date, as the previous refine read it): since the previous refine, `docs/nfdr.md` moved to
version 12 (`64994c6`), folding items 3.1 and 3.2 that refine raised; the companion went to
`docs/trail/architecture/cycle-8.md`. Version 12 adds a § 9 bullet, *The Behave README scenarios' copy
is held to the same rule* (`products/tracker18/docs/nfdr.md:561-586`), which turns down the commit read
in `.behave/features/readme_copy.py` and says "The scenario still clones the commit … Changing
`readme_copy.py` is the delivery tier's" → recommendation 2. No live `*_open_issues.md` before this
run; this run opened `docs/architecture_open_issues.md` (`0bbb4dd`).

## Held

None. `system/logs/chain-tracker18-state.json`: `ended` is `settled`, `pending` null — no chain in
flight. `system/logs/chain-walk-tracker18-state.json` carries this unit's key with `ended` null and
`pending` the `refine` step — that is this run. No open unit under `journey/tobiishi/` (`ls` lists
only `drop` and `trail`).

## Moves

| Move | On | Why | Source | Commit |
|---|---|---|---|---|
| raise a companion item | `products/tracker18/docs/architecture_open_issues.md` § 3.1, on `nfdr.md` § 9 | five sentences of the fresh-clone bullet say the test still reads `data/`, and the unit took that read out; the bullet itself says it drops its sentence when the change lands | `products/tracker18/docs/nfdr.md:5`, `:523-528`, `:545-551`; `grep -n "_data_state" products/tracker18/tests/integration/test_fresh_clone.py` prints nothing (exit 1); `code-integrity-report.md` § *The finding* | `0bbb4dd` |

## Considered, not moved

| Seed, station or document | Why it stays | Source |
|---|---|---|
| `tracker18 · shukuba · 2026-11-19_drop-the-data-read` | reached — every item of its reached-when holds on `main`; the close is the Scrum Master's (Next moves row 1) | `tracker18 · shukuba · 2026-11-19_drop-the-data-read` (lines 13–16): `grep -n "_data_state"` exit 1; `grep -n -E 'PRODUCT_ROOT / "data"'` exit 1; `grep -n -i -E "saved task\|read.*data/\|data/.*(before\|after)"` exit 1; the four named tests found at `test_fresh_clone.py:428`, `:444`, `test_saved_data.py:211`, `test_reach.py:195`; suite `3482 passed, 2 skipped`, exit 0 on `5e60fdd` (`code-integrity-report.md` § *Test evidence*), and `git diff --stat 5e60fdd 0c2859a -- products/` prints nothing, so `main`'s product tree is the one that ran; `close_verdict.md`: "close passed — 13 scenarios passed at 102729c" |
| `tracker18 · nemawashi · 2026-11-18_fresh-clone-test-builds-its-own-repository` | fully walked once row 1's close lands — line 29 is ticked and line 30 is this station; no station is added, so a retire is recommended (recommendation 1), not made | `tracker18 · nemawashi · 2026-11-18_fresh-clone-test-builds-its-own-repository` (lines 29–30) |
| same seed, its § *What it is* | its "Today … reads every file under the operator's `data/`" is the seed's statement of the problem it was cut for, framed against "After this seed"; rewriting it would make the record say a different problem; left as written | same seed (lines 5–12) |
| `.behave/features/readme_copy.py`'s commit read | work, not a document gap: NFDR v12 already says the copy is to be built from disk; no seed carries it, and adding it here would widen this seed past its cut (its source and Out name only the pytest test) → recommendation 2 | `products/tracker18/.behave/features/readme_copy.py:161-162` (`rev-parse --show-toplevel`, `rev-parse HEAD`); `products/tracker18/docs/nfdr.md:579-583`; `grep -rl "readme_copy\|Behave README\|README scenario"` over the seedbed root seed, `unpicked/` and the open station prints nothing |
| code-integrity Call 1 (no lasting guard against the read coming back) | the PM confirms it: the request named greps as the proof and asked no test, and the four checks NFDR § 9 names already fail for a run that writes to `data/` | `code-integrity-report.md` § *Calls made* 1; `tracker18 · tobiishi · 2026-11-19_drop-the-data-read`, `change_request.md` |
| code-integrity Call 2 (three docstrings rewrapped) | the Tech Lead's to confirm, not the route's; changes no behaviour | `code-integrity-report.md` § *Calls made* 2 |
| re-run the card | the merge added no file to the product | `git diff --name-only --diff-filter=A 0c2859a^1 0c2859a` prints nothing |
| shape 6 | no unticked station follows this one on the seed, so no next bar to measure | same seed (lines 29–30) |
| `unpicked/` seeds (six) | none is touched by this unit or by NFDR v12's moves | `ls system/projects/tracker18/journey/nemawashi/unpicked`; the `readme_copy` grep above |

## Absent

Flow findings, `deferred_decisions.md`, `tl_instruction.md` and `change_spec.md`: the small lane writes
none of them. No `Deferred:` line in `3345a35`. No `halt_report.md` — the unit sealed.
