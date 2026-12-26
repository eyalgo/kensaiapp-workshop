# 宿場 Shukuba refine — `2026-12-24_keep-the-header-word-and-show-a-loss-at-once`

*Unit `2026-12-24_keep-the-header-word-and-show-a-loss-at-once`, sealed Tobiishi, reviewed 2026-12-24. The caller named the key, and the PM context names the same unit as sealed.
Station `2026-12-08_look-and-read` (root). Seed `2026-12-08_open-a-project-and-see-it-live` (root). Starting commit: e444ecafafaf1a9d3489112a75e766512b184e66. Unit commits: `git log e444ecaf^1..e444ecaf^2`.*

The header and the title now keep the word they had when the server is lost, marked old, and a loss met during an opening's reading shows on the open project at once. Both behaviours the last review put on the station are done. The station is not reached: its sign-off is missing and it still has work of its own. The route holds, and the next change can be walked where the station stands.

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | walk the next change | owner | `<CORE>/launchers/walk/launcher.sh ka-desk` | — | Considered row 1; Moves row 1 |
| 2 | the owner's act | owner | none — walk that station yourself, then resume with `<CORE>/launchers/build-idea/launcher.sh ka-desk` | 1 | Considered row 1 |
| 3 | re-run the card | Principal PM | none — `<CORE>/launchers/product-card/launcher.sh ka-desk`, which adds that run to the card | — | Considered row 6 |
| 4 | route across projects | Principal PM | none — a `principal-pm:` session, on that recommendation | — | recommendation 1 |
| 5 | cut a seed | Principal PM | none — answered by `nemawashi-refine` after the seed's retire, which writes new product work onto the product's documents for `seeds-from-product-docs` to cut, and cuts work no document should state through `seeds-from-idea` | — | recommendation 2 |
| 6 | drop a seed | Principal PM | none — decided by `nemawashi-refine` after the seed's retire, which runs the drop itself | — | recommendation 3 |

No companion is live and this run raised none, so no sweep is owed. Row 2 is the owner's real-Mac sign-off, the station's last part, after the work row 1 walks.

## Read

| Artifact | Where | What it said, in a line |
|---|---|---|
| flow findings | `flow_findings/development-specs.md` | 0 blocking, 5 change-local: CP-630 (no focus moved) with no named check; two rule-implied edges with no Example; two universal claims in Gap 5 not run; mechanism in Gap 5's rationale and CP-624. They end with the unit: the close ran the whole suite green, 219 scenarios (`close_verdict.md`). |
| flow findings | `flow_findings/development-design.md` | 0 blocking, 4 change-local: CP-629 carried by connection generation rather than its letter (recorded in `deferred_decisions.md`, Considered row 2); the late rule resting on the adapter's per-core lock; `walks_listed_at_loss` tied to `lost_since` by convention; CP-630 covered only by page tests. They end with the unit. |
| flow findings | `flow_findings/development-plan.md` | 0 blocking, 1 change-local: the plan's narrowing of CP-629 not named in its TL notes. Ends with the unit; the same reading is Considered row 2. |
| flow findings | `flow_findings/development-implementation.md` | 0 blocking, 2 change-local: CP-618's typed name not asserted at the core (held by the committed page test `a_withdrawal_line_appearing_keeps_the_typed_text`), and a gate-environment line that ran on the host. They end with the unit; the close ran the gate in the macOS guest. |
| code-integrity report | `code-integrity-report.md` | `Integrity: pass`. No code changed; two tests of the opening's loss widened (the view checked whole against a follow-loop loss, and the late cases now compare the parts). Raised no candidate seed. |
| security report | `security-report.md` | `Security: reported`. No owner's question. Three left lines, none covered by a record. `system/projects/ka-desk/journey/tobiishi/trail/2026-12-24_keep-the-header-word-and-show-a-loss-at-once/security-report.md` line 13: uncovered. The bookkeeping tool could read neither audit's output. This is work in the shared core, not in this product: recommendation 1. Line 14: uncovered. The chrono exception holds under the default window. Not raised on the NFDR (Considered row 5). Line 15: uncovered. Neither audit command reads the exception record. Security seed recommended: recommendation 2. Commit read: e444ecafafaf1a9d3489112a75e766512b184e66. Judged on: 2026-12-24 — the committer date of the commit read, in UTC. |
| developer's closing commit | 1bdb3612 | Its divergences: one case added (a new project's default), *Running now* compared on the held walk's own line, Task 3's typed-name case carried inside the others, the generation read before `Connections::lose`, and a private `Asked` value at the `land` seam. It names per-rule revert evidence for Task 4. |
| deferred decisions | `deferred_decisions.md` | One reading set aside, owner "none — for shukuba-refine": CP-629's same-process answer. Placed here: the design's reading delivers the request and FDR R-123, and the condition that would reopen it does not occur (Considered row 2). |
| the closing commit's `Deferred:` lines | 1bdb3612 | absent — `git log -1 --format=%B 1bdb3612` holds no line beginning `Deferred:`; the integrity report says the same. |
| corrections owed | `tl_instruction.md` § Corrections owed while there | absent — the design reads `Needs a plan: yes` (`change_design.md` line 8), and `grep -n -i 'correction' tl_instruction.md` prints nothing. |
| work handed on | `change_spec.md` § Out of Scope | The station's other work is already carried by the station: reflow and typefaces, the rule-discrimination evidence, QC-36, the motion assembly, the two motion-rule tests, the panel remarks and the sign-off. *Running now* while lost, new words, the header words the product does not show yet, a header mark at a loss, the scene and move controls only fence the change and pass no work on (Considered row 3). |

## Upstream

