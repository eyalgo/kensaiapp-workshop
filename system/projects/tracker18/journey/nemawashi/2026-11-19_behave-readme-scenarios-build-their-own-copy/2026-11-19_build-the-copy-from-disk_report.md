# 宿場 Shukuba refine — `2026-11-19_build-the-copy-from-disk`

*Unit `2026-11-19_build-the-copy-from-disk`, halted Tobiishi, reviewed 2026-11-19. Station
`build-the-copy-from-disk` (root). Seed `2026-11-19_behave-readme-scenarios-build-their-own-copy`.
The key was named by the caller; `CONTEXT_PM.md` names the same unit, status Open, and the walk state
records it `ended: halted`.*

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | sweep the product's companions | owner | `<CORE>/launchers/product-docs/launcher.sh tracker18` | — | Moves row 1 |
| 2 | the owner's act | owner | none — the station's work is finished on its branch and passes all four of its bars, but the chain's close refuses any developer commit under the Behave folder, and no lane lets another seat make this change: will you land the branch yourself, or set the work another way in? | — | Considered row 1 |
| 3 | route across projects | Principal PM | none — a `principal-pm:` session, on recommendation 1 | — | recommendation 1 |

## Read

| Artifact | Where | What it said, in a line |
|---|---|---|
| flow findings | absent — a small-lane unit writes none, and the branch holds no `flow_findings/` (`git ls-tree -r --name-only` of branch `2026-11-19_build-the-copy-from-disk` over the unit's folder lists four files: the request, the changelog, integrity and security reports) | — |
| code-integrity report | `tracker18 · tobiishi · 2026-11-19_build-the-copy-from-disk`, `code-integrity-report.md` off the branch (0cfa7074) | `Integrity: pass`, clean; it added one scenario and fixed a Ruff format failure and three over-long lines in place. Left for others: NFDR § 9's "The scenario still clones the commit" goes false once this lands (not yet — nothing landed); QC-62 is gated at the suite and the suite runs no Ruff, left for the PM — became the companion item (Moves row 1) |
| security report | the same folder, `security-report.md` off the branch (5845612e) | `Security: clean`; § Left for the PM: none |
| developer's closing commit | 2773e11e | marker only; divergences are in the integrity report's Calls 1–4: a patched `TRACKER_FOLDER`, no ports for `git` in a layer-7 helper, Git's background upkeep off for the copy (5acc5290), and the docstring now saying the checkout is never written rather than never read |
| deferred decisions | absent — not on the branch (same listing) | — |
| the closing commit's `Deferred:` lines | 2773e11e — absent; `git show 2773e11e -s --format=%B \| grep "^Deferred:\|^Failing:"` prints nothing | — |
| corrections owed | absent — a small-lane unit has no `tl_instruction.md` | — |
| work handed on | absent — a small-lane unit has no `change_spec.md`; the request's own fence (NFDR § 9's sentence is the Principal Architect's after landing; `check_test_isolation.py` not owed) hands nothing on until the work lands | — |
| the halt report | absent — none at the four places `DiskReader.halt_report` looks (`git cat-file -e` on the branch for both keyed paths fails; no file on `main` in the unit's folder, at `journey/tobiishi/` or at the instance root). The halt is in `system/logs/chain-walk-tracker18-state.json`, `ended_reason`: "stopped at close: close-refused — the scenario folder is QA's to change, and the developer changed it in 5acc529 …; a093c5b …; 45b46ce …" | the walk stopped at the close, after a green suite (`suite: green`) and a clean security review |

## Upstream

`git log --since=2026-11-19T15:32:09+01:00 --name-status -- products/tracker18/docs/` printed nothing
before this run: no document moved since the seed was first committed. No live `*_open_issues.md`
under `products/tracker18/docs/` before this run (`find products/tracker18/docs -name
"*_open_issues.md"` printed nothing); this run opened `architecture_open_issues.md` (Moves row 1).

## Held

None. `system/logs/chain-tracker18-state.json` reads `ended: settled`, `pending: null`, so no chain is
in flight. The only open unit is the halted one under review, which holds neither its station nor its
seed.

## Moves

| Move | On | Why | Source | Commit |
|---|---|---|---|---|
| raise a companion item | `products/tracker18/docs/architecture_open_issues.md` § 3.1 (opened from the architecture template), on NFDR § 10's QC-62 rows | The map gates formatting, lint and types at the suite, the suite is the card's pytest run, and no test runs Ruff or mypy, so a format failure passed a green suite. | `products/tracker18/docs/nfdr.md:689-691`; the § 10 preamble's definition of "Suite"; `grep -rn "ruff\|mypy" products/tracker18/tests` → only `tests/architecture/test_pins.py:63,66`; the unit's integrity report, § The finding (`ruff format --check .` failed on `steps/readme_copy_steps.py:49` with the suite green, 3482 passed) | 671ea5f0 |

## Considered, not moved

| Seed, station or document | Why it stays | Source |
|---|---|---|
| `tracker18 · shukuba · 2026-11-19_build-the-copy-from-disk` | Shape 6, measured: every bar names `readme_copy.py` or a Behave check, both under the product's `.behave`; the close stops any walk where a `Role: Developer` commit changed `.behave`; QA's step never applies to a small change, and where it applies it writes the change's red scenarios, not a harness change that turns them green. So no seat the chain launches can land this station: it is one only the owner can land, and the next move is the owner's act. The work already exists on the branch and passes all four bars, so neither the bar nor the order is wrong. | `<CORE>/doctrine/flow/development_flow.md` line 67 (the close) and line 51 (Stage 1a never runs on a small change); `skills/qa/.claude/skills/red-behaviour/SKILL.md` line 37; the walk's `ended_reason` above; the integrity report's Test evidence (Done-when 1–4 all pass on the branch) |
| `tracker18 · tobiishi · 2026-11-19_build-the-copy-from-disk` (drop) | Not dropped. None of the four grounds holds: the product still has the clone to replace (`grep -n "rev-parse"` on `main`'s `readme_copy.py` prints lines 161 and 162), NFDR § 9 has not moved, the form occurs, and the intake was not halted `multiple-changes`. Its branch is the finished work the owner may land, and a drop would set it down. | `git show main:products/tracker18/.behave/features/readme_copy.py \| grep -n "rev-parse"` → 161, 162; Upstream above |
| `tracker18 · nemawashi · 2026-11-19_behave-readme-scenarios-build-their-own-copy` | Not modified, not un-picked. Its one station is right as cut; the block is the chain's, not the route's, and an un-pick would leave the finished branch with no station to land against. | the row above |
| close of the open station | Not owed: the reached-when does not hold on `main`, where `readme_copy.py` still clones the commit. | the same `grep` on `main` |
| the six seeds in `unpicked/` | No shape found: nothing upstream moved, no work of this unit lands on them, and none names QC-62, Ruff or `readme_copy`. | `grep -rn -i "ruff\|QC-62\|readme_copy\|build-the-copy"` over tracker18's journey, outside its trail and drop folders → only the active seed, its station and the unit |
| NFDR § 9, "The scenario still clones the commit" | No item: the sentence is still true, since nothing landed. It is the Principal Architect's once the branch lands, as the request fences. | the unit's `change_request.md`; the `grep` on `main` above |
| re-run the card | Not owed: a halted unit landed nothing on `main`. | `git log --oneline --grep "merge: 2026-11-19_build-the-copy-from-disk"` → none |
| re-aim count for the open station | Zero: no refine has amended the station or the seed's line for it. | `tracker18 · nemawashi · 2026-11-19_behave-readme-scenarios-build-their-own-copy` (line 41), the one divergence line, written at the route cut, not by a refine |

## Absent

Flow findings, deferred decisions, `Deferred:` lines, corrections owed, the spec's Out of Scope and
the halt report — each stated in `## Read` with why.
