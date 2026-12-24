# 宿場 Shukuba refine — `2026-12-23_mark-step-and-reading-changes-live`

*Unit `2026-12-23_mark-step-and-reading-changes-live`, sealed Tobiishi, reviewed 2026-12-24. The caller named the key, and the PM context names the same unit as sealed.
Station `2026-12-08_look-and-read` (root). Seed `2026-12-08_open-a-project-and-see-it-live` (root). Starting commit: c98ec27fe205663c98a4557093229a6f106171a1. Unit commits: `git log c98ec27f^1..c98ec27f^2`.*

The running step now moves its stone, and *Running now* says when either of its two readings goes or comes back. The station is not reached. Its sign-off is missing and it still has work of its own, now including two parts of UX-I8 this unit handed on. The route holds, and the next change can be walked where the station stands.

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
| flow findings | `flow_findings/development-specs.md` | 0 blocking, 5 change-local: case lists that leave rules without a named case, mechanism stated in rules, verified-claims rows wider than their runs, and the header narrowing recorded only under Out of Scope. The code-integrity pass added nine tests for the missing cases; the header narrowing is placed (Moves row 1). |
| flow findings | `flow_findings/development-design.md` | 0 blocking, 3 change-local: no row for a line kept through another screen, no case for reordered steps, a wrong test count. They end with the unit (Considered row 5). |
| flow findings | `flow_findings/development-plan.md` | 0 blocking, 2 change-local: a design file the plan left silent, and tasks editing one file with no stated order. They end with the unit. |
| flow findings | `flow_findings/development-implementation.md` | 0 blocking, 5 change-local: the clippy and `--locked` verdicts, a false "only" for `mut`, the TypeScript lint gate accounted for nowhere (Considered row 6), no per-rule red for Task 8, and two `desk.rs` additions it calls arguable for `desk-dispatch` (Considered row 4). |
| code-integrity report | `code-integrity-report.md` | `Integrity: pass`. Added nine tests, fixed a race in two Behave age-watch steps (one from an earlier change, boy-scout), put a doc comment back. Left the motion assembly in `web/src/motion/index.ts` to the PM, which the station already carries. Raised no candidate seed. |
| security report | `security-report.md` | `Security: reported`; no owner's question. Three left lines, none covered by a record. `system/projects/ka-desk/journey/tobiishi/trail/2026-12-23_mark-step-and-reading-changes-live/security-report.md` line 11: uncovered. The bookkeeping tool could read neither audit's output. This is work in the shared core, not this product: recommendation 1. Line 12: uncovered. The chrono exception holds under the default window. Not raised on the NFDR (Considered row 7). Line 13: uncovered. Neither audit command reads the exception record. Security seed recommended: recommendation 2. Commit read: c98ec27fe205663c98a4557093229a6f106171a1. Judged on: 2026-12-24 — the committer date of the commit read, in UTC. |
| developer's closing commit | d81af6a1 | Its divergences: a sixth public-items line, the `index.ts` wiring, a hand-written `PartialEq` on `Marked`, and a design gap repaired in `publish_if_changed` (`without_moves`). Each has its reason. Task 4, 5, 9 and 13 cases that held before the change are named. |
| deferred decisions | `deferred_decisions.md` | Two record gaps, owner none: the header's mark when `read_walk_states` goes or comes back, and the journey reading's lines staying through the same project opened again. Both trace to UXD UX-I8, which S-1 traces, and both now sit on the station (Moves row 1). |
| the closing commit's `Deferred:` lines | d81af6a1 | absent — `git show -s --format=%B d81af6a1 \| grep -c '^Deferred:'` prints 0. |
| corrections owed | `tl_instruction.md` § Corrections owed while there | absent — the design reads `**Needs a plan:** yes` (`change_design.md` line 8), and the plan holds no such section. |
| work handed on | `change_spec.md` § Out of Scope | The header mark and the journey lines on reopening land on the station (Moves row 1). The station's other work (reflow and typefaces, QC-36, the motion assembly, the two motion-rule tests, the panel remarks, the sign-off, the rule-discrimination evidence) is already carried by it. Movement for gates and posts, the chain of steps as stones, waiting items, and move or answer controls only fence the change and pass no work on (Considered rows 2–3). |

## Upstream

`git log --oneline 824a4d0c..c98ec27f -- products/ka-desk/docs` prints nothing: no product document moved since this seed's last review. Since the seed was first committed, the moves are those the last review lists (DESIGN v8, SDD v11, NFDR v14), all folded and read by this unit.

No live `*_open_issues.md` exists: `ls products/ka-desk/docs/*_open_issues.md` matches nothing.

## Held

None. The document chain's state reads `ended: settled` and `pending: null` (`system/logs/chain-ka-desk-state.json`). The walk's state names only this review, its `refine` step, pending (`system/logs/chain-walk-ka-desk-state.json`), and no change chain state file exists. No change unit is open: the one folder at the root of the project's tobiishi folder, `2026-12-08_add-an-instance-on-first-use`, holds no tracked file, and that unit is sealed in the trail.

## Moves

