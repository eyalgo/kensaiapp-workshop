# 宿場 Shukuba refine — `2026-12-25_stand-the-left-column-straight`

*Unit `2026-12-25_stand-the-left-column-straight`, halted Tobiishi, small lane, reviewed 2026-12-25. The caller named the key.
Station `2026-12-08_look-and-read` (root). Seed `2026-12-08_open-a-project-and-see-it-live` (root). Starting commit: b8159aa5ac27f17aaea876b500cec647140466d7. Unit commits: `git log main..2026-12-25_stand-the-left-column-straight`, seven, tip 7c3e22bd.*

The unit built the straight left column and its reviews passed it, but it cannot merge. Its request told the developer to edit the Behave scenarios, which only QA may change, and the close refused the branch for it. The left column is still owed on this station.

This refine did not drop the unit, because none of its four grounds for a drop holds (Considered row 1). The PM drops it straight after this report, by running `tobiishi-drop` directly, and then opens the left-column work again on a lane that runs QA's step. The owner approved both on 2026-12-25. The walk in row 1 below is meant for that new change.

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | walk the next change | owner | `<CORE>/launchers/walk/launcher.sh ka-desk` | — | Moves row 1 |
| 2 | the owner's act | owner | none — walk that station yourself, then resume with `<CORE>/launchers/build-idea/launcher.sh ka-desk` | 1 | Considered row 2 |
| 3 | route across projects | Principal PM | none — a `principal-pm:` session, on that recommendation | — | recommendation 1 |
| 4 | route across projects | Principal PM | none — a `principal-pm:` session, on that recommendation | — | recommendation 2 |
| 5 | cut a seed | Principal PM | none — answered by `nemawashi-refine` after the seed's retire, which writes new product work onto the product's documents for `seeds-from-product-docs` to cut, and cuts work no document should state through `seeds-from-idea` | — | recommendation 3 |
| 6 | cut a seed | Principal PM | none — answered by `nemawashi-refine` after the seed's retire, which writes new product work onto the product's documents for `seeds-from-product-docs` to cut, and cuts work no document should state through `seeds-from-idea` | — | recommendation 4 |
| 7 | drop a seed | Principal PM | none — decided by `nemawashi-refine` after the seed's retire, which runs the drop itself | — | recommendation 5 |

Row 2 is the station's sign-off. It comes after the left column and after the finished steps' blue stones, which take a change of their own.

## Read

| Artifact | Where | What it said, in a line |
|---|---|---|
| flow findings | absent — the small lane runs no audit, and the branch holds no `flow_findings/` | — |
| the halt | `system/logs/chain-walk-ka-desk-state.json`, `ended: halted` and `ended_reason` | `close-refused — the scenario folder is QA's to change, and the developer changed it in 6a8fa49`. The walk's history reads `red-behaviour passed — Lane: small`, so QA was never launched. |
| code-integrity report | `code-integrity-report.md`, on the unit's branch | `Integrity: pass`, `Lane check: small`. No issue, no test added. It ran the three changed tests against the old stylesheet and each failed there and passed on the branch. It did not notice that the close would refuse the branch. |
| security report | `security-report.md`, on the unit's branch | `Security: reported`. No owner's question. Three left lines, none covered by a record. `security-report.md` line 13: uncovered. The bookkeeping tool could read neither audit's output; this is work in the shared core: recommendation 2. Line 14: uncovered. The chrono exception holds under the default window; not raised on the NFDR (Considered row 5). Line 15: uncovered. Neither audit command reads the exception record. Security seed recommended: recommendation 3. Commit read: b8159aa5ac27f17aaea876b500cec647140466d7. Judged on: 2026-12-25 — the committer date of the commit read, in UTC. |
| developer's closing commit | 754a79ce | All eight items of the request built. It did not run the three tests against the old stylesheet itself (the integrity review did). It ran two Behave features, not all. One failure in the import-cycle test on an earlier run did not come back on the next full run, and it read that as a timing flake (Considered row 4). |
| deferred decisions | absent — the branch holds no `deferred_decisions.md` | — |
| the closing commit's `Deferred:` lines | absent — 754a79ce holds no line beginning `Deferred:` | — |
| corrections owed | absent — the small lane writes no `change_design.md` and no `tl_instruction.md`, and the branch holds neither | — |
| work handed on | absent — the small lane writes no `change_spec.md` | — |

## Upstream

