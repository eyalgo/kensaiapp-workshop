# 宿場 Shukuba refine — `2026-12-24_show-the-picked-seed-by-its-name`

*Unit `2026-12-24_show-the-picked-seed-by-its-name`, sealed Tobiishi, small lane, reviewed 2026-12-24. The caller named the key, and the PM context names the same unit as sealed.
Station `2026-12-08_look-and-read` (root). Seed `2026-12-08_open-a-project-and-see-it-live` (root). Starting commit: fa7a023ec0da22fd2e5f66fc8b4706cae7548793. Unit commits: `git log fa7a023e^1..fa7a023e^2`.*

*Where the project stands* now shows the picked seed by its name, not `seed.md`. That was the one owner's remark on the panels that the product's documents support. The trail band already sat clear of the water. The other four remarks each go against a rule a product document states on purpose, so the station does not build them, and the station now says so. The station is not reached: the owner's real-Mac sign-off is the only work left on it, and only the owner can do it.

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | the owner's act | owner | none — walk that station yourself, then resume with `<CORE>/launchers/build-idea/launcher.sh ka-desk` | — | Considered row 1 |
| 2 | route across projects | Principal PM | none — a `principal-pm:` session, on that recommendation | — | recommendation 1 |
| 3 | cut a seed | Principal PM | none — answered by `nemawashi-refine` after the seed's retire, which writes new product work onto the product's documents for `seeds-from-product-docs` to cut, and cuts work no document should state through `seeds-from-idea` | — | recommendation 2 |
| 4 | cut a seed | Principal PM | none — answered by `nemawashi-refine` after the seed's retire, which writes new product work onto the product's documents for `seeds-from-product-docs` to cut, and cuts work no document should state through `seeds-from-idea` | — | recommendation 3 |
| 5 | drop a seed | Principal PM | none — decided by `nemawashi-refine` after the seed's retire, which runs the drop itself | — | recommendation 4 |

Row 1 is the station's sign-off: a development build on a real Mac opening one of the owner's real projects through the real server, a live change seen within 2 seconds, and the motion stopped, then a dated line under the station's `## Sign-off`, written by the PM at the owner's word. No change is left for a walk to take on this station, so no walk row is written. No companion is live and this run raised none, so no sweep is owed. The unit added no test file, so no card re-run is owed.

## Read

| Artifact | Where | What it said, in a line |
|---|---|---|
| flow findings | absent — a small-lane unit runs no spec, design or plan step, and the sealed folder holds no `flow_findings/` | — |
| code-integrity report | `code-integrity-report.md` | `Integrity: pass`, lane check small, no bug in the code. It added two tests the request implied and no case covered (a seed folder whose name ends in `.md` keeps it; only a file named exactly `seed.md` is named by its folder), each red with the rule broken (line 39). One call made, handed to the PM: a bare `seed.md` reads "seed.md", the request's listed case, over "seed" from its four steps read alone (lines 54–59). Considered row 3. Nothing surfaced that it could not fix. |
| security report | `security-report.md` | `Security: reported`. No owner's question (`## Why the run stopped` reads none). Three left lines, none covered by a record. `system/projects/ka-desk/journey/tobiishi/trail/2026-12-24_show-the-picked-seed-by-its-name/security-report.md` line 13: uncovered. The bookkeeping tool could read neither audit's output. This is work in the shared core, not in this product: recommendation 1. Line 14: uncovered. The chrono exception holds under the default window. Not raised on the NFDR (Considered row 4). Line 15: uncovered. Neither audit command reads the exception record. Security seed recommended: recommendation 2. Commit read: fa7a023ec0da22fd2e5f66fc8b4706cae7548793. Judged on: 2026-12-24 — the committer date of the commit read, in UTC. |
| developer's closing commit | 3f10ed7f | Its notes: the request's step 3 and its listed case disagree for a bare `seed.md`, and the listed case was built; the old `file_name` helper had no other caller and is replaced; one case added for case, spaces and language. It names one thing likely to bite, a name ending in `.md` losing it; the integrity review's added test shows a folder keeps it, and a file named `notes.md` drops it as step 3 says. |
| deferred decisions | absent — the sealed folder holds no `deferred_decisions.md` | — |
| the closing commit's `Deferred:` lines | 3f10ed7f | absent — `git log -1 --format=%B 3f10ed7f` holds no line beginning `Deferred:`, and the integrity report says the same (line 31). |
| corrections owed | absent — the unit has neither `change_design.md` nor `tl_instruction.md` (`review_result.md` lines 18–21) | — |
| work handed on | absent — a small-lane unit has no `change_spec.md`. The request's own fence (`change_request.md` line 47) names the owner's real-Mac sign-off as the station's own, and the station carries it. Its "left out" list (lines 36–43) fences five remarks and hands nothing on: Moves row 1 and Considered row 2. | — |

## Upstream

`git log --oneline c881a780..fa7a023e -- products/ka-desk/docs` prints nothing: no product document moved since this seed's last review. Since the seed was first committed, the moves are those the earlier reviews list (DESIGN v8, SDD v11, NFDR v14), all folded.

No live `*_open_issues.md` exists: `ls products/ka-desk/docs/*_open_issues.md` matches nothing.

