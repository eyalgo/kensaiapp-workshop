# 宿場 Shukuba refine — `2026-12-24_show-the-picked-seed-by-its-name`

*Unit `2026-12-24_show-the-picked-seed-by-its-name`, sealed Tobiishi, small lane, reviewed again 2026-12-25. The caller named the key, and the PM context names the same unit as sealed.
Station `2026-12-08_look-and-read` (root). Seed `2026-12-08_open-a-project-and-see-it-live` (root). Starting commit: 183e127bfb513542b0bed51f321f8a4de14bc225. Unit commits: `git log fa7a023e^1..fa7a023e^2`.*

This is the third review of this unit. It replaces the second (183e127b) and the first (1970ed91), both kept in git, and its Moves list every move made since the owner's trial. The owner tried a development build on 2026-12-25 and did not sign off, so work comes before the sign-off. Four things are owed: the right panel looks slanted to the owner, the white strip behind the header should go, the turned scene stops short of the window's edges, and the finished steps of a running change have no stones. The second review said the last one was not owed on this station. That was wrong: the settled experience asks for it, and ka-desk can do part of it without the journey server. The unit itself is clean, as the first review found.

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | sweep the product's companions | owner | `<CORE>/launchers/product-docs/launcher.sh ka-desk` | — | Moves rows 2 and 3 |
| 2 | walk the next change | owner | `<CORE>/launchers/walk/launcher.sh ka-desk` | 1 | Moves row 1 |
| 3 | the owner's act | owner | none — walk that station yourself, then resume with `<CORE>/launchers/build-idea/launcher.sh ka-desk` | 2 | Considered row 1 |
| 4 | route across projects | Principal PM | none — a `principal-pm:` session, on that recommendation | — | recommendation 1 |
| 5 | cut a seed | Principal PM | none — answered by `nemawashi-refine` after the seed's retire, which writes new product work onto the product's documents for `seeds-from-product-docs` to cut, and cuts work no document should state through `seeds-from-idea` | — | recommendation 2 |
| 6 | cut a seed | Principal PM | none — answered by `nemawashi-refine` after the seed's retire, which writes new product work onto the product's documents for `seeds-from-product-docs` to cut, and cuts work no document should state through `seeds-from-idea` | — | recommendation 3 |
| 7 | drop a seed | Principal PM | none — decided by `nemawashi-refine` after the seed's retire, which runs the drop itself | — | recommendation 4 |

Row 2 waits on row 1 because the columns and the header are built from `DESIGN.md`, and a finished step's word from `CONTENT.md`, and row 1 may move both. Row 3 is the station's sign-off, and it comes after the change: a development build on a real Mac opening one of the owner's real projects through the real server, a live change seen within 2 seconds, and the motion stopped, then a dated line under the station's `## Sign-off`, written by the PM at the owner's word. The unit added no test file, so no card re-run is owed.

## Read

| Artifact | Where | What it said, in a line |
|---|---|---|
| flow findings | absent — a small-lane unit runs no spec, design or plan step, and the sealed folder holds no `flow_findings/` | — |
| code-integrity report | `code-integrity-report.md` | `Integrity: pass`, lane check small, no bug in the code. It added two tests the request implied and no case covered (a seed folder whose name ends in `.md` keeps it; only a file named exactly `seed.md` is named by its folder), each red with the rule broken (line 39). One call made, handed to the PM: a bare `seed.md` reads "seed.md", the request's listed case, over "seed" from its four steps read alone (lines 54–59). Considered row 6. Nothing surfaced that it could not fix. |
| security report | `security-report.md` | `Security: reported`. No owner's question (`## Why the run stopped` reads none). Three left lines, none covered by a record. `system/projects/ka-desk/journey/tobiishi/trail/2026-12-24_show-the-picked-seed-by-its-name/security-report.md` line 13: uncovered. The bookkeeping tool could read neither audit's output. This is work in the shared core, not in this product: recommendation 1. Line 14: uncovered. The chrono exception holds under the default window. Not raised on the NFDR (Considered row 7). Line 15: uncovered. Neither audit command reads the exception record. Security seed recommended: recommendation 2. Commit read: 183e127bfb513542b0bed51f321f8a4de14bc225. Judged on: 2026-12-25 — the committer date of the commit read, in UTC. |
| developer's closing commit | 3f10ed7f | Its notes: the request's step 3 and its listed case disagree for a bare `seed.md`, and the listed case was built; the old `file_name` helper had no other caller and is replaced; one case added for case, spaces and language. It names one thing likely to bite, a name ending in `.md` losing it; the integrity review's added test shows a folder keeps it, and a file named `notes.md` drops it as step 3 says. |
| deferred decisions | absent — the sealed folder holds no `deferred_decisions.md` | — |
| the closing commit's `Deferred:` lines | 3f10ed7f | absent — `git log -1 --format=%B 3f10ed7f` holds no line beginning `Deferred:`, and the integrity report says the same (line 31). |
| corrections owed | absent — the unit has neither `change_design.md` nor `tl_instruction.md` (`review_result.md` lines 18–21) | — |
| work handed on | absent — a small-lane unit has no `change_spec.md`. The request's own fence (`change_request.md` line 47) names the owner's real-Mac sign-off as the station's own, and the station carries it. Its "left out" list (lines 36–43) fences five remarks and hands nothing on. The owner has since reopened one of them, the turned panel: Moves rows 1 and 2, and Considered row 2. | — |

