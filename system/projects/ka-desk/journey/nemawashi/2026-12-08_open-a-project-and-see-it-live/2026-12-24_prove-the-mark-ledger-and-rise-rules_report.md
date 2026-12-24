# 宿場 Shukuba refine — `2026-12-24_prove-the-mark-ledger-and-rise-rules`

*Unit `2026-12-24_prove-the-mark-ledger-and-rise-rules`, sealed Tobiishi, small lane, reviewed 2026-12-24. The caller named the key, and the PM context names the same unit as sealed.
Station `2026-12-08_look-and-read` (root). Seed `2026-12-08_open-a-project-and-see-it-live` (root). Starting commit: dabe3abb1b0c1982914c51040d52f0c5eba27156. Unit commits: `git log dabe3abb^1..dabe3abb^2`.*

Each of the nine change-mark rules now has a test that fails when that rule alone is removed. Eight already had one on `main`; the unit added the ninth, for mark keys counting on across a project switch. The station has carried this proof gap since 2026-12-14, and it is now closed. The station is not reached: its sign-off is missing and it still has work of its own. The route holds, and the next change can be walked where the station stands.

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
| code-integrity report | `code-integrity-report.md` | `Integrity: pass`, lane check small, all six clauses hold, no issues. It re-ran every removal itself and each rule turned a case red (lines 82–96); it split rule 1 into its folder and name halves and each is caught. It added and fixed no test. Two calls are the PM's (Considered rows 3 and 4). Raised no candidate seed. |
| security report | `security-report.md` | `Security: reported`. No owner's question (`## Why the run stopped` reads none). Two left lines, none covered by a record. `system/projects/ka-desk/journey/tobiishi/trail/2026-12-24_prove-the-mark-ledger-and-rise-rules/security-report.md` line 13: uncovered. The bookkeeping tool could read neither audit's output. This is work in the shared core, not in this product: recommendation 1. Line 14: uncovered. Neither audit command reads the exception record. Security seed recommended: recommendation 2. Commit read: dabe3abb1b0c1982914c51040d52f0c5eba27156. Judged on: 2026-12-24 — the committer date of the commit read, in UTC. |
| developer's closing commit | e91cd657 | It measured each rule by removing it alone on `main`'s code, added a case only where the suite stayed green (rule 2), and records every removal, the cases that failed and the rule restored. One note misreads the request as leaving open whether existing cases are named; the integrity review found the work matches the request (`code-integrity-report.md` lines 49–52). No case it names could not be made to fail. |
| deferred decisions | absent — the sealed folder holds no `deferred_decisions.md` | — |
| the closing commit's `Deferred:` lines | e91cd657 | absent — `git log -1 --format=%B e91cd657` holds no line beginning `Deferred:`, and the integrity report says the same (lines 38–41). |
| corrections owed | absent — the unit has neither `change_design.md` nor `tl_instruction.md` (`review_result.md` lines 27–30) | — |
| work handed on | absent — a small-lane unit has no `change_spec.md`. The request's own fence (`change_request.md` line 39) names the panel remarks, the sign-off, item 8's reflow and typefaces and QC-36's warn lines as the station's own, and the station already carries each (Moves row 1). | — |

## Upstream

`git log --oneline 137a0274..dabe3abb -- products/ka-desk/docs` prints nothing: no product document moved since this seed's last review. Since the seed was first committed, the moves are those the earlier reviews list (DESIGN v8, SDD v11, NFDR v14), all folded.

No live `*_open_issues.md` exists: `ls products/ka-desk/docs/*_open_issues.md` matches nothing.

## Held

None. The document chain's state reads `ended: settled` and `pending: null` (`system/logs/chain-ka-desk-state.json`). The walk's state names only this review, its `refine` step, pending (`system/logs/chain-walk-ka-desk-state.json`), and no change chain state file exists. No change unit is open. The one folder at the root of the project's tobiishi folder, `2026-12-08_add-an-instance-on-first-use`, holds only an untracked `halt_report.md`, and that unit is sealed in the trail.