| Move | On | Why | Source | Commit |
|---|---|---|---|---|
| modify a station | `ka-desk · shukuba · 2026-12-08_look-and-read` | The unit handed on two UX-I8 gaps with no owner, each with a site in the product, and S-1 traces UX-I8; a new dated note carries both and says which of the 2026-12-14 deferrals are now built. The reached-when is unchanged, so this is not a re-aim. | `deferred_decisions.md`; `products/ka-desk/crates/ka-desk-core/src/domain/change_marks.rs:185-188`; `products/ka-desk/crates/ka-desk-core/src/domain/desk/opening.rs:225`; `products/ka-desk/docs/UXD.md` UX-I8; `products/ka-desk/docs/SDD.md:32` (S-1 traces UX-I7–UX-I11); `close_verdict.md` (close passed, macOS guest, 203 scenarios) | 8d30b8bd |

## Considered, not moved

| Seed, station or document | Why it stays | Source |
|---|---|---|
| `ka-desk · shukuba · 2026-12-08_look-and-read` | Not reached: its sign-off is missing, and item 8's narrow and 200% reflow and offline typefaces, the two UX-I8 gaps, QC-36's warn lines, the motion assembly, the two motion-rule tests and the panel remarks are still to be built. Not parked: everything still owed is this station's own work, so the next change can be walked where it stands (shape 6). Its bar was re-aimed once, on 2026-12-10, and not in this run, so asking the owner whether the station is done is not owed yet. | `ka-desk · shukuba · 2026-12-08_look-and-read` (line 67, Sign-off); `products/ka-desk/docs/SDD.md:329` (S-1 *Reached when*); `products/ka-desk/web/src/motion/index.ts:36` |
| movement for gates and posts, and stones that leave | Not owed. They are marked today and a leaving stone goes at once, as the spec rules; the request asked only for the running step's movement. | `change_spec.md` § Out of Scope |
| the chain of steps as stones, waiting items in the scene | No reading gives the chain (SDD RN-21) and the core gives no waiting item in this build, so neither form occurs. Drawing either would show what the server does not give. | `products/ka-desk/docs/SDD.md:329`; `ka-desk · shukuba · 2026-12-08_look-and-read` (line 63) |
| `without_moves` and `stamp_first_shown` in `desk.rs` | Not moved. SDD § 3 gives `desk-dispatch` "publishing each revisioned view", and what counts as a changed view for publishing is that part's; the code-integrity pass placed both there. The audit itself calls it arguable, and no misplacement is measured. | `products/ka-desk/docs/SDD.md:109`; `code-integrity-report.md` § Placement; `flow_findings/development-implementation.md`, its last finding |
| the design and spec case gaps | Not route work. The code-integrity pass added the missing cases, the line through another screen has its tests (`desk/tests/change_marks.rs:258`, `change_marks/moves.rs:134`), and the close ran the whole suite green. | `code-integrity-report.md` § The tests added or fixed; `close_verdict.md` |
| the TypeScript lint gate | No occurrence. The packet's lint gate (`oxlint --type-aware --deny-warnings`, `web/package.json:12`) binds every change through the packet; this unit's developer did not account for it, which ends with the unit. No lint failure was measured, and CI for the packet's gates is the install seed's work. | `flow_findings/development-implementation.md`, its third finding; `ka-desk · nemawashi · 2026-11-25_install-ka-desk-from-a-disk-image` |
| `products/ka-desk/docs/nfdr.md` QC-23 — the default window (security line 12) | No item. The NFDR names no window on purpose, and RN-30 records the owner's ruling that the default decides it. The exception holds to 2026-12-30, and its upkeep row is due that day. | `products/ka-desk/docs/nfdr.md:1033`; `products/ka-desk/checks/deps/advisory_exceptions.toml:1-13`; `system/upkeep.md:7` |
| `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`, and the three candidates in `unpicked/` | Its one station line still names what the station must reach, and the candidates' order and dependence on this seed are unchanged. `name-the-look-and-read-check-in-the-ci-obligation` is still finished work in the pool (recommendation 3). | `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live` (line 21, line 37) |
| the project card's test gate | The unit's merge added three Behave scenarios under `products/ka-desk/.behave/features/` (`ka_desk_keeps_stones_still_while_motion_is_stopped_and_lets_a_leaving_stone_go_at_once.feature`, `ka_desk_moves_the_stone_of_a_step_that_changes.feature`, `ka_desk_says_when_a_running_now_reading_stops_being_given_or_is_given_again.feature`). The card's `Test command:` runs nothing over that folder; the close runs them separately. The new Rust and vitest tests are covered. | `git diff --name-only --diff-filter=A c98ec27f^1 c98ec27f -- products/ka-desk`; `system/projects/ka-desk/project.md:10`; `close_verdict.md` |
| `products/ka-desk/docs/threats.md` | The threats file states its trust boundaries and its threat classes, so no item asking for them is owed. A part holding `None.` is the product's decision. | `products/ka-desk/docs/threats.md:7-7` names a trust boundary; `products/ka-desk/docs/threats.md:20-20` names a threat class |

## Absent

- `halt_report.md` — a sealed unit produces none.
- The closing commit's `Deferred:` lines — none in d81af6a1.
- Corrections owed — the plan carries no § Corrections owed while there.
- This review ran no suite of its own. The close ran the whole suite in the macOS guest, and it passed at b0fd7b4 (`close_verdict.md`).
