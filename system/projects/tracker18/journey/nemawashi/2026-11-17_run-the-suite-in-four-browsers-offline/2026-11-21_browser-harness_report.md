# 宿場 Shukuba refine — `2026-11-21_browser-harness`

*Unit `2026-11-21_browser-harness`, sealed Tobiishi, reviewed again 2026-11-22. The caller named the
key. `CONTEXT_PM.md` names the same key, with status `Sealed`. Station `2026-11-21_browser-harness` (root).
Seed `2026-11-17_run-the-suite-in-four-browsers-offline`. This review replaces the one of `b9e19fad`,
which left the station waiting on Safari's setting. That earlier review stays in git.*

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | close the reached station | Scrum Master | `<CORE>/launchers/skill/launcher.sh shukuba-retire tracker18 2026-11-21_browser-harness` | — | Considered row 1 |
| 2 | sweep the product's companions | owner | `<CORE>/launchers/product-docs/launcher.sh tracker18` | — | Moves row 2, the companion item raised |
| 3 | walk the next change | owner | `<CORE>/launchers/walk/launcher.sh tracker18` | 1 | Considered row 2 |

Row 3 does not wait on the sweep. The item the sweep folds is a dated reading in NFDR § 9, and
`carried-e2e-through-browsers` reads no part of it.

## Read

