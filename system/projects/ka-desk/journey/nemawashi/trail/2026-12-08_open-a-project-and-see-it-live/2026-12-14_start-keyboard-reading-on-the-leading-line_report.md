# 宿場 Shukuba refine — `2026-12-14_start-keyboard-reading-on-the-leading-line`

*Unit `2026-12-14_start-keyboard-reading-on-the-leading-line`, sealed Tobiishi, reviewed 2026-12-23. The caller named the key, and the PM context names the same unit as sealed.
Station `2026-12-08_look-and-read` (root). Seed `2026-12-08_open-a-project-and-see-it-live` (root). Starting commit: 66fdbf588b0db801c327d11d4cac83e16b1bf0b6. Unit commits: `git log 66fdbf58^1..66fdbf58^2`.*

The unit sealed after the earlier review of its halt, so this review replaces that one whole. Focus now starts on the leading line, and the Rust cycle checks are in and passing. The station is not reached: its sign-off is absent and its own work remains. The route holds, and the next change can be walked where the station stands.

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | sweep the product's companions | owner | `<CORE>/launchers/product-docs/launcher.sh ka-desk` | — | Moves rows 2–3 |
| 2 | walk the next change | owner | `<CORE>/launchers/walk/launcher.sh ka-desk` | 1 | Considered row 1; Moves row 1 |
| 3 | the owner's act | owner | none — walk that station yourself, then resume with `<CORE>/launchers/build-idea/launcher.sh ka-desk` | 2 | Considered row 1 |
| 4 | re-run the card | Principal PM | none — `<CORE>/launchers/product-card/launcher.sh ka-desk`, which adds that run to the card | — | Considered row 9 |
| 5 | route across projects | Principal PM | none — a `principal-pm:` session, on that recommendation | — | recommendation 1 |
| 6 | cut a seed | Principal PM | none — answered by `nemawashi-refine` after the seed's retire, which writes new product work onto the product's documents for `seeds-from-product-docs` to cut, and cuts work no document should state through `seeds-from-idea` | — | recommendation 2 |
| 7 | drop a seed | Principal PM | none — decided by `nemawashi-refine` after the seed's retire, which runs the drop itself | — | recommendation 3 |

Row 2 waits on row 1 because the next unit builds against the approved look, and the design companion the sweep folds may move it. Row 3 is the real-Mac sign-off, written after row 2 as the station's last part, not as leave to skip the work the station still owes.

## Read

| Artifact | Where | What it said, in a line |
|---|---|---|
| flow findings | `flow_findings/development-specs.md` | 0 blocking, 5 change-local, 0 skill-general. The one with a route bearing: no rule covers opening a view that supplies no leading line, or opening while the server is already unreachable (Considered row 6). |
| flow findings | `flow_findings/development-design.md` | 0 blocking, 5 change-local. Moved core files get part names SDD § 3 does not hold (Moves row 3); the instance rows sit under `project-view` with no stated reason (Considered row 7). |
| flow findings | `flow_findings/development-plan.md` | 2 blocking, 3 change-local, 1 skill-general. Both blocking findings say the plan was not redone after the design was amended (no task for the four loop repairs; Tasks 1, 5 and 8 still name `cargo-modules`). The repair commits and the green close discharged both, and they end with the unit (Considered row 5). The skill-general one is the machinery's. |
| flow findings | `flow_findings/development-implementation.md` | 0 blocking, 1 change-local: the card's `Test command:` sets no cargo feature, so `ka-desk-app`'s `tests/native_fakes.rs` (8 cases) and `tests/reduced_motion.rs` (4 cases) compile to nothing in the gate. It is addressed to the PM (Considered row 9). |
| code-integrity report | `code-integrity-report.md` | `Integrity: pass`, reviewed twice; the second review covers the import-graph repair. It left one call to the architect, the detector's three missed spellings, which the format gate already rejects. It raised no candidate seed. |
| security report | `security-report.md` | `Security: reported`; no owner's question. Three left lines, none covered by a record. `system/projects/ka-desk/journey/tobiishi/trail/2026-12-14_start-keyboard-reading-on-the-leading-line/security-report.md` line 13: uncovered; the bookkeeping tool could read neither audit's output. Work in the shared core, not this product: recommendation 1. Line 14: uncovered; the chrono exception was renewed under the default window. Not raised on the NFDR (Considered row 4). Line 15: uncovered; neither audit command reads the exception record. Security seed recommended: recommendation 2. Commit read: 66fdbf588b0db801c327d11d4cac83e16b1bf0b6. Judged on: 2026-12-23 — the committer date of the commit read, in UTC. |
| developer's closing commit | dfd7c741 | It replaces the earlier closing commit, 0e30f8d9. The deferrals of tasks 5 and 8 are dropped as delivered. It replaces `cargo-modules` with `crawk`, as NFDR version 14 does, and moves one fixture's time budget to the existing production limit. The checks ran on the host; the guest run was the close's. |
| deferred decisions | `deferred_decisions.md` | One entry, owner none: focus on a waiting item and on a resting next move. Neither form occurs in the product (Considered row 3). |
| the closing commit's `Deferred:` lines | dfd7c741 | absent — `git log -1 --format=%B dfd7c741 \| grep -c '^Deferred:'` prints 0. |
| corrections owed | absent — `change_design.md` reads Needs a plan: yes, and `tl_instruction.md` holds no Corrections owed while there section | None owed. |
| work handed on | `change_spec.md` § Out of Scope | Reflow, offline typefaces, scene and availability transitions, logging and the motion assembly are already this station's own, and the station's new note lists them. Waiting and resting forms do not occur (Considered row 3). The sign-off stays the owner's. |

