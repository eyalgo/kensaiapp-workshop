# 宿場 Shukuba refine — `2026-12-26_keep-finished-steps-as-blue-stones`

*Unit `2026-12-26_keep-finished-steps-as-blue-stones`, sealed Tobiishi, full lane, reviewed 2026-12-26. The caller named the key.
Station `2026-12-08_look-and-read` (root). Seed `2026-12-08_open-a-project-and-see-it-live` (root). Starting commit: 74f36cd58e3e72ec6b58dbec91158fda83215e7a. Unit commits: `git log 74f36cd5^1..74f36cd5^2`, the seal 39d992f0.*

The finished steps now stay on screen as blue stones with the word `done`, so the station's last piece of build work is done. One question went to the SDD's companion: which part of the screen shows the change in flight and its steps. The owner's real-Mac sign-off is what the station still owes, once that question is answered.

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | sweep the product's companions | owner | `<CORE>/launchers/product-docs/launcher.sh ka-desk` | — | Moves row 2 |
| 2 | the owner's act | owner | none — walk that station yourself, then resume with `<CORE>/launchers/build-idea/launcher.sh ka-desk` | 1 | Considered row 1 |
| 3 | route across projects | Principal PM | none — a `principal-pm:` session, on that recommendation | — | recommendation 1 |
| 4 | route across projects | Principal PM | none — a `principal-pm:` session, on that recommendation | — | recommendation 2 |
| 5 | cut a seed | Principal PM | none — answered by `nemawashi-refine` after the seed's retire, which writes new product work onto the product's documents for `seeds-from-product-docs` to cut, and cuts work no document should state through `seeds-from-idea` | — | recommendation 3 |
| 6 | cut a seed | Principal PM | none — answered by `nemawashi-refine` after the seed's retire, which writes new product work onto the product's documents for `seeds-from-product-docs` to cut, and cuts work no document should state through `seeds-from-idea` | — | recommendation 4 |
| 7 | drop a seed | Principal PM | none — decided by `nemawashi-refine` after the seed's retire, which runs the drop itself | — | recommendation 5 |

Row 1 folds the SDD item, whose answer may add work to the station. Row 2 is the station's sign-off, after it.

## Read

| Artifact | Where | What it said, in a line |
|---|---|---|
| flow findings | `flow_findings/development-specs.md` | 0 blocking, 5 change-local, 0 skill-general. CP-683 has no Example row; the CP-675 exclusions have no rows; the Gap 11 test list was read, not run; rules carry mechanism names; Gap 11 prescribes assertion text. All end with the unit. |
| flow findings | `flow_findings/development-design.md` | 0 blocking, 4 change-local, 0 skill-general. CP-683 has no § 5 row; no case changes a step's run name; inherited coverage left unnamed; one struct literal missing from the files table. All end with the unit. |
| flow findings | `flow_findings/development-plan.md` | 0 blocking, 3 change-local, 0 skill-general. CP-683 cited by no task; Task 8's dependencies omit Task 5; the size figures missing. All end with the unit; CP-683 is Considered row 3. |
| flow findings | `flow_findings/development-implementation.md` | 0 blocking, 1 change-local, 0 skill-general. Tasks 3, 7 and 8 do not name which case goes red per rule; the integrity review added four tests for that kind of gap. Ends with the unit. |
| flow findings | `flow_findings/development-content.md` | 0 blocking, 3 change-local, 0 skill-general. The text file states presentation; lower case `done` partly rests on QA's scenarios; one search is named without its command. All end with the unit. |
| code-integrity report | `code-integrity-report.md` | `Integrity: pass`. Four tests added, each failing on a broken version of the code; 596 core tests passed. One call made: a held answer the record never took is drawn as running, the design's own parenthesis, pinned by a test. Nothing surfaced that it could not fix. |
| security report | `security-report.md` | `Security: reported`. No owner's question. Three left lines, none covered by a record. `system/projects/ka-desk/journey/tobiishi/trail/2026-12-26_keep-finished-steps-as-blue-stones/security-report.md` line 13: uncovered. The shared bookkeeping tool could read neither audit's output; work in the shared core: recommendation 2. Line 14: uncovered. The chrono exception holds under the default window; not raised on the NFDR (Considered row 5). Line 15: uncovered. Neither audit command reads the exception record. Security seed recommended: recommendation 3. Commit read: 74f36cd58e3e72ec6b58dbec91158fda83215e7a. Judged on: 2026-12-26 — the committer date of the commit read, in UTC. |
| developer's closing commit | ac4e7203 | Three divergences, each with a reason: no stored run count, the nameless-change case, and `pub(crate)` for `ShownStep`. |
| deferred decisions | `deferred_decisions.md` | Two entries, both "Owner: none — for shukuba-refine". The other step words (`running`, `waiting on you`, `not reached`): carried by SDD S-4, Considered row 2. Which part shows the change in flight and its steps: raised on the SDD's companion, Moves row 2. |
| the closing commit's `Deferred:` lines | absent — ac4e7203 holds no line beginning `Deferred:` | — |
| corrections owed | `tl_instruction.md` § Corrections owed while there | Three doc comments in `scene.rs`, `scene/moves.rs` and `project_screen/running.rs`, each in a file the unit opened itself. No line *Owed outside this change's reach*, so no companion item. |
| work handed on | `change_spec.md` § Out of Scope | The other step words and where UX-F2 step 3 puts the step list: the two deferred entries above. The whole chain waits on the journey server (SDD RN-21). The owner's sign-off stays with the station: Next moves row 2. The other lines only fence. |

