# 宿場 Shukuba refine — `2026-12-24_mark-the-header-and-keep-journey-words-on-reopen`

*Unit `2026-12-24_mark-the-header-and-keep-journey-words-on-reopen`, sealed Tobiishi, reviewed 2026-12-24. The caller named the key, and the PM context names the same unit as sealed.
Station `2026-12-08_look-and-read` (root). Seed `2026-12-08_open-a-project-and-see-it-live` (root). Starting commit: ae9a6cc2e4e51ab4920c315ea9a7975cf082dad5. Unit commits: `git log ae9a6cc2^1..ae9a6cc2^2`.*

The header now gets a mark when the walks reading goes or comes back, and the journey reading's lines are kept through an opening of the same project. The station is not reached. Its sign-off is missing and it still has work of its own. That work now includes two older behaviours this unit's review found: the header falling back to "Walk running" once the server is lost, which the owner ruled against on 2026-12-24, and a loss during an opening shown half a second late. The route holds, and the next change can be walked where the station stands.

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | walk the next change | owner | `<CORE>/launchers/walk/launcher.sh ka-desk` | — | Considered row 1; Moves row 1 |
| 2 | the owner's act | owner | none — walk that station yourself, then resume with `<CORE>/launchers/build-idea/launcher.sh ka-desk` | 1 | Considered row 1 |
| 3 | re-run the card | Principal PM | none — `<CORE>/launchers/product-card/launcher.sh ka-desk`, which adds that run to the card | — | Considered row 9 |
| 4 | route across projects | Principal PM | none — a `principal-pm:` session, on that recommendation | — | recommendation 1 |
| 5 | cut a seed | Principal PM | none — answered by `nemawashi-refine` after the seed's retire, which writes new product work onto the product's documents for `seeds-from-product-docs` to cut, and cuts work no document should state through `seeds-from-idea` | — | recommendation 2 |
| 6 | drop a seed | Principal PM | none — decided by `nemawashi-refine` after the seed's retire, which runs the drop itself | — | recommendation 3 |

No companion is live and this run raised none, so no sweep is owed. Row 2 is the owner's real-Mac sign-off, the station's last part, after the work row 1 walks.

## Read

