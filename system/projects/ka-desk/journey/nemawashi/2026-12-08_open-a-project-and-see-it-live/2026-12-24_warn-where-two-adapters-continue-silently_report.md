# 宿場 Shukuba refine — `2026-12-24_warn-where-two-adapters-continue-silently`

*Unit `2026-12-24_warn-where-two-adapters-continue-silently`, sealed Tobiishi, small lane, reviewed 2026-12-24. The caller named the key, and the PM context names the same unit as sealed.
Station `2026-12-08_look-and-read` (root). Seed `2026-12-08_open-a-project-and-see-it-live` (root). Starting commit: c881a780446998ac38625e5b2ca2d43f43c36ea4. Unit commits: `git log c881a780^1..c881a780^2`.*

The two adapters that continued past a failure without a word now write QC-36's `warn` line, so every failure ka-desk continues past leaves a line in the Mac's log. The station has carried this work since 2026-12-10, and it is now closed. Item 8's reflow and offline typefaces were already held by tests. The station is not reached: the owner's remarks on the panels and the owner's real-Mac sign-off remain. The integrity review left one defect too big for the branch, a hand-written log double across seven test files, which is a seed to cut (recommendation 3).

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | walk the next change | owner | `<CORE>/launchers/walk/launcher.sh ka-desk` | — | Considered row 1; Moves row 1 |
| 2 | the owner's act | owner | none — walk that station yourself, then resume with `<CORE>/launchers/build-idea/launcher.sh ka-desk` | 1 | Considered row 1 |
| 3 | route across projects | Principal PM | none — a `principal-pm:` session, on that recommendation | — | recommendation 1 |
| 4 | cut a seed | Principal PM | none — answered by `nemawashi-refine` after the seed's retire, which writes new product work onto the product's documents for `seeds-from-product-docs` to cut, and cuts work no document should state through `seeds-from-idea` | — | recommendation 2 |
| 5 | cut a seed | Principal PM | none — answered by `nemawashi-refine` after the seed's retire, which writes new product work onto the product's documents for `seeds-from-product-docs` to cut, and cuts work no document should state through `seeds-from-idea` | — | recommendation 3 |
| 6 | drop a seed | Principal PM | none — decided by `nemawashi-refine` after the seed's retire, which runs the drop itself | — | recommendation 4 |

No companion is live and this run raised none, so no sweep is owed. Row 1 walks the owner's remarks on the panels; row 2 is the owner's real-Mac sign-off, the station's last part. This unit added no test file, so no card re-run is owed by it.

## Read

| Artifact | Where | What it said, in a line |
|---|---|---|
| flow findings | absent — a small-lane unit runs no spec, design or plan step, and the sealed folder holds no `flow_findings/` | — |
| code-integrity report | `code-integrity-report.md` | `Integrity: pass`, lane check small, all six clauses hold, no bug in the code. It replaced a hand-written log double in the layer-1 file with `MockLog` and added a worked example on `InstanceCoreFiles::new`; each new test went red with the warnings removed (line 35). It handed the PM one defect found while walking, too big for the branch: `RecordingLog` in `tests/common/mod.rs`, hand-written for a stateless port with no contract suite, used 37 times across seven test files (line 59). Routed to recommendation 3. |
| security report | `security-report.md` | `Security: reported`. No owner's question (`## Why the run stopped` reads none). Two left lines, none covered by a record. `system/projects/ka-desk/journey/tobiishi/trail/2026-12-24_warn-where-two-adapters-continue-silently/security-report.md` line 13: uncovered. The bookkeeping tool could read neither audit's output. This is work in the shared core, not in this product: recommendation 1. Line 14: uncovered. Neither audit command reads the exception record. Security seed recommended: recommendation 2. Commit read: c881a780446998ac38625e5b2ca2d43f43c36ea4. Judged on: 2026-12-24 — the committer date of the commit read, in UTC. |
| developer's closing commit | 3a9cb4e6 | Its notes: the struct's derives dropped because an `Arc<dyn Log>` field allows none of them; a local `RecordingLog` in the unit test file, which the integrity review replaced with `MockLog`; a `quiet()` helper so earlier cases change only in how they build the adapter. No case it names could not be made to fail. |
| deferred decisions | absent — the sealed folder holds no `deferred_decisions.md` | — |
| the closing commit's `Deferred:` lines | 3a9cb4e6 | absent — `git log -1 --format=%B 3a9cb4e6` holds no line beginning `Deferred:`, and the integrity report says the same (line 24). |
| corrections owed | absent — the unit has neither `change_design.md` nor `tl_instruction.md` (`review_result.md` lines 22–25) | — |
| work handed on | absent — a small-lane unit has no `change_spec.md`. The request's own fence (`change_request.md` line 39) names the panel remarks and the owner's real-Mac sign-off as the station's own, and the station carries both (Moves row 1). Its "left out" paragraph (line 35) fences three places and hands nothing on. | — |

