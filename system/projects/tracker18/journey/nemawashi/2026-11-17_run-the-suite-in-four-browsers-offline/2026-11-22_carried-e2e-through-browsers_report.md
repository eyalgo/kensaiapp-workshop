# 宿場 Shukuba refine — `2026-11-22_carried-e2e-through-browsers`

*Unit `2026-11-22_carried-e2e-through-browsers`, halted Tobiishi, reviewed 2026-11-23. The caller named the
key. `CONTEXT_PM.md` names the same key with status `Open`, and the walk state reads `ended: halted`,
reason "stopped at implementation: red-suite". Station `2026-11-22_carried-e2e-through-browsers` (root).
Seed `2026-11-17_run-the-suite-in-four-browsers-offline`.*

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | walk the next change | owner | `<CORE>/launchers/walk/launcher.sh tracker18` | — | Considered rows 1 and 2 |

The change to walk is this same unit, still open. Its red is its own: Safari fails 15 of its 16 tests,
and Chrome, Firefox and the rest of the suite pass. That is work for the harness's reads and waits in
Safari, which is this station's own work. It does not call for a new route or a drop. The developer's last
closing marker (`fc461c75`) says `Suite: red`, so a walk that only reads that marker meets the same red.
What clears it is a development run that makes the harness work in Safari (Considered row 2).

## Read

| Artifact | Where | What it said, in a line |
|---|---|---|
| flow findings | absent — the walk stopped at `development-implementation`, before any audit ran. `git ls-tree -r --name-only 2026-11-22_carried-e2e-through-browsers` lists no `flow_findings/` in the unit's folder | none |
| code-integrity report | absent — the walk stopped before `development-code-integrity` (the walk state's `history` ends "launched repair") | none |
| security report | absent — the walk stopped before `development-security` | none |
| the halt report | absent — none of the places `DiskReader.halt_report` looks holds `halt_report.md`: the branch's unit folder, its `trail/` folder, the unit folder on `main`, `journey/tobiishi/` and the instance root | the walk state's `ended_reason` stands in for it: "stopped at implementation: red-suite". The `dependency-repair` run it launched wrote no repair report, so the walk halted |
| developer's closing commit | `fc461c75`, which re-closes after `41936cd9`. It came from a development run started at 02:16 UTC on 2026-11-23, after the walk had halted | all 13 tasks landed. The tracker's code, `images/`, the manifests and `test_smoke.py` are unchanged. 50 ids are collected, 16 each for `chrome`, `firefox` and `safari` and 2 with no browser id, and only the one left-out name differs from tracker17. Suite red: 35 passed and 15 failed in `tests/e2e/`, all Safari. Finding 1: Safari's navigation entry carries no response status, so `test_the_browser_opens_the_unreadable_page_without_controls[safari]` reads `None` where it expects 503. Finding 2: pressing Enter on Save in `test_browser_edit_controls_and_keyboard_focus[safari]` gives no new page within 15 s (`test_tasks.py:147`). Finding 3: 13 more Safari ids fail with the same timeout in a Safari-only run and mostly pass in a full run, so they vary from run to run. The developer did not find whether Safari or the harness's page-replaced wait (`tests/e2e/drivers.py`, `_replaced_and_loaded`) causes them. Its divergences: a renamed layer-2 test file, `NoPortForTracker`, a monkeypatched stop bound, `role()` limited to button and link, an unconverted `WebDriverException`, Chrome's replaced-node answer counted as a replaced page (`83fefc46`), and `test_e2e_without_runtime.py`'s error count widened (`dfa965e7`) |
| deferred decisions | `deferred_decisions.md` on the branch | two entries, both `Owner: none — for shukuba-refine`. (1) The not-found page's display controls. FDR R-152, R-172 and R-175 already have carriers: the `the-control` line of `tracker18 · nemawashi · 2026-11-18_add-long-motion-and-the-pause-control` (line 32) and the theme control in `tracker18 · nemawashi · 2026-11-18_add-night-and-day-themes` (line 7) both say "every page but the unreadable-data page". The part with no owner, an end-to-end test of the not-found page's 404 and links, now has one (Moves row 1). (2) The surface's stylesheets in place of `/style.css`, QC-69's first clause and R-144. That part was already carried by `pages-in-the-system` in `tracker18 · nemawashi · 2026-11-17_put-the-design-system-on-every-page`, but the line did not say that the carried unreadable-data test reads `/style.css`. It now does (Moves row 1) |
| the closing commit's `Deferred:` lines | `fc461c75` | absent: no line of its body begins `Deferred:`. Its fifteen `Failing:` lines are read as Considered row 2 |
| corrections owed | branch `tl_instruction.md` § *Corrections owed while there*. `change_design.md` reads `**Needs a plan:** yes` | eight in-reach lines are the unit's own, made as its notes say. There are two *Owed outside this change's reach* lines, QC-11's *Checked by* lines and ADR-0008 / SDD § 4 TS-1's "runs every test once in Chrome, once in Firefox, and once in Safari". Neither is false yet, because the halted unit landed nothing on `main` (Considered row 4) |
| work handed on | branch `change_spec.md` § *Out of Scope* | the page-requests test and the network-off run are on `network-off-run` (line 51), and the README text is on `setup-text` (line 52). tracker17's other e2e files and the surface's tests belong to their slices' seeds and are fences. The not-found end-to-end check and the `/style.css` move are now on the design-system seed (Moves row 1). CONTENT's "board" wording is fenced to SDD § 6 S-1 `first-board`, which builds the board, so nothing is handed on |

## Upstream

`git log --since=2026-11-17T22:31:39+01:00 --oneline -- products/tracker18/docs/` gives 98 commits since
the seed was first committed. Earlier reviews of this seed read them up to `293284ef`. Since that review
(`git log --since=2026-11-22T21:37 -- products/tracker18/docs/`), only `256c0741` and `993c61c3` moved
anything: NFDR version 25 dates the Safari readings in § 9 and closes the architecture companion. This
station's bars rest on SDD § 6 `first-board` *Command* ("Both suites pass, in every supported browser",
`products/tracker18/docs/SDD.md:836`) and NFDR QC-74 and QC-82 (`products/tracker18/docs/nfdr.md:255`, `:549`),
and neither moved. Live `*_open_issues.md` under `products/tracker18/docs/`: none
(`find products/tracker18/docs -name '*_open_issues*'` prints nothing).