| Artifact | Where | What it said, in a line |
|---|---|---|
| flow findings | `flow_findings/development-specs.md`, `development-content.md`, `development-design.md`, `development-plan.md`, `development-implementation.md` | unchanged since the first review: 0 blocking, 0 skill-general, and change-local findings each about its own step. The three that name something past the unit are carried or answered as the first review says (CP-745 on `network-off-run`; the fixed driver ports and the content standard's scope, no move) |
| code-integrity report | `code-integrity-report.md` | `Integrity: pass`. § The test evidence says "Ruff lint reported all checks passed". A fresh clone of the integrity fix `1a6be090` fails that step with 2 `I001` errors (Considered row 3) |
| security report | `security-report.md` | `Security: clean`. § *Left for the PM*: none |
| developer's closing commit | `41dca142` | its one divergence is task 7's fixed driver ports (4444, 9515). Its notes say "ruff format and ruff check pass over the product in the closing run". A fresh clone of `41dca142` gives 3 `I001` errors (Considered row 3) |
| deferred decisions | `deferred_decisions.md` | one entry, the socket step in the legs' message. Its owner is `setup-text`, placed by the first review (`0d100864`) |
| the closing commit's `Deferred:` lines | `41dca142` | one line, task 10, Safari's first page. Read as a (c) finding: the fix was the owner's setting. The owner has turned it on, and the line no longer stands (Considered row 1) |
| corrections owed | `tl_instruction.md` § *Corrections owed while there*. `change_design.md` reads `**Needs a plan:** yes` | the four *Owed outside this change's reach* lines on `nfdr.md` were raised in the first review (`70400119`) and folded at NFDR version 24 (`f07d3cdb`, `7d52b2c1`). Each now says the correction |
| work handed on | `change_spec.md` § *Out of Scope* | unchanged: the carried e2e tests, the page-requests test, the network-off run and the README text each sit on a station line already. The rest are fences |

## Upstream

`git log --oneline b9e19fad..HEAD -- products/tracker18/docs/` prints `7d52b2c1` and `f07d3cdb`: the
NFDR at version 24 folds the first review's four items and closes the architecture companion. Two
sentences it wrote are now false, because Safari's setting has since been turned on (Moves row 2).
Before this run no `*_open_issues.md` was live under `products/tracker18/docs/`. This run opened
`architecture_open_issues.md` again, for that one item.

## Held

None. `system/logs/chain-tracker18-state.json` reads `ended: settled`, `pending: null`, so no chain is
in flight. `system/logs/chain-walk-tracker18-state.json` reads `ended: sealed` for this key, and
`chain-change-tracker18-state.json` does not exist. `journey/tobiishi/` holds only `drop/` and
`trail/`, so no unit is open.

## Moves

| Move | On | Why | Source | Commit |
|---|---|---|---|---|
| modify a station | `tracker18 · shukuba · 2026-11-21_browser-harness` (line 11, bar 1; the amendment note after bar 8) | bar 1's second half asked that `fetch_drivers` appear in no `.py` file, and bar 5 asks for a walk that fails on an import of `fetch_drivers.py`, shown by a planted copy. That walk has to name the module, so both bars cannot hold (shape 6). The grep was carried over from `browser-images`, where it proved the fetch had been removed. Bar 1 now asks that no fetch file exists and that the name appears only in bar 5's walk. Building the name from parts in the walk was weighed and not taken. It would change a test only so that a grep passes, it would hide what the walk checks, and it would cost a whole change for nothing the product needs. QC-76 asks the walk to fail on that import, which needs the name | `grep -rn 'fetch_drivers' products/tracker18 --include='*.py' --exclude-dir=.venv` → four lines, `tests/architecture/test_e2e_no_fetch.py:33`, `:301`, `:304`, `:306`; `6bfe2e5c` brought the literal in; `products/tracker18/docs/nfdr.md:360-371` (QC-76 and its *verified by*); `tracker18 · shukuba · 2026-11-20_browser-images` (line 14), bar 4 | `d2806a21` |
| raise a companion item | `products/tracker18/docs/architecture_open_issues.md` § 3.1, on `nfdr.md` § 9 | a fact is now false. Two § 9 bullets say Safari's remote automation is off on the owner's Mac, and it is on. The whole card now passes all three legs, measured outside the gate tool | `products/tracker18/docs/nfdr.md:606-607`, `:648-650`; the card run in Considered row 1 | `7c6f4883` |

## Considered, not moved

| Seed, station or document | Why it stays | Source |
|---|---|---|
| `tracker18 · shukuba · 2026-11-21_browser-harness` | reached, so the close is the Scrum Master's (Next moves row 1). Bar 1 as amended holds. Bars 7 and 8 hold, measured in this run. Bars 2 to 6 rest on the Scrum Master's retire run measured at `f49cea3d`, and on their walks passing in this run's suite. Its re-aims since the owner was last asked whether it is done (the `2026-11-21_timed-run-out-of-the-suite` report, Next moves row 3) number one, this run's, so no owner's-act row is owed | in a disposable clone of `f49cea3d` (main), the card's whole `Test command:` printed "275 files already formatted", "All checks passed!", "Success: no issues found in 28 source files", "3798 passed, 2 skipped", then `Chrome release: 158.0.8127.36`, `Firefox release: 160.0.1`, `Safari release: 26.6.2`, "3 passed", and exited 0; `pytest products/tracker18/tests/e2e/ --collect-only -q` → `test_the_first_page_opens[chrome]`, `[firefox]`, `[safari]`; `pytest tests/architecture/test_e2e_no_fetch.py` → 17 passed; `find products/tracker18 -name 'fetch_drivers*' -not -path '*/.venv/*'` → no output; `grep -rln fetch_drivers products/tracker18 --include='*.py' --exclude-dir=.venv` → `tests/architecture/test_e2e_no_fetch.py` only; `grep -rn 'tracker18-image' products/tracker18/tests/e2e --include='*.py'` → `containers.py:35` |
| `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`, `carried-e2e-through-browsers` (line 50) | the next station, and it can be walked where it stands (shape 6). The harness it runs on exists and drives all three browsers. tracker17's e2e tests it carries exist. Safari's setting is on. It has one re-aim, the refine of 2026-11-20, so no owner's-act row is owed | the card run above; `ls products/tracker17/tests/e2e` → `test_first_project.py` and the rest; the seed's divergence line of 2026-11-20 (line 25) |
| the card's lint step passed in the unit's gate runs, and a fresh clone fails it | not a route move, and not a recommendation. The product's gate holds on `main` now (`f49cea3d`), so no seed or station owes work. What is wrong is in the machinery: two runs recorded a lint pass that a clean checkout of the same commit fails, and the cause is not measured. That is a defect in KensaiApp, and it is filed as a finding (`1e9dee55`), not routed to the Principal PM | in a disposable clone, `uv run --locked ruff check .` from `products/tracker18` → `Found 3 errors.` at `41dca142`, `Found 2 errors.` at `1a6be090`, `f81110af` and `02eb9221`, `All checks passed!` at `f49cea3d`; `code-integrity-report.md` § The test evidence; `docs/findings/2026-11-22_a-gate-run-reported-a-lint-pass-a-fresh-clone-of-the-same-commit-fails.md` |
| `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`, `browser-harness` line (line 49) | not modified. It does not carry the grep, and what it does carry, the QC-76 walk failing on an import of `fetch_drivers.py`, is what the amended bar 1 now agrees with | `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline` (line 49) |
| `network-off-run` and `setup-text` (lines 51, 52) | sources unchanged since the first review. NFDR version 24 moved only the four sentences the first review raised | `7d52b2c1` |
| the seeds in `unpicked/` | not touched. Each comes after this seed, and nothing they cite moved | `ls system/projects/tracker18/journey/nemawashi/unpicked` |
| re-run the card | no row. The card already ends with the `tests/e2e/` run | `system/projects/tracker18/project.md` **Test command** |

## Absent

None. Every source the sealed shape produces was on disk.