## Upstream

`git log --since=2026-12-08T15:55:34+01:00 --name-status -- products/ka-desk/docs/`, from the seed's first commit. Since the last review of this unit, two commits moved the documents. 9d69e618 answered the architecture companion's two items. f35d1e5d folded them into NFDR version 14: QC-47 names `crawk`, QC-5 keeps `ports` from importing `domain`, RN-31 names the loops that stood, and RN-38 records that one of ADR-0008's reasons no longer holds. The companion was then removed. The route follows from this only through the station's note (Moves row 1). Everything earlier was answered in this seed's earlier reports.

No live `*_open_issues.md` existed at the start. This run opens two: `products/ka-desk/docs/DESIGN_open_issues.md` and `products/ka-desk/docs/SDD_open_issues.md`.

## Held

None. The document chain's state reads `ended: settled` and `pending: null` (`system/logs/chain-ka-desk-state.json`). The walk's state names only this review, its `refine` step, pending (`system/logs/chain-walk-ka-desk-state.json`). No change unit is open: the one folder at the root of the project's tobiishi folder, `2026-12-08_add-an-instance-on-first-use`, is untracked leftover, and that unit is sealed in the trail.

## Moves

| Move | On | Why | Source | Commit |
|---|---|---|---|---|
| modify a station | `ka-desk · shukuba · 2026-12-08_look-and-read` | Its last note described a halted unit and a cycle check still to be settled. Both facts are now false, so a new dated note says what is on `main` and lists the station's remaining work, adding the missing sun. The owner's remarks are now open. The reached-when is unchanged. | `products/ka-desk/web/src/view/project-view.ts:207`; `products/ka-desk/crates/ka-desk-core/tests/architecture.rs:57`; `products/ka-desk/crates/ka-desk-app/tests/architecture.rs:448`; `system/projects/ka-desk/project.md:12-13`; f35d1e5d; `close_verdict.md` (close passed, macOS guest); `products/ka-desk/docs/DESIGN.md:517-518` against `products/ka-desk/web/src/view/scene.ts:5-6,32-35,86`; `products/ka-desk/web/src/motion/index.ts:33` | 18ad2eba |
| raise a companion item | `products/ka-desk/docs/DESIGN_open_issues.md` § 3.1, opened from `design_open_issues_template.md` | The owner asked for the clouds to be removed, and the design language's motion table keeps them as the sky plane. A unit cannot build to both, and the design seat decides. | `products/ka-desk/docs/DESIGN.md:519`; `system/projects/ka-desk/docs/feedbacks/after Mark every change of state live/feedback.md:11` at the starting commit; `products/ka-desk/web/src/view/scene.ts:5-6` | 44af7218 |
| raise a companion item | `products/ka-desk/docs/SDD_open_issues.md` § 5.1, opened from `sdd_open_issues_template.md` | SDD § 3 names no part that owns the values the core's ports now carry, or the core's error type, so the design had to make up part names for them. I am not sure it needs a part rather than a sentence, and the item says so. | `products/ka-desk/docs/SDD.md:102-116`; `products/ka-desk/crates/ka-desk-core/src/ports/` (`failure.rs`, `warning.rs`, `log.rs`, `readings.rs`, `settings.rs`); `products/ka-desk/crates/ka-desk-core/src/error.rs`; `flow_findings/development-design.md`, its first finding | f6c4869c |

## Considered, not moved

