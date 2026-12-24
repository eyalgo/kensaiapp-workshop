# 宿場 Shukuba refine — `2026-12-24_move-the-motion-assembly-and-prove-its-two-rules`

*Unit `2026-12-24_move-the-motion-assembly-and-prove-its-two-rules`, sealed Tobiishi, small lane, reviewed 2026-12-24. The caller named the key, and the PM context names the same unit as sealed.
Station `2026-12-08_look-and-read` (root). Seed `2026-12-08_open-a-project-and-see-it-live` (root). Starting commit: 137a0274635bd8fa680fc8afd77f0b7e9d4ce751. Unit commits: `git log 137a0274^1..137a0274^2`.*

The motion controller now sits in a module of its own, and the two motion rules no test would miss now each have a test that fails without them. Both pieces of work the station has carried since the fifth unit are done. The station is not reached: its sign-off is missing and it still has work of its own. The route holds, and the next change can be walked where the station stands.

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | walk the next change | owner | `<CORE>/launchers/walk/launcher.sh ka-desk` | — | Considered row 1; Moves row 1 |
| 2 | the owner's act | owner | none — walk that station yourself, then resume with `<CORE>/launchers/build-idea/launcher.sh ka-desk` | 1 | Considered row 1 |
| 3 | route across projects | Principal PM | none — a `principal-pm:` session, on that recommendation | — | recommendation 1 |
| 4 | cut a seed | Principal PM | none — answered by `nemawashi-refine` after the seed's retire, which writes new product work onto the product's documents for `seeds-from-product-docs` to cut, and cuts work no document should state through `seeds-from-idea` | — | recommendation 2 |
| 5 | drop a seed | Principal PM | none — decided by `nemawashi-refine` after the seed's retire, which runs the drop itself | — | recommendation 3 |

No companion is live and this run raised none, so no sweep is owed. Row 2 is the owner's real-Mac sign-off, the station's last part, after the work row 1 walks. This unit added no test file, so no card re-run is owed by it.

## Read

| Artifact | Where | What it said, in a line |
|---|---|---|
| flow findings | absent — a small-lane unit runs no spec, design or plan step, and the sealed folder holds no `flow_findings/` | — |
| code-integrity report | `code-integrity-report.md` | `Integrity: pass`, lane check small, all six clauses hold. No code bug. It corrected one test assertion that compared Sets of animations by count only (lines 76–96), and measured each new case failing with its rule removed and the base file's 40 cases passing with either rule removed (lines 166–172). Call 2 kept the cases in `tests/ui/motion.test.ts` rather than a file mirroring `controller.ts`, as the PM's request asked (Considered row 3). Raised no candidate seed. |
| security report | `security-report.md` | `Security: reported`. No owner's question. Three left lines, none covered by a record. `system/projects/ka-desk/journey/tobiishi/trail/2026-12-24_move-the-motion-assembly-and-prove-its-two-rules/security-report.md` line 13: uncovered. The bookkeeping tool could read neither audit's output. This is work in the shared core, not in this product: recommendation 1. Line 14: uncovered. The chrono exception holds under the default window. Not raised on the NFDR (Considered row 4). Line 15: uncovered. Neither audit command reads the exception record. Security seed recommended: recommendation 2. Commit read: 137a0274635bd8fa680fc8afd77f0b7e9d4ce751. Judged on: 2026-12-24 — the committer date of the commit read, in UTC. |
| developer's closing commit | c631ac21 | Its divergences are all about the tests' shape: a frame's wait after `finish()` (the first draft passed with the guard removed, and the removal check caught it), the stop table written out rather than hoisted to keep the file at its 800-line budget, and the fill-forwards case run once per stop. It records each rule removed, its case failing, and the rule restored. No case it names could not be made to fail. |
| deferred decisions | absent — the sealed folder holds no `deferred_decisions.md` | — |
| the closing commit's `Deferred:` lines | c631ac21 | absent — `git show -s --format=%B c631ac21 \| grep -c '^Deferred:'` prints 0, and the integrity report says the same (lines 40–43). |
| corrections owed | absent — the unit has neither `change_design.md` nor `tl_instruction.md` (`review_result.md` lines 21–24) | — |
| work handed on | absent — a small-lane unit has no `change_spec.md`. The request's own fence (`change_request.md` lines 52–55) names item 8's reflow and typefaces, the ledger and line-rise rule evidence, QC-36's warn lines, the panel remarks and the sign-off as the station's own, and the station already carries each (Moves row 1). | — |

## Upstream