## Upstream

`git log --oneline c881a780..183e127b -- products/ka-desk/docs` prints one commit, d748cedc, which opened the design companion. No product document itself moved since the review before this unit. Since the seed was first committed, the moves are those the earlier reviews list (DESIGN v8, SDD v11, NFDR v14), all folded.

Two `*_open_issues.md` are live: `products/ka-desk/docs/DESIGN_open_issues.md`, opened by the second review, and `products/ka-desk/docs/CONTENT_open_issues.md`, opened by this one.

What moved is the owner's word, given in the trial of 2026-12-25. The remarks reached this run through the session that ran the trial, and are quoted in the station's note. Its later remark, "older stones are missing. this is a regression ofg ka-desk", is what this third review answers.

## Held

None. The document chain's state reads `ended: settled` and `pending: null` (`system/logs/chain-ka-desk-state.json`). The walk's state reads `ended: sealed` (`system/logs/chain-walk-ka-desk-state.json`), and no change chain state file exists. No change unit is open. The one folder at the root of the project's tobiishi folder, `2026-12-08_add-an-instance-on-first-use`, is untracked, holds a halt report and no change request, and that unit is sealed in the trail.

## Moves

| Move | On | Why | Source | Commit |
|---|---|---|---|---|
| modify a station | `ka-desk · shukuba · 2026-12-08_look-and-read` | The last note said only the sign-off is left, and the owner's trial says otherwise. A new dated note carries the slanted panel and the header strip, both waiting on the design language, and the turned scene's gap at the window's edges, which waits on nothing. The note also carries the finished steps: a blue stone for each step ka-desk saw running, once the walk has moved on, with its limits and the three cases left to the change's spec. The reached-when is unchanged, so this is not a re-aim. | the owner's words of 2026-12-25; `products/ka-desk/web/src/style.css:73, 350, 414, 795, 802`; `products/ka-desk/web/src/motion/controller.ts:62`; the scene's gap measured in Chromium and WebKit with that stylesheet at 1440 by 900, a 7-degree turn on both axes: 65px at the left, 24px at the bottom, 0 at rest; `products/ka-desk/docs/UXD.md` UX-F2 steps 3 and 4; `running_stones` in `products/ka-desk/crates/ka-desk-core/src/domain/scene.rs`, which draws only the answer held now, in every version of the file | ecf7a4f0, 9acc3cf7 |
| raise a companion item | `products/ka-desk/docs/DESIGN_open_issues.md` § 3.1 and § 3.2, opened from `design_open_issues_template.md` | The design language turns both columns and puts the header on opaque paper, and the owner's own word now disagrees with each. The first item keeps the owner's words about the right panel apart from the session's proposal that both columns stand straight. | `products/ka-desk/docs/DESIGN.md:203-204, 387`; `docs/proposals/2026-11-19_kensaiapp-management-app/material/reference/project-view-running.html:158-170, 175, 204` | d748cedc |
| raise a companion item | `products/ka-desk/docs/CONTENT_open_issues.md` § 3.1, opened from `content_open_issues_template.md` | The experience calls a finished step done. The verbal language forbids reading completion from information that is no longer given, which is the only way ka-desk sees a step finish. The two settled documents disagree, so the item asks which word holds. | `products/ka-desk/docs/CONTENT.md:116, 119, 213`; `products/ka-desk/docs/UXD.md` UX-F2 steps 3 and 4, UX-A12 | 863fce54 |

## Considered, not moved

