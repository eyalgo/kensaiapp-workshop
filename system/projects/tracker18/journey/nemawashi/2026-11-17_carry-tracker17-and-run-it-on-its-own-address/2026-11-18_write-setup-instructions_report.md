# 宿場 Shukuba refine — `2026-11-18_write-setup-instructions`

*Unit `2026-11-18_write-setup-instructions`, sealed Tobiishi, reviewed 2026-11-18. The key was the
caller's, and it matches the sealed unit the project's PM context names. Station
`2026-11-18_setup-instructions` (root). Seed `2026-11-17_carry-tracker17-and-run-it-on-its-own-address`.*

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | sweep the product's companions | owner | `<CORE>/launchers/product-docs/launcher.sh tracker18` | — | Moves row 2 |
| 2 | close the reached station | Scrum Master | `<CORE>/launchers/skill/launcher.sh shukuba-retire tracker18 2026-11-18_setup-instructions` | — | Considered row 1 |
| 3 | retire a seed | Scrum Master | `<CORE>/launchers/skill/launcher.sh nemawashi-retire tracker18` | 2 | recommendation 2 |
| 4 | cut a seed | Principal PM | none — answered by `nemawashi-refine` after the seed's retire, which writes new product work onto the product's documents for `seeds-from-product-docs` to cut, and cuts work no document should state through `seeds-from-idea` | 3 | recommendation 1 |

The station is the seed's last unticked item, so once it closes the seed is fully walked. The pick
that follows is named by the Principal PM's `nemawashi-refine` after the retire, not here.

## Read