`git log --oneline e444ecaf..137a0274 -- products/ka-desk/docs` prints nothing: no product document moved since this seed's last review. Since the seed was first committed, the moves are those the earlier reviews list (DESIGN v8, SDD v11, NFDR v14), all folded.

No live `*_open_issues.md` exists: `ls products/ka-desk/docs/*_open_issues.md` matches nothing.

## Held

None. The document chain's state reads `ended: settled` and `pending: null` (`system/logs/chain-ka-desk-state.json`). The walk's state names only this review, its `refine` step, pending (`system/logs/chain-walk-ka-desk-state.json`), and no change chain state file exists. No change unit is open. The one folder at the root of the project's tobiishi folder, `2026-12-08_add-an-instance-on-first-use`, holds only an untracked `halt_report.md`, and that unit is sealed in the trail.

## Moves

| Move | On | Why | Source | Commit |
|---|---|---|---|---|
| modify a station | `ka-desk · shukuba · 2026-12-08_look-and-read` | Every note since the fifth unit lists the motion assembly in `index.ts` and the two motion-rule tests as still owed, and both are now on `main`. A new dated note says so and lists what stays the station's own, so the next change does not open the same work again. The reached-when is unchanged, so this is not a re-aim. | `products/ka-desk/web/src/motion/index.ts:3-5`; `products/ka-desk/web/tests/ui/motion.test.ts:191`, `:228`; `products/ka-desk/web/src/motion/effects.ts:29`; `products/ka-desk/web/src/motion/ambient.ts:83`; `code-integrity-report.md:166-172`; `close_verdict.md` (close passed, macOS guest, 219 scenarios) | f7becd72 |

## Considered, not moved

| Seed, station or document | Why it stays | Source |
|---|---|---|
| `ka-desk · shukuba · 2026-12-08_look-and-read` | Not reached. Its sign-off is missing, and these are still to be built: item 8's narrow and 200% reflow and offline typefaces, the rule-discrimination evidence for the ledger and line-rise rules, QC-36's warn lines and the panel remarks. Not parked: everything still owed is this station's own work, so the next change can be walked where it stands (shape 6). Its bar was re-aimed once, on 2026-12-10, and not in this run, so asking the owner whether the station is done is not owed yet. | `ka-desk · shukuba · 2026-12-08_look-and-read` (line 73, Sign-off); `products/ka-desk/docs/SDD.md:331` (S-1) |
| `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`, and the three candidates in `unpicked/` | Its one station line still names what the station must reach. The candidates' order and their dependence on this seed are unchanged: no journey commit touched them since the last review. `name-the-look-and-read-check-in-the-ci-obligation` is still finished work in the pool (recommendation 3). | `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live` (line 21); `git log --oneline e444ecaf..137a0274 -- system/projects/ka-desk/journey/nemawashi` prints only this seed's last refine report (2dab4de2) |
| where the motion tests live (integrity Call 2) | The request put the cases in `tests/ui/motion.test.ts`, which imports the area's unchanged public surface, and the moved-tests check listed nothing. The PM holds that reading, so no rename is owed. | `code-integrity-report.md:128-139`; `change_request.md:25-28` |
| `products/ka-desk/docs/nfdr.md` QC-23 — the default window (security line 14) | No item. The NFDR names no window on purpose, and RN-30 records the owner's ruling that the default decides it. The exception holds to 2026-12-30, and its upkeep row is due that day. | `products/ka-desk/docs/nfdr.md:1033`; `security-report.md:50`; `system/upkeep.md:7` |
| the project card's test gate | The unit's merge added no test file to the product: its only added file is `web/src/motion/controller.ts`. The two new cases sit in `tests/ui/motion.test.ts`, which the card's `vitest run` covers. | `git diff --name-only --diff-filter=A 137a0274^1 137a0274 -- products/ka-desk`; `system/projects/ka-desk/project.md:10` |
| `products/ka-desk/docs/threats.md` | The threats file states its trust boundaries and its threat classes, so no item asking for them is owed. A part holding `None.` is the product's decision. | `products/ka-desk/docs/threats.md:7-7` names a trust boundary; `products/ka-desk/docs/threats.md:20-20` names a threat class |

## Absent

- Flow findings — a small-lane unit produces none.
- `deferred_decisions.md` — not in the sealed folder.
- `halt_report.md` — a sealed unit produces none.
- The closing commit's `Deferred:` lines — none in c631ac21.
- Corrections owed — no design and no plan.
- Work handed on — no `change_spec.md`.
- This review ran no suite of its own. The close ran the whole suite in the macOS guest, and it passed at f28cc82 (`close_verdict.md`).