## Held

None. `system/logs/chain-tracker18-state.json` reads `ended: settled`, `pending: null`, so no chain is in
flight. `chain-change-tracker18-state.json` does not exist. The only open unit is the one under review,
which holds neither its own station nor its seed.

## Moves

| Move | On | Why | Source | Commit |
|---|---|---|---|---|
| modify a seed | `tracker18 · nemawashi · 2026-11-17_put-the-design-system-on-every-page`, `pages-in-the-system` (line 30) and `states-and-conditions` (line 32), plus a divergence line (line 16) | this unit handed on two pieces of work with no owner. Without its not-found test, tracker18 has no end-to-end check of that page's 404 and links back. The one carried test that reads a stylesheet reads tracker17's `/style.css`, which QC-69 and R-144 retire. This seed draws both pages and moves the stylesheets, so the work lands on its lines rather than waiting for the controls | both entries of branch `deferred_decisions.md`; branch `change_spec.md` § *Out of Scope* (CP-761, CP-766); `products/tracker18/web/pages.py:72` links `/style.css`; branch `tests/e2e/test_unreadable_data.py:47` reads it; `products/tracker17/tests/e2e/test_first_project.py:202` is the test left out | `3fa2db97` |

## Considered, not moved

| Seed, station or document | Why it stays | Source |
|---|---|---|
| the halted unit `tracker18 · tobiishi · 2026-11-22_carried-e2e-through-browsers` | not dropped. None of the four grounds holds: the product still has the four tracker17 files to carry, SDD § 6 `first-board` still asks for them in every supported browser, the form occurs, and the spec did not halt `multiple-changes`. The halt needs a fix and a re-run, which is not a drop | `products/tracker18/docs/SDD.md:836`; `ls products/tracker17/tests/e2e` lists the four files; the walk state's `ended_reason` |
| `tracker18 · shukuba · 2026-11-22_carried-e2e-through-browsers`, bar 4 | not reached, and reachable where it stands (shape 6). Bar 4 rests on SDD § 6 `first-board` *Command*, "Both suites pass, in every supported browser". That needs two things. The harness has to read and wait in Safari, which is this station's own work: its *What it is* gives `DrivenBrowser` and its seam "what the tests need to click, type, read and wait". The tracker has to behave in Safari as tracker17's tests assert, which no record shows to be false. Finding 1 is the harness reading the status from Safari's navigation entry, which Safari leaves without a status. Finding 3 varies from run to run with the harness unchanged. Neither is the tracker. Finding 2's cause is not measured. If it turns out to be the tracker, the guardrail already says it is surfaced, not fixed here, and that would be a later review's shape 4. Its re-aims number one, the refine of 2026-11-20, so no owner's-act row is owed | `fc461c75` body, Findings 1 to 3 and "Not verified: why Safari's waits time out"; `tracker18 · shukuba · 2026-11-22_carried-e2e-through-browsers` (line 7, line 14, line 21); `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline` (line 25). Not re-measured in this run, because the Safari leg needs a full end-to-end run on the owner's Mac and the branch tip is still `fc461c75` |
| the same station, bars 1, 2, 3 and 5 | bars 1 to 3 hold on the branch, by the developer's task 13 review: four files, one name left out with CP-766, no driver name in a carried file, and 16 ids for each browser plus 2. Bar 5 fails with bar 4, because the card's `Test command:` ends with the `tests/e2e/` run. Bar 2's grep, read as written, also lists the unchanged `test_smoke.py`, whose docstring says "passes no Selenium type". The developer recorded this as the plan's own contradiction. Bar 2's `--include='test_*.py'` covers `test_smoke.py`, which predates this station and which the guardrail forbids changing, so bar 2 cannot pass as written. That is a shape 6 question. It is left for the review after the seal, because a re-aim now would put the station at two re-aims for a one-word reading, and the station's close reads it then | `10cfb098` body; `fc461c75` body, "Task 13 review (lane c)"; `tracker18 · shukuba · 2026-11-22_carried-e2e-through-browsers` (line 12, line 22) |
| QC-11 and ADR-0008 / SDD § 4 TS-1, the two *Owed outside this change's reach* lines | no companion item yet. Each goes false only when the carried files land on `main`, and the halted unit landed nothing. On `main`, `tests/e2e/` holds only the smoke test, which runs once in each browser, and no carried module exists to be named in a *Checked by* line. The review after the seal reads them again | branch `tl_instruction.md` § *Corrections owed while there*, the last two lines; `products/tracker18/docs/SDD.md:561`; `products/tracker18/domain/projects.py:14`, `domain/tasks.py:18` |
| `network-off-run` and `setup-text` (lines 51, 52) | sources unchanged since the last review. NFDR version 25 moved only § 9's dated Safari readings, which neither line reads | `993c61c3` |
| the other seeds in `unpicked/` | not touched. The two control seeds already carry the not-found page's controls. `draw-the-board-as-slabs-on-the-stage` builds the board that CONTENT's "board" wording waits on | `tracker18 · nemawashi · 2026-11-18_add-long-motion-and-the-pause-control` (line 32); `tracker18 · nemawashi · 2026-11-18_add-night-and-day-themes` (line 7) |
| re-run the card | no row. A halted unit landed nothing on `main`, and the card already ends with the `tests/e2e/` run | `system/projects/tracker18/project.md` **Test command** |

## Absent

Flow findings, the code-integrity report, the security report and the halt report are absent, for the
reasons in § Read. The closing commit has no `Deferred:` lines.