| Seed, station or document | Why it stays | Source |
|---|---|---|
| `ka-desk · shukuba · 2026-12-08_look-and-read` | Not reached: its sign-off is absent, and narrow and 200% reflow, the offline typefaces, the two step and reading transitions, QC-36's warn lines, the motion assembly and the sun are still to be built. Not parked, because the next change can be walked where it stands: each thing still owed is this station's own work, and the bar is S-1's *Reached when*. Its bar was re-aimed once, on 2026-12-10, and not in this run, so asking the owner whether the station is done is not owed yet. | `ka-desk · shukuba · 2026-12-08_look-and-read` (line 63, Sign-off); `products/ka-desk/docs/SDD.md` § 6 S-1 *Reached when*; `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live` (line 31) |
| `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live` | Its one station line still names what the station must reach, and no line states the replaced tool, the loops or the halt. | `grep -n "cargo-modules\|halted" seed.md` in the seed's folder prints nothing |
| waiting items and resting next moves | The forms do not occur: the core draws fixed lines for what the server cannot give and supplies no waiting-item or resting form. No carrier is added for a form with no site. | `products/ka-desk/crates/ka-desk-core/src/domain/project_screen.rs:59,164-169,199-215`; `deferred_decisions.md` |
| `products/ka-desk/docs/nfdr.md` QC-23 — the default window (security line 14) | No item. The NFDR names no window on purpose, and RN-30 records the owner's ruling that the default decides it. Raising the line again would ask a question already answered. | `products/ka-desk/docs/nfdr.md:326-333,1033`; security report line 14 |
| the plan's two blocking findings | They end with the unit. The architect amended the design (1843ac6f), the developer delivered the loop repairs and the `crawk` checks (0ec71456, 0ed03ea8), and the close ran the whole suite green, so no work they name is left without an owner. | `flow_findings/development-plan.md`; `close_verdict.md`; dfd7c741 |
| opening with no leading line, or with the server already unreachable | No measured failure and no site. The base falls back to the whole section, and no test or record shows that opening failing. The station's items 3 and 6 already cover refusal and loss. | `flow_findings/development-specs.md`, its last finding; `products/ka-desk/web/src/view/project-view.ts:207` |
| the instance rows placed under `project-view` | Not an SDD gap. The rows are renderable view records, which SDD § 3 gives to `project-view`. Instance selection, which it gives to `instance-session`, stays there. | `products/ka-desk/docs/SDD.md:104,106`; `products/ka-desk/crates/ka-desk-core/src/domain/screen/instance_rows.rs` |
| the owner's remarks after trying the app | They are now open. Only the clouds disagree with `DESIGN.md`, and that is Moves row 2. The rest — the road, the gate, the sun, the status that is hard to read, the station card — are read against S-1's approved look before a unit takes them. The station's note carries that reading. This run made it only for the sun and the clouds. | `system/projects/ka-desk/docs/feedbacks/after Mark every change of state live/feedback.md` at the starting commit; Moves row 1 |
| the project card's test gate | The unit's merge added three Behave scenarios under `products/ka-desk/.behave/features/` (`ka_desk_keeps_independent_mark_ages_while_reading.feature`, `ka_desk_preserves_keyboard_reading_through_live_updates.feature`, `ka_desk_starts_keyboard_reading_on_the_leading_line.feature`), and the card's `Test command:` runs nothing over that folder. The close runs them separately (165 scenarios passed). The same gate also builds `ka-desk-app` without its `test-bridge` feature, so `tests/native_fakes.rs` and `tests/reduced_motion.rs` compile to nothing there. Both are the card's, and one card run settles both. | `git diff --name-only --diff-filter=A 66fdbf58^1 66fdbf58 -- products/ka-desk`; `system/projects/ka-desk/project.md:10`; `close_verdict.md`; `flow_findings/development-implementation.md` |
| the three candidates in `unpicked/` | Their order and their dependence on this seed are unchanged. `name-the-look-and-read-check-in-the-ci-obligation` is still finished work in the pool (recommendation 3). | `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live` (line 37); `ls system/projects/ka-desk/journey/nemawashi/unpicked/` |
| `products/ka-desk/docs/threats.md` | The threats file states its trust boundaries and its threat classes, so no item asking for them is owed. A part holding `None.` is the product's decision. | `products/ka-desk/docs/threats.md:7-7` names a trust boundary; `products/ka-desk/docs/threats.md:20-20` names a threat class |

## Absent

- `halt_report.md` — a sealed unit produces none.
- The closing commit's `Deferred:` lines — none in dfd7c741.
- A `## Corrections owed while there` section in `tl_instruction.md`.
- This review ran no suite of its own. The close ran the whole suite in the macOS guest, and it passed at 5b902f95 (`close_verdict.md`).