## Moves

| Move | On | Why | Source | Commit |
|---|---|---|---|---|
| modify a station | `ka-desk · shukuba · 2026-12-08_look-and-read` | Every note since 2026-12-14 lists the rule-discrimination evidence for the ledger and line-rise rules as still owed, and it is now on `main`. A new dated note says so and lists what stays the station's own, so the next change does not open the same work again. The reached-when is unchanged, so this is not a re-aim. | `products/ka-desk/crates/ka-desk-core/src/domain/change_marks/tests.rs:379`; `products/ka-desk/web/src/view/project-view.ts:135`, `:143`, `:208`, `:230`; `code-integrity-report.md:82-96`; `close_verdict.md` (close passed, macOS guest, 219 scenarios) | d9c215c3 |

## Considered, not moved

| Seed, station or document | Why it stays | Source |
|---|---|---|
| `ka-desk · shukuba · 2026-12-08_look-and-read` | Not reached. Its sign-off is missing, and these are still to be built: item 8's narrow and 200% reflow and offline typefaces, QC-36's warn lines and the panel remarks. Not parked: everything still owed is this station's own work, so the next change can be walked where it stands (shape 6). Its bar was re-aimed once, on 2026-12-10, and not in this run, so asking the owner whether the station is done is not owed yet. | `ka-desk · shukuba · 2026-12-08_look-and-read` (line 75, Sign-off); `products/ka-desk/docs/SDD.md:325` (S-1) |
| `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`, and the three candidates in `unpicked/` | Its one station line still names what the station must reach. The candidates' order and their dependence on this seed are unchanged: no journey commit touched them since the last review. `name-the-look-and-read-check-in-the-ci-obligation` is still finished work in the pool: QC-45 names `tests/e2e/look-and-read.spec.ts` (recommendation 3). | `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live` (line 21); `git log --oneline 137a0274..dabe3abb -- system/projects/ka-desk/journey/nemawashi` prints only this seed's last refine report (cec0c483); `products/ka-desk/docs/nfdr.md:750` |
| the request's line numbers in `project-view.ts` (integrity Call 1) | The request gave lines 132–133 and 140 where the code stands at 135 and 143. It named each place by its expression too, and the code there is as described, so lane clause 3 held. The PM takes reading (b): a drifted pointer, not a false premise. The station's new note cites the lines as they now stand. | `code-integrity-report.md:124-135`; `products/ka-desk/web/src/view/project-view.ts:135`, `:143` |
| one case proving two rules (integrity Call 2) | Rules 7 and 8, and rule 9's two places, are each told apart by the same two cases. The request asked for a case that fails when that rule alone is removed, not a case unique to each rule, so the PM takes reading (b) and no further case is owed. | `code-integrity-report.md:136-145`; `change_request.md:31` |
| the project card's test gate | The unit's merge added no file to the product: its one case sits in `change_marks/tests.rs`, which the card's `cargo test -p ka-desk-core` covers. | `git diff --name-only --diff-filter=A dabe3abb^1 dabe3abb -- products/ka-desk` prints nothing; `system/projects/ka-desk/project.md:10` |
| `products/ka-desk/docs/threats.md` | The threats file states its trust boundaries and its threat classes, so no item asking for them is owed. A part holding `None.` is the product's decision. | `products/ka-desk/docs/threats.md:7-7` names a trust boundary; `products/ka-desk/docs/threats.md:20-20` names a threat class |

## Absent

- Flow findings — a small-lane unit produces none.
- `deferred_decisions.md` — not in the sealed folder.
- `halt_report.md` — a sealed unit produces none.
- The closing commit's `Deferred:` lines — none in e91cd657.
- Corrections owed — no design and no plan.
- Work handed on — no `change_spec.md`.
- This review ran no suite of its own. The close ran the whole suite in the macOS guest, and it passed at e3ac183 (`close_verdict.md`).