`git log --oneline ae9a6cc2..e444ecaf -- products/ka-desk/docs` prints nothing: no product document moved since this seed's last review. Since the seed was first committed, the moves are those the earlier reviews list (DESIGN v8, SDD v11, NFDR v14), all folded and read by this unit.

No live `*_open_issues.md` exists: `ls products/ka-desk/docs/*_open_issues.md` matches nothing.

## Held

None. The document chain's state reads `ended: settled` and `pending: null` (`system/logs/chain-ka-desk-state.json`). The walk's state names only this review, its `refine` step, pending (`system/logs/chain-walk-ka-desk-state.json`), and no change chain state file exists. No change unit is open. The one folder at the root of the project's tobiishi folder, `2026-12-08_add-an-instance-on-first-use`, holds only an untracked `halt_report.md`, and that unit is sealed in the trail.

## Moves

| Move | On | Why | Source | Commit |
|---|---|---|---|---|
| modify a station | `ka-desk · shukuba · 2026-12-08_look-and-read` | The note after the tenth unit carried two older behaviours as still to fix, and both are now built, so a new dated note says so and lists the station's remaining work. The reached-when is unchanged, so this is not a re-aim. | `products/ka-desk/crates/ka-desk-core/src/domain/project_screen.rs:71-85`; `products/ka-desk/crates/ka-desk-core/src/domain/project.rs:284-289`; `products/ka-desk/crates/ka-desk-core/src/domain/desk/opening.rs:270-291`; `code-integrity-report.md` § The finding; `close_verdict.md` (close passed at 455b66b, macOS guest, 219 scenarios) | 5035ea36 |

## Considered, not moved

| Seed, station or document | Why it stays | Source |
|---|---|---|
| `ka-desk · shukuba · 2026-12-08_look-and-read` | Not reached. Its sign-off is missing, and these are still to be built: item 8's narrow and 200% reflow and offline typefaces, the rule-discrimination evidence, QC-36's warn lines, the motion assembly, the two motion-rule tests and the panel remarks. Not parked: everything still owed is this station's own work, so the next change can be walked where it stands (shape 6, against S-1's *Reached when*). Its bar was re-aimed once, on 2026-12-10, and not in this run, so asking the owner whether the station is done is not owed yet. | `ka-desk · shukuba · 2026-12-08_look-and-read` (Sign-off: "None yet."); `products/ka-desk/docs/SDD.md:331` (S-1); `products/ka-desk/web/src/motion/index.ts:3-9`; `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live` (line 31) |
| CP-629's same-process answer (the deferred decision) | No site for the form it guards against. The design's reading marks every loss of the open project's core at once unless the core answered again from a newer server process, which delivers the request and FDR R-123. The letter would only matter if the adapter answered one core's requests side by side, and it does not: each request holds the core's slot lock. CP-629 lives in the unit's spec alone, so no product document states the letter. | `products/ka-desk/crates/ka-desk-app/src/adapters/journey_server.rs:143`, `:174-175` (the per-core slot lock); `products/ka-desk/docs/fdr.md:187` (R-123); `deferred_decisions.md` |
| work fenced by `change_spec.md` § Out of Scope | Not owed. *Running now* while lost keeps CP-114 by the owner's ruling, the header words FDR R-26 names that the product does not show yet bind once a later change builds them, and the rest only fences the change. | `change_spec.md` § Out of Scope |
| the flow findings' coverage notes (CP-630 focus, CP-618 typed name, the second loss mark) | No measured failure. The close ran every scenario green, and the typed name is held by a committed page test. | `close_verdict.md`; `code-integrity-report.md` § Calls made, 1 |
| `products/ka-desk/docs/nfdr.md` QC-23 — the default window (security line 14) | No item. The NFDR names no window on purpose, and RN-30 records the owner's ruling that the default decides it. The exception holds to 2026-12-30, and its upkeep row is due that day. | `products/ka-desk/docs/nfdr.md:1033`; `system/projects/ka-desk/journey/tobiishi/trail/2026-12-24_keep-the-header-word-and-show-a-loss-at-once/security-report.md` (line 14, `## Exceptions and upkeep rows`); `system/upkeep.md:7` |
| the project card's test gate | The unit's merge added two Behave scenarios under `products/ka-desk/.behave/features/` (`ka_desk_keeps_the_headers_words_through_a_lost_server.feature`, `ka_desk_shows_a_loss_met_by_an_opening_at_once.feature`). The card's `Test command:` runs nothing over that folder. The close runs them separately. The new Rust tests are covered. | `git diff --name-only --diff-filter=A e444ecaf^1 e444ecaf -- products/ka-desk`; `system/projects/ka-desk/project.md:10`; `close_verdict.md` |
| `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`, and the three candidates in `unpicked/` | Its one station line still names what the station must reach. The candidates' order and their dependence on this seed are unchanged: the only journey commit touching the seedbed since the last review is that review's own report. `name-the-look-and-read-check-in-the-ci-obligation` is still finished work in the pool (recommendation 3). | `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live` (line 21, line 37); `git log --oneline ae9a6cc2..e444ecaf -- system/projects/ka-desk/journey/nemawashi` prints only a40f61de |
| `products/ka-desk/docs/threats.md` | The threats file states its trust boundaries and its threat classes, so no item asking for them is owed. A part holding `None.` is the product's decision. | `products/ka-desk/docs/threats.md:7-7` names a trust boundary; `products/ka-desk/docs/threats.md:20-20` names a threat class |

## Absent

- `halt_report.md` — a sealed unit produces none.
- The closing commit's `Deferred:` lines — none in 1bdb3612.
- Corrections owed — `tl_instruction.md` carries no § Corrections owed while there.
- This review ran no suite of its own. The close ran the whole suite in the macOS guest, and it passed at 455b66b (`close_verdict.md`).