Since the last review of this seed (e1a8db0f), one document moved. `products/ka-desk/docs/DESIGN.md` is now version 12, Settled (b295a88b). It says how a header plate's boundary holds where the scene's ink lines cross behind it (RN-17), with no change to what is drawn. RN-16, that no panel column turns, stands unchanged. The design companion is folded and gone, and no `*_open_issues.md` is live under `products/ka-desk/docs/`. The earlier movements since the seed was cut are in the earlier reports beside this one.

## Held

None. The document chain's state reads `ended: settled` and `pending: null` (`system/logs/chain-ka-desk-state.json`). The walk's state reads `ended: halted` (`system/logs/chain-walk-ka-desk-state.json`). The halted unit under review holds neither its station nor its seed, and no other change unit is open: the one other folder at the root of the project's tobiishi folder, `2026-12-08_add-an-instance-on-first-use`, is untracked and holds a halt report and no change request.

## Moves

| Move | On | Why | Source | Commit |
|---|---|---|---|---|
| modify a station | `ka-desk · shukuba · 2026-12-08_look-and-read` | A new dated note says the left column is still owed, that a third test pins the old turn, and that every scenario edit is QA's, so the next unit walks a lane that runs QA's step. It also says the header outline item is settled by `DESIGN.md` version 12, where the earlier note still pointed at its companion. The reached-when is unchanged, so this is not a re-aim. | 6a8fa49c; `products/ka-desk/web/src/style.css:840` on `main` (`transform: perspective(1400px) rotateY(5deg)`); `products/ka-desk/web/tests/ui/frame.test.ts:199`; `products/ka-desk/docs/DESIGN.md:400`, RN-16, RN-17; `<CORE>/tools/chain_development.py` `close_refusal` | daf647f6 |

## Considered, not moved

| Seed, station or document | Why it stays | Source |
|---|---|---|
| `ka-desk · tobiishi · 2026-12-25_stand-the-left-column-straight` | Not dropped by this refine. A refine drops a halted unit on one of four grounds, and none holds: the product still needs the change, `DESIGN.md` still asks for it, the turned column is there on `main`, and it is one change, not several. The unit is dead for a fifth reason those grounds do not name: the refused commit stays on the branch, so neither a re-run nor a new lane label gets it past the close. `tobiishi-drop` itself takes abandoned work with the PM's reason, so the PM runs it directly after this report. | `<CORE>/../skills/pm/.claude/skills/shukuba-refine/prompts/rich.md` § *The six moves*, move 6; `<CORE>/../skills/pm/.claude/skills/tobiishi-drop/SKILL.md`, its *Use when*; `docs/findings/2026-12-25_a-small-change-that-edits-the-scenarios-can-never-close.md` |
| `ka-desk · shukuba · 2026-12-08_look-and-read` | Not reached: the left column, the blue stones and the owner's sign-off are all still owed. Not parked: the work can be walked where it stands. Its bar was re-aimed once, on 2026-12-10, so asking the owner whether the station is done is not owed. No reached verdict is written. | `ka-desk · shukuba · 2026-12-08_look-and-read` (its `## Sign-off`, `*None yet.*`); `products/ka-desk/web/src/style.css:840` |
| `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`, and the three candidates in `unpicked/` | None of them states a fact this run found changed. | `grep -rn "DESIGN_open_issues\|left column"` over the seed and `unpicked/` prints nothing |
| the import-cycle test's one failure | No move. It failed once and passed on the next full run, and the record keeps no output of the failure, so there is nothing to cite. The next change's close runs that test again. | 754a79ce, its Developer Review Notes |
| `products/ka-desk/docs/nfdr.md` QC-23 — the default window (security line 14) | No item. The NFDR names no window on purpose. The exception holds to 2026-12-30, and its upkeep row is due that day. | `products/ka-desk/docs/nfdr.md:326-333`; `system/upkeep.md:7` |
| `products/ka-desk/docs/threats.md` | The threats file states its trust boundaries and its threat classes, so no item asking for them is owed. A part holding `None.` is the product's decision. | `products/ka-desk/docs/threats.md:7-16` names a trust boundary; `products/ka-desk/docs/threats.md:20-27` names a threat class |

## Absent

- `halt_report.md` — in none of the four places. The close refused the branch itself and wrote no report, so the reason is read from the walk's state file.
- `flow_findings/`, `deferred_decisions.md`, `change_spec.md`, `change_design.md`, `tl_instruction.md` — the small lane produces none.
- This review ran no suite. The close refused before running any test, so the whole suite was never run on this branch.