## Held

None. The document chain's state reads `ended: settled` and `pending: null` (`system/logs/chain-ka-desk-state.json`). The walk's state names only this review, its `refine` step, pending (`system/logs/chain-walk-ka-desk-state.json`), and no change chain state file exists. No change unit is open. The one folder at the root of the project's tobiishi folder, `2026-12-08_add-an-instance-on-first-use`, is untracked and that unit is sealed in the trail.

## Moves

| Move | On | Why | Source | Commit |
|---|---|---|---|---|
| modify a station | `ka-desk · shukuba · 2026-12-08_look-and-read` | Every note since 2026-12-23 lists the owner's remarks on the panels as still owed. They are now read: one is built, one was already true, and four are ruled out by a product document on purpose. A new dated note says so and that only the owner's sign-off is left, so the next change does not open the same work again. The reached-when is unchanged, so this is not a re-aim. | `products/ka-desk/crates/ka-desk-core/src/domain/project_screen/stands.rs:147-157`; `products/ka-desk/web/src/style.css:527`; `change_request.md:36-43`; `close_verdict.md` (close passed, macOS guest, 219 scenarios) | 6aacbc68 |

## Considered, not moved

| Seed, station or document | Why it stays | Source |
|---|---|---|
| `ka-desk · shukuba · 2026-12-08_look-and-read` | Not reached. Its sign-off is missing, and that is now the only work left on it. Every machine-bar item the close covers passed, and `web/tests/e2e/look-and-read.spec.ts` exists with 8 tests. Not parked: the sign-off is this station's own and only the owner walks it, so the next move is the owner's act. Its bar was re-aimed once, on 2026-12-10, and not in this run, so asking the owner whether the station is done is not owed. No reached verdict is written: the sign-off line is a person's act that no file or command answers. | `ka-desk · shukuba · 2026-12-08_look-and-read` (line 67, owner's sign-off; line 79, `*None yet.*`); `products/ka-desk/docs/SDD.md:325` (S-1); `close_verdict.md` |
| the four panel remarks a product document rules against, as companion items on UXD, DESIGN, CONTENT and the SDD | Not raised. None is a fact in a document that is now false, an upstream move the document has not seen, or two documents disagreeing: each document rules against the remark on purpose (a reached-when never shortened, paths kept faithful, one line per kind not given, the turned columns). Reopening four settled documents on a remark the owner did not word, written in a screenshot review, would be a cycle spent on a different preference. The owner's own word reopens any of them, and the owner sees the app at the sign-off. The status remark follows S-1's header words, which the owner kept on 2026-12-24. | `system/projects/ka-desk/docs/feedbacks/after Mark every change of state live/feedback.md:16-19, 87-106`; `products/ka-desk/docs/UXD.md:199-202`; `change_request.md:36-43` |
| the bare `seed.md` reading, the integrity review's call | No move. The request is the PM's, and its listed case says "`seed.md` with no folder before it reads 'Picked seed: seed.md'"; the build follows it. The server gives absolute paths, so this input does not occur in use. | `change_request.md:30`; `code-integrity-report.md:54-59` |
| `products/ka-desk/docs/nfdr.md` QC-23 — the default window (security line 14) | No item. The NFDR names no window on purpose, and RN-30 records the owner's ruling that the default decides it. The exception holds to 2026-12-30, and its upkeep row is due that day. | `products/ka-desk/docs/nfdr.md:1033`; `security-report.md:57`; `system/upkeep.md:7` |
| `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`, and the three candidates in `unpicked/` | Its one station line still names what the station must reach. The candidates' order and their dependence on this seed are unchanged: no journey commit touched them since the last review. `name-the-look-and-read-check-in-the-ci-obligation` is still finished work in the pool (recommendation 4). | `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live` (line 21); `git log --oneline c881a780..fa7a023e -- system/projects/ka-desk/journey/nemawashi system/projects/ka-desk/journey/shukuba` prints only the last review's two commits (5ae10f22, 60a84050); `products/ka-desk/docs/nfdr.md:750` |
| the project card's test gate | The unit's merge added no file to the product: its cases sit in `project_screen/tests/stands.rs`, already there, which the card's `cargo test -p ka-desk-core` covers. | `git diff --name-only --diff-filter=A fa7a023e^1 fa7a023e -- products/ka-desk` prints nothing; `system/projects/ka-desk/project.md:10` |
| `products/ka-desk/docs/threats.md` | The threats file states its trust boundaries and its threat classes, so no item asking for them is owed. A part holding `None.` is the product's decision. | `products/ka-desk/docs/threats.md:7-7` names a trust boundary; `products/ka-desk/docs/threats.md:20-20` names a threat class |

## Absent

- Flow findings — a small-lane unit produces none.
- `deferred_decisions.md` — not in the sealed folder.
- `halt_report.md` — a sealed unit produces none.
- The closing commit's `Deferred:` lines — none in 3f10ed7f.
- Corrections owed — no design and no plan.
- Work handed on — no `change_spec.md`.
- This review ran no suite of its own. The close ran the whole suite in the macOS guest, and it passed at 7ec0d06 (`close_verdict.md`).