| Artifact | Where | What it said, in a line |
|---|---|---|
| flow findings | `tracker18 · tobiishi · 2026-11-18_write-setup-instructions`, `flow_findings/development-specs.md` | 0 blocking, 1 change-local (a Verified Claims row read off the checker, not run), 0 skill-general; ends with the unit |
| flow findings | the same unit, `flow_findings/development-design.md` | 0 blocking, 3 change-local (three spec rules with no test row; "third from last" should be "second from last"; part 8's address left unpinned); end with the unit, and the code-integrity report confirms the order binds (its *What was reviewed* item 7) |
| flow findings | the same unit, `flow_findings/development-plan.md` | 0 blocking, 3 change-local (two stand-in cases in no divergence entry; CP-50's "runs nothing" has no case; the ten-minute bound held by review); end with the unit (Considered row 4) |
| flow findings | the same unit, `flow_findings/development-content.md` | 0 blocking, 5 change-local (counts as words, a file path in the opening, three claims without a cited rule); record-and-proceed, end with the unit (Considered row 5) |
| flow findings | the same unit, `flow_findings/development-implementation.md` | 0 blocking, 5 change-local, all about how the closing commit's `Language resolution:` and review notes are worded; end with the unit |
| code-integrity report | the same unit, `code-integrity-report.md` | `Integrity: pass`; fixed two runner defects in test code (a scratch left after a failed clone, a deadline overrun); surfaced one record outside its reach, the NFDR § 9 line, which became the companion item (Moves row 2) |
| security report | the same unit, `security-report.md` | `Security: clean`; § *Left for the PM* reads "none", § *Why the run stopped* "none" |
| developer's closing commit | `72ca5e0` | builds part 8 to the order rather than the plan's "third from last" hint; logs the layer-2 test's machine reads in the design, not in its own resolution block |
| deferred decisions | the same unit, `deferred_decisions.md` | entry 1, the README's browser, driver and end-to-end lines, `Owner: none` → the suite seed's `setup-text` station now carries all of it (Moves row 1); entry 2, the README's theme and pause lines, `Owner: none` → no seed can carry it yet, recommended as a cut (recommendation 1) |
| the closing commit's `Deferred:` lines | `72ca5e0` | absent — `git log -1 --format=%B 72ca5e0 \| grep -c '^Deferred:'` prints 0, and the integrity report's *Deferrals* says the same |
| corrections owed | the same unit, `tl_instruction.md` § *Corrections owed while there* | one *Owed outside this change's reach* line, on `nfdr.md` § 9's layer-5 bullet → companion item 3.1 on the architecture companion (Moves row 2) |
| work handed on | the same unit, `change_spec.md` § *Out of Scope* | the README's browser and end-to-end lines → Moves row 1; the theme and pause lines → recommendation 1; Behave in part 8, the tracker's behaviour, tracker17, the carried code, the README's wording and the test's placement only fence and hand nothing on |

## Upstream

`git log --since=2026-11-17T22:31:39+01:00 --name-status -- products/tracker18/docs/` lists three
commits: `d4e20cc` opened the architecture companion, `d3213c5` answered it, and `d8244fb` folded it
into NFDR version 4 (QC-40 now names `uv audit --locked`) and moved the companion to
`docs/trail/architecture/cycle-3.md`. No source this route was cut from moved: the seed cites QC-30 to
QC-35, QC-39, QC-47 to QC-59 and QC-72, not QC-40, and the security report already ran the audit QC-40
now names. Before this run no `*_open_issues.md` was live under `products/tracker18/docs/`; this run
opened `architecture_open_issues.md` (Moves row 2).

## Held

None. `system/logs/chain-tracker18-state.json` reads `"ended": "settled"`, so no chain is in flight, and
`journey/tobiishi/` holds only `trail/`, so no unit is open.

## Moves

| Move | On | Why | Source | Commit |
|---|---|---|---|---|
| modify a seed | `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline` | The unit handed on the README's end-to-end lines with no owner, and the `setup-text` line named only part of them (prerequisites, `safaridriver`, the Linux bound, "the suite commands"), so the driver fetch, the network-off run, the driver cache and what each browser needs now have that station, with the test half it narrows; divergence logged in the seed | the unit's `deferred_decisions.md`, entry 1; `change_spec.md` § Out of Scope, first bullet; `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline` (line 33, before the edit) | `7a5b782` |
| raise a companion item | `products/tracker18/docs/nfdr.md` § 9, through `products/tracker18/docs/architecture_open_issues.md` item 3.1 | § 9 names layer 5 as the only test that reads the machine, and the product now holds a layer-2 test that reads `git`, `/bin/sh`, the system's command directories and `127.0.0.1:8018`; the unit's plan named this record as one it made false and could not edit | `tl_instruction.md` § Corrections owed while there; `nfdr.md` L500-507; occurrence `tests/integration/test_fresh_clone.py:191-192` (the clone) and `:293` (`/bin/sh`); `grep -n "fresh-clone\|fresh clone" products/tracker18/docs/nfdr.md` prints nothing | `c40bf18` |

## Considered, not moved

| Seed, station or document | Why it stays | Source |
|---|---|---|
| `tracker18 · shukuba · 2026-11-18_setup-instructions` | Its reached-when holds now, so its close is owed to the Scrum Master, not made here. Items 1-3: the README's sections run What you need → Making your copy (3 commands, the last `python3 main.py`) → What the start prints (8018, open it in a browser) → Where the saved data is kept → Starting again → Setting saved data aside → Running the tests (`uv sync --locked`, `uv run pytest tests/`) → Running tracker17 beside it (8017, optional), and it names no Selenium, driver, `e2e`, end-to-end, theme, pause or `web/surface`. Items 4-5: the fresh-clone test is in the suite, which passes on main | `grep -n '^#' products/tracker18/README.md` and `grep -n -iE 'selenium\|safaridriver\|e2e\|end-to-end\|theme\|pause\|web/surface\|driver'` (no match) at `2e38d17`; the card's test command in a disposable clone at `2e38d17`: "3471 passed, 2 skipped, 6 warnings in 434.14s"; `close_verdict.md`: "close passed — 13 scenarios passed at ca8e695" |
| `tracker18 · nemawashi · 2026-11-17_carry-tracker17-and-run-it-on-its-own-address` | After the close above every station line is ticked; its retire is the Scrum Master's, recommended rather than made | `tracker18 · nemawashi · 2026-11-17_carry-tracker17-and-run-it-on-its-own-address` (`## Stations — dynamic checklist`: `carry-the-code` ticked, `setup-instructions` the only unticked line) |
| shape 6 on the next unticked station | After the close there is no unticked station on the active seed, so no bar is left to measure where it stands | the same seed's checklist |
| `tracker18 · tobiishi · 2026-11-18_write-setup-instructions`, plan and design coverage findings | CP-50's "runs nothing" with no case, the ten-minute bound held by review and the dropped edge case are change-local gaps in the unit's own tests; the suite passes and no measured failure stands behind them, so no carrier is owed | `flow_findings/development-plan.md` items on CP-50 and CP-53; `flow_findings/development-implementation.md`, the Step 1b edge; the suite run above |
| `products/tracker18/README.md`'s wording findings | Counts as words and a file path in the opening are per-change copy the content audit marked record-and-proceed; a product document only needs reopening where it states something false, and these do not | `flow_findings/development-content.md`, first two items |
| `tracker18 · nemawashi · 2026-11-17_put-the-design-system-on-every-page`, `tracker18 · nemawashi · 2026-11-17_draw-the-board-as-slabs-on-the-stage` | No source either was cut from moved, and the unit handed them nothing | `git log --since=… -- products/tracker18/docs/` above; the unit's `change_spec.md` § Out of Scope |
| `products/tracker18/docs/nfdr.md` QC-40 | NFDR version 4 settled the dependency audit; the security report ran `uv audit --locked` under it, so nothing is left owed | `d8244fb`; the unit's `security-report.md` § Dependency audit |

## Absent

None. Every row of the sealed shape was read; the closing commit's `Deferred:` lines are stated absent
above because there are none.