| Seed, station or document | Why it stays | Source |
|---|---|---|
| `ka-desk · shukuba · 2026-12-08_look-and-read` | Not reached. The owner tried the app and did not sign off, and its latest note names the work that comes first. Not parked: that work is this station's own and can be walked. Its bar was re-aimed once, on 2026-12-10, and not in this run, so asking the owner whether the station is done is not owed. No reached verdict is written: the sign-off line is a person's act that no file or command answers. | `ka-desk · shukuba · 2026-12-08_look-and-read` (its *Owner's sign-off* and `## Sign-off`, `*None yet.*`); `products/ka-desk/docs/SDD.md:329` (S-1) |
| the other panel remarks a product document rules against, as companion items on UXD, DESIGN, CONTENT and the SDD | Not raised. The owner's trial reopened the turned panel only (Moves row 2). A shorter station card, a path cut short, one grouped line for what cannot be shown yet, and a long panel scrolling inside itself each still go against a rule a document states on purpose, and the owner did not name them on 2026-12-25. | `system/projects/ka-desk/docs/feedbacks/after Mark every change of state live/feedback.md:16-19, 87-106`; `products/ka-desk/docs/UXD.md:199-202`; `change_request.md:36-43` |
| `products/ka-desk/docs/UXD.md`, on the turned columns | No item. It describes the columns as turning when it reads the approved look, and leaves the visual value to the design language. Whether its words must follow depends on how § 3.1 of the design companion is answered, and that item names both lines. | `products/ka-desk/docs/UXD.md:57, 475` |
| the other documents on what the server does not give, for the finished steps: SDD S-1 and RN-21, FDR R-21, R-68 and R-105, SRS FR-25, FR-29 and NFR-15, UXD UX-I10 | No item. None forbids keeping a step an earlier reading gave. FR-25 and R-105 ask for every step. RN-21, R-21, FR-29 and UX-I10 ask that what cannot be shown says so, and the step's place in the chain still does. S-1 draws from the three readings and nothing else, and a kept step comes from one of them. NFR-15 leaves to the server whether a run is going, and ka-desk still takes that from the answer. | `products/ka-desk/docs/SDD.md:329, 550`; `products/ka-desk/docs/fdr.md:124, 129, 234`; `products/ka-desk/docs/SRS.md:124, 128, 219`; `products/ka-desk/docs/UXD.md:444` |
| the whole chain of a running change at once | Not this station's work. The journey server gives only the steps a walk waits on, so steps from before the project was opened, and steps still to come, wait on it. | `docs/findings/2026-11-24_the-journey-server-does-not-give-what-ka-desk-needs.md`, item 13; `products/ka-desk/docs/SDD.md:550` |
| the bare `seed.md` reading, the integrity review's call | No move. The request is the PM's, and its listed case says "`seed.md` with no folder before it reads 'Picked seed: seed.md'"; the build follows it. The server gives absolute paths, so this input does not occur in use. | `change_request.md:30`; `code-integrity-report.md:54-59` |
| `products/ka-desk/docs/nfdr.md` QC-23 — the default window (security line 14) | No item. The NFDR names no window on purpose, and RN-30 records the owner's ruling that the default decides it. The exception holds to 2026-12-30, and its upkeep row is due that day. | `products/ka-desk/docs/nfdr.md:1033`; `security-report.md:57`; `system/upkeep.md:7` |
| `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`, and the three candidates in `unpicked/` | Its one station line still names what the station must reach. The candidates' order and their dependence on this seed are unchanged: no commit touched them since the unit before this one was reviewed, beyond the reviews themselves. `name-the-look-and-read-check-in-the-ci-obligation` is still finished work in the pool (recommendation 4). | `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live` (line 21); `git log --oneline c881a780..183e127b -- system/projects/ka-desk/journey/nemawashi system/projects/ka-desk/journey/shukuba` prints only the reviews' own commits (5ae10f22, 60a84050, 6aacbc68, 1970ed91, ecf7a4f0, 183e127b); `products/ka-desk/docs/nfdr.md:750` |
| the project card's test gate | The unit's merge added no file to the product: its cases sit in `project_screen/tests/stands.rs`, already there, which the card's `cargo test -p ka-desk-core` covers. | `git diff --name-only --diff-filter=A fa7a023e^1 fa7a023e -- products/ka-desk` prints nothing; `system/projects/ka-desk/project.md:10` |
| `products/ka-desk/docs/threats.md` | The threats file states its trust boundaries and its threat classes, so no item asking for them is owed. A part holding `None.` is the product's decision. | `products/ka-desk/docs/threats.md:7-7` names a trust boundary; `products/ka-desk/docs/threats.md:20-20` names a threat class |

## Absent

- Flow findings — a small-lane unit produces none.
- `deferred_decisions.md` — not in the sealed folder.
- `halt_report.md` — a sealed unit produces none.
- The closing commit's `Deferred:` lines — none in 3f10ed7f.
- Corrections owed — no design and no plan.
- Work handed on — no `change_spec.md`.
- The owner's screenshots of the trial — not read by this run. The remarks came as the session quoted them, and each was checked against the code.
- This review ran no suite of its own. The close ran the whole suite in the macOS guest, and it passed at 7ec0d06 (`close_verdict.md`).