## Upstream

Since the last review of this seed (starting commit 9284eda0), no document under `products/ka-desk/docs/` moved: `git log 9284eda0..74f36cd5 -- products/ka-desk/docs` prints nothing. No `*_open_issues.md` was live there before this run; this run opened `products/ka-desk/docs/SDD_open_issues.md` (Moves row 2). The earlier movements since the seed was cut are in the earlier reports beside this one.

## Held

None. The document chain's state reads `ended: settled` (`system/logs/chain-ka-desk-state.json`). No other change unit is open: the one other folder at the root of the project's tobiishi folder, `2026-12-08_add-an-instance-on-first-use`, is untracked and holds no change request.

## Moves

| Move | On | Why | Source | Commit |
|---|---|---|---|---|
| modify a station | `ka-desk · shukuba · 2026-12-08_look-and-read` | A new dated note says the blue stones are done and names the open SDD item, so the notes before it no longer name the stones as owed. The reached-when is unchanged, so this is not a re-aim. | `products/ka-desk/crates/ka-desk-core/src/domain/project/kept_steps.rs`; `products/ka-desk/.behave/features/ka_desk_keeps_finished_steps_as_blue_stones.feature`; `close_verdict.md` line 3 | 7c17f66c |
| raise a companion item | `products/ka-desk/docs/SDD_open_issues.md` § 5.1, opened from `sdd_open_issues_template.md` | S-1's bar puts the running step in *Running now*, while UX-F2 step 3 and UX-S5, both in S-1's traces, put the change in flight and its steps in the station's part, and the product draws them in *Running now*; the SDD's seat decides whether S-1 owes the move. | `products/ka-desk/docs/SDD.md:329-331`; `products/ka-desk/docs/UXD.md:172-173`, `:416`; site `products/ka-desk/crates/ka-desk-core/src/domain/project_screen/running.rs:95-110`; `deferred_decisions.md`, second entry | 6f387f63 |

## Considered, not moved

| Seed, station or document | Why it stays | Source |
|---|---|---|
| `ka-desk · shukuba · 2026-12-08_look-and-read` | Not reached: its `## Sign-off` holds no line. Every build piece the notes named is done. The sign-off waits on the SDD item, whose answer may add work here. Not parked. Its bar was re-aimed once, on 2026-12-10, so asking the owner whether the station is done is not owed. No reached verdict is written, because the sign-off line is an owner's act no file answers. | `ka-desk · shukuba · 2026-12-08_look-and-read` (line 91, `*None yet.*`); `products/ka-desk/docs/SDD.md:329` |
| `products/ka-desk/docs/SDD.md` S-4 — the other step words (first deferred entry) | No move. A step line carries no state word today (site `products/ka-desk/crates/ka-desk-core/src/domain/project_screen/running.rs:112-134`), but S-1's bar asks for none. `not reached` needs the chain no reading gives (RN-21), `waiting on you` needs what waits, which the server does not give, and S-4's bar, "follow the current chain, step, role and gate", carries the step states. No seed carries S-4 yet; that is the documents' work for the cut after this seed's retire. | `products/ka-desk/docs/SDD.md:358-364`, `:550`; `deferred_decisions.md`, first entry |
| CP-683, a done stone hidden from assistive technology (specs, design and plan findings) | Does not occur. The whole scene is `aria-hidden` and `inert`, so a stone inside it is too, and a test holds the attribute. | `products/ka-desk/web/src/view/scene.ts:165-166`; `products/ka-desk/web/tests/ui/scene.test.ts:184` |
| the project card's test gate | The unit's merge added a Behave feature and its step files under `products/ka-desk/.behave/features/`, and `kept_steps/tests.rs` under the core crate, which `cargo test -p ka-desk-core` runs. The card's `Test command:` runs nothing over the Behave folder. Its `Behave: behave` line puts that layer in every change's close, which ran 249 scenarios green, as earlier reviews of this seed found. | `git diff --name-only --diff-filter=A 74f36cd5^1 74f36cd5 -- products/ka-desk`; `system/projects/ka-desk/project.md:10-11`; `close_verdict.md` line 3 |
| `products/ka-desk/docs/nfdr.md` QC-23 — the default window (security line 14) | No item. The NFDR names no window on purpose. The exception holds to 2026-12-30, and its upkeep row is due that day. | `products/ka-desk/docs/nfdr.md:326-333`; `system/upkeep.md:7` |
| `products/ka-desk/docs/threats.md` | The threats file states its trust boundaries and its threat classes, so no item asking for them is owed. A part holding `None.` is the product's decision. | `products/ka-desk/docs/threats.md:7-16` names a trust boundary; `products/ka-desk/docs/threats.md:20-27` names a threat class |
| `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`, and the three candidates in `unpicked/` | None of them states the blue stones as owed; only the station's notes did. | `grep -n "blue stone"` over the seed folder's `seed.md` and `unpicked/` prints nothing |

## Absent

- `Deferred:` lines — the closing commit holds none.
- `halt_report.md` — the unit sealed.
- This review ran no suite. The close ran the whole suite green at 5c43412 in the macOS guest.