## Upstream

`git log --oneline dabe3abb..c881a780 -- products/ka-desk/docs` prints nothing: no product document moved since this seed's last review. Since the seed was first committed, the moves are those the earlier reviews list (DESIGN v8, SDD v11, NFDR v14), all folded.

No live `*_open_issues.md` exists: `ls products/ka-desk/docs/*_open_issues.md` matches nothing.

## Held

None. The document chain's state reads `ended: settled` and `pending: null` (`system/logs/chain-ka-desk-state.json`). The walk's state names only this review, its `refine` step, pending (`system/logs/chain-walk-ka-desk-state.json`), and no change chain state file exists. No change unit is open. The one folder at the root of the project's tobiishi folder, `2026-12-08_add-an-instance-on-first-use`, holds only an untracked `halt_report.md`, and that unit is sealed in the trail.

## Moves

| Move | On | Why | Source | Commit |
|---|---|---|---|---|
| modify a station | `ka-desk · shukuba · 2026-12-08_look-and-read` | Every note since 2026-12-10 lists QC-36's warn lines as still owed, and they are now on `main`; item 8's reflow and typefaces are held by tests. A new dated note says so and names what stays the station's own, so the next change does not open the same work again. The reached-when is unchanged, so this is not a re-aim. | `products/ka-desk/crates/ka-desk-app/src/adapters/instance_core.rs:93`; `products/ka-desk/crates/ka-desk-app/src/adapters/login_environment/process.rs:152`; `products/ka-desk/crates/ka-desk-app/src/main.rs:75`; `products/ka-desk/web/tests/ui/reflow-and-contrast.test.ts:29`; `products/ka-desk/web/tests/ui/frame.test.ts:258`; `products/ka-desk/web/tests/e2e/no-network.spec.ts:239`; `close_verdict.md` (close passed, macOS guest, 219 scenarios) | 60a84050 |

## Considered, not moved

| Seed, station or document | Why it stays | Source |
|---|---|---|
| `ka-desk · shukuba · 2026-12-08_look-and-read` | Not reached. Its sign-off is missing, and the owner's remarks on the panels are still to be read against the approved look and built. Not parked: what is still owed is this station's own work, so the next change can be walked where it stands (shape 6), and the sign-off follows it. Its bar was re-aimed once, on 2026-12-10, and not in this run, so asking the owner whether the station is done is not owed yet. | `ka-desk · shukuba · 2026-12-08_look-and-read` (line 77, Sign-off); `products/ka-desk/docs/SDD.md:325` (S-1) |
| `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`, and the three candidates in `unpicked/` | Its one station line still names what the station must reach. The candidates' order and their dependence on this seed are unchanged: no journey commit touched them since the last review. `name-the-look-and-read-check-in-the-ci-obligation` is still finished work in the pool (recommendation 4). | `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live` (line 21); `git log --oneline dabe3abb..c881a780 -- system/projects/ka-desk/journey/nemawashi` prints only this seed's last refine report (ac41a779); `products/ka-desk/docs/nfdr.md:750` |
| the log port's layer-2 double, as a companion item on the NFDR | The integrity review offered a second path: the NFDR could record why the log port's layer-2 double may be hand-written. Not raised. The shared testing doctrine asks for the checked mock for a stateless port, and a product document may not relax it, so the fix is work, not a document gap. NFDR § 9's layer-2 row names contract suites only for the clock, the settings store, native services and the journey server's process, not the log. | `products/ka-desk/docs/nfdr.md:648` (§ 9 layer-2 row); `code-integrity-report.md:59`; `products/ka-desk/crates/ka-desk-app/tests/common/mod.rs:42` |
| the project card's test gate | The unit's merge added no file to the product: its new cases sit in `tests/instance_core.rs` and `process/tests.rs`, both already there, which the card's `cargo test -p ka-desk-app` covers. | `git diff --name-only --diff-filter=A c881a780^1 c881a780 -- products/ka-desk` prints nothing; `system/projects/ka-desk/project.md:10` |
| `products/ka-desk/docs/threats.md` | The threats file states its trust boundaries and its threat classes, so no item asking for them is owed. A part holding `None.` is the product's decision. | `products/ka-desk/docs/threats.md:7-7` names a trust boundary; `products/ka-desk/docs/threats.md:20-20` names a threat class |

## Absent

- Flow findings — a small-lane unit produces none.
- `deferred_decisions.md` — not in the sealed folder.
- `halt_report.md` — a sealed unit produces none.
- The closing commit's `Deferred:` lines — none in 3a9cb4e6.
- Corrections owed — no design and no plan.
- Work handed on — no `change_spec.md`.
- This review ran no suite of its own. The close ran the whole suite in the macOS guest, and it passed at c97ac12 (`close_verdict.md`).