| Artifact | Where | What it said, in a line |
|---|---|---|
| flow findings | `flow_findings/development-specs.md` | 0 blocking, 4 change-local: two checker verdicts read, not run; a "no other test" claim with no search behind it; three rule-implied edges with no case; a code anchor inside a rule. They end with the unit: the close ran 215 scenarios green (`close_verdict.md`). |
| flow findings | `flow_findings/development-design.md` | 0 blocking, 1 change-local: line citations for the Gap 10 tests that differ from the spec's. Ends with the unit. |
| flow findings | `flow_findings/development-plan.md` | 0 blocking, 2 change-local: Task 3's constants left out of the dead-code note, and a wide Task 5. They end with the unit. |
| flow findings | `flow_findings/development-implementation.md` | 0 blocking, 2 change-local: a toolchain line with no quoted clause, and an inherited roll-call that contradicts a later note. They end with the unit. |
| flow findings | `flow_findings/development-content.md` | 0 blocking, 2 change-local: a mark's lifetime stated more loosely than the spec, and an open question on "first said so" for the Content Manager. They end with the unit. |
| code-integrity report | `code-integrity-report.md` | `Integrity: pass`, over two reviews. The first added one test and fixed three. The second found the repair right and reported two older behaviours, proved by probe tests and the same on `main`: the header turning to "Walk running" marked old when the server is lost after the walks reading was withdrawn (finding 1, which needs a ruling), and a loss during an opening's reading not shown until the next tick (finding 2). Both now sit on the station (Moves row 1). Raised no candidate seed. |
| security report | `security-report.md` | `Security: reported`. No owner's question. Three left lines, none covered by a record. `system/projects/ka-desk/journey/tobiishi/trail/2026-12-24_mark-the-header-and-keep-journey-words-on-reopen/security-report.md` line 13: uncovered. The bookkeeping tool could read neither audit's output. This is work in the shared core, not in this product: recommendation 1. Line 14: uncovered. The chrono exception holds under the default window. Not raised on the NFDR (Considered row 7). Line 15: uncovered. Neither audit command reads the exception record. Security seed recommended: recommendation 2. Commit read: ae9a6cc2e4e51ab4920c315ea9a7975cf082dad5. Judged on: 2026-12-24 — the committer date of the commit read, in UTC. |
| developer's closing commit | 37434488 | Its divergences: a stub in Task 2's red, an inventory repair in Task 3, a permissive log expectation and new script flags in Task 5, and the lost flag passed at creation in Task 9. The hand repair after the close marks the header old whenever the server is lost. It names first-run greens for Tasks 7, 8 and 9, and one Behave flake that passed when re-run (`ka_desk_draws_the_approved_gate_post_and_stones.feature`:59). It also names, as seen and left, the older "Walk running" fallback (Moves row 1). |
| deferred decisions | `deferred_decisions.md` | Two readings set aside, owner none. CP-597's "each part says the journey is being read" during an opening of the same project, and CP-611's "Not read yet" in the header. Neither has a site in the product (Considered rows 3–4). |
| the closing commit's `Deferred:` lines | 37434488 | absent — `git show -s --format=%B 37434488 \| grep -c '^Deferred:'` prints 0. |
| corrections owed | `tl_instruction.md` § Corrections owed while there | Two lines, both on files the unit opened itself (`reading_changes.rs`, `change_marks.rs`). Neither is in the *Owed outside this change's reach* shape, so none is the route's. The closing commit says both were made (Task 5's corrections owed). |
| work handed on | `change_spec.md` § Out of Scope | The station's other work is already carried by the station: reflow and typefaces, the rule-discrimination evidence, QC-36, the motion assembly, the two motion-rule tests, the panel remarks and the sign-off. Waiting items, a title mark, header marks for the other two readings, movement of the state words, and move or answer controls only fence the change and pass no work on (Considered row 2). |

## Upstream

`git log --oneline c98ec27f..ae9a6cc2 -- products/ka-desk/docs` prints nothing: no product document moved since this seed's last review. Since the seed was first committed, the moves are those the earlier reviews list (DESIGN v8, SDD v11, NFDR v14), all folded and read by this unit.

No live `*_open_issues.md` exists: `ls products/ka-desk/docs/*_open_issues.md` matches nothing.

## Held

None. The document chain's state reads `ended: settled` and `pending: null` (`system/logs/chain-ka-desk-state.json`). The walk's state names only this review, its `refine` step, pending (`system/logs/chain-walk-ka-desk-state.json`), and no change chain state file exists. No change unit is open. The one folder at the root of the project's tobiishi folder, `2026-12-08_add-an-instance-on-first-use`, holds only an untracked `halt_report.md`, and that unit is sealed in the trail.

## Moves

| Move | On | Why | Source | Commit |
|---|---|---|---|---|
| modify a station | `ka-desk · shukuba · 2026-12-08_look-and-read` | The note it carried for the two UX-I8 parts is now built. The unit's second review proved two older behaviours that no route line carries, each with a site, and both fall under S-1, which traces UX-I17. So a new dated note says what is built and carries both. The reached-when is unchanged, so this is not a re-aim. | `code-integrity-report.md` § The finding (second review), findings 1–2, and § Calls made (second review), 1; `products/ka-desk/crates/ka-desk-core/src/domain/project_screen.rs:44-46`; `products/ka-desk/crates/ka-desk-core/src/domain/desk/opening.rs:258-262`; `products/ka-desk/docs/UXD.md:456` (UX-I17: "If the server then stops, the header keeps that word marked old"); `products/ka-desk/docs/SDD.md:331` (S-1 traces UX-I14–UX-I21); the owner's ruling of 2026-12-24, given in session in answer to Call 1, that the header keeps "State cannot be shown yet" marked old; `close_verdict.md` (close passed, macOS guest, 215 scenarios) | ecbe2d06 |

## Considered, not moved

| Seed, station or document | Why it stays | Source |
|---|---|---|
| `ka-desk · shukuba · 2026-12-08_look-and-read` | Not reached. Its sign-off is missing, and these are still to be built: item 8's narrow and 200% reflow and offline typefaces, the two older behaviours above, QC-36's warn lines, the motion assembly, the two motion-rule tests and the panel remarks. Not parked: everything still owed is this station's own work, so the next change can be walked where it stands (shape 6). Its bar was re-aimed once, on 2026-12-10, and not in this run, so asking the owner whether the station is done is not owed yet. | `ka-desk · shukuba · 2026-12-08_look-and-read` (line 69, Sign-off); `products/ka-desk/docs/SDD.md:331` (S-1); `products/ka-desk/web/src/motion/index.ts:3-9` |
| waiting items, a mark on the title, header marks for `read_change_step` and `read_journey`, movement of the state words | Not owed. The spec only fences these out. The core gives no waiting item in this build, and the header's words are not drawn from the other two readings (FDR R-26). | `change_spec.md` § Out of Scope |
| CP-597's "being read" words during an opening of the same project (deferred decision 1) | No site. While such an opening's read is in flight, the project view is still the project that was open. Its parts draw what they drew, and *Running now* says "Reading the journey" while its readings are unread. Earlier units built that, and their closes passed. No S-1 clause asks for more, and no scenario fails. | `products/ka-desk/crates/ka-desk-core/src/domain/desk/opening.rs:217-232`; `products/ka-desk/crates/ka-desk-core/src/domain/project_screen/running.rs:28-31`; `close_verdict.md` |
| "Not read yet" in the header (deferred decision 2; FDR R-26, UXD UX-I17) | No site. A project opens only on a journey answer, so no project view is ever drawn whose journey has not been read. The committed test asserts that the header and the title never read "Not read yet". | `products/ka-desk/crates/ka-desk-core/src/domain/project_screen.rs:37-41`; `code-integrity-report.md` § The rule in every state (second review); `products/ka-desk/crates/ka-desk-core/src/domain/project_screen/tests/state_and_parts.rs:42-63` |
| two Behave scenarios that each failed once and then passed | No measured failure at the close. It ran all 215 scenarios green. The header-mark scenario's one failure matched a scripted server that missed its deadline (logged `journey_server_lost`). The gate-plate scenario's cause was not established. | `code-integrity-report.md` § The finding (second review), its last part; `close_verdict.md` |
| the content audit's open question on "first said so" | A question for the Content Manager about `CONTENT.md`, raised inside the unit. It is not route work, and no string is wrong. | `flow_findings/development-content.md`, its second finding |
| `products/ka-desk/docs/nfdr.md` QC-23 — the default window (security line 14) | No item. The NFDR names no window on purpose, and RN-30 records the owner's ruling that the default decides it. The exception holds to 2026-12-30, and its upkeep row is due that day. | `products/ka-desk/docs/nfdr.md:1033`; `security-report.md:57`; `system/upkeep.md:7` |
| `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`, and the three candidates in `unpicked/` | Its one station line still names what the station must reach. The candidates' order and their dependence on this seed are unchanged: no journey commit touched them since the last review. `name-the-look-and-read-check-in-the-ci-obligation` is still finished work in the pool (recommendation 3). | `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live` (line 21, line 37); `git log --oneline c98ec27f..ae9a6cc2 -- system/projects/ka-desk/journey/nemawashi` prints nothing |
| the project card's test gate | The unit's merge added two Behave scenarios under `products/ka-desk/.behave/features/` (`ka_desk_keeps_the_journey_readings_lines_through_the_same_project_opened_again.feature`, `ka_desk_marks_the_header_when_the_walks_reading_goes_or_comes_back.feature`). The card's `Test command:` runs nothing over that folder. The close runs them separately. The new Rust tests are covered. | `git diff --name-only --diff-filter=A ae9a6cc2^1 ae9a6cc2 -- products/ka-desk`; `system/projects/ka-desk/project.md:10`; `close_verdict.md` |
| `products/ka-desk/docs/threats.md` | The threats file states its trust boundaries and its threat classes, so no item asking for them is owed. A part holding `None.` is the product's decision. | `products/ka-desk/docs/threats.md:7-7` names a trust boundary; `products/ka-desk/docs/threats.md:20-20` names a threat class |

## Absent

- `halt_report.md` — a sealed unit produces none.
- The closing commit's `Deferred:` lines — none in 37434488.
- Corrections owed outside this change's reach — the plan's section names only files the unit opened.
- This review ran no suite of its own. The close ran the whole suite in the macOS guest, and it passed at e69c9ff (`close_verdict.md`).
