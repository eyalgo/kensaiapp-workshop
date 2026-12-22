# 宿場 Shukuba refine — `2026-12-09_keep-the-project-view-truthful`

*Unit `2026-12-09_keep-the-project-view-truthful`, sealed Tobiishi, reviewed 2026-12-10.
Station `look-and-read` (root). Seed `2026-12-08_open-a-project-and-see-it-live`.*

The caller named the key. `CONTEXT_PM.md` names the same key with `**Status:** Sealed`. The station
was resolved from the unit's `Shukuba:` trailers (`2026-12-08_look-and-read`), and the seed from the
station's item line.

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | sweep the product's companions | owner | `<CORE>/launchers/product-docs/launcher.sh ka-desk` | — | the companion item raised (architecture companion § 3.1) |
| 2 | walk the next change | owner | `<CORE>/launchers/walk/launcher.sh ka-desk` | 1 | Considered row 1 |
| 3 | re-run the card | Principal PM | none — `<CORE>/launchers/product-card/launcher.sh ka-desk`, which adds that run to the card | — | Considered row 3 |
| 4 | cut a seed | Principal PM | none — answered by `nemawashi-refine` after the seed's retire, which writes new product work onto the product's documents for `seeds-from-product-docs` to cut, and cuts work no document should state through `seeds-from-idea` | — | recommendation 1 |
| 5 | route across projects | Principal PM | none — a `principal-pm:` session, on that recommendation | — | recommendation 2 |
| 6 | drop a seed | Principal PM | none — decided by `nemawashi-refine` after the seed's retire, which runs the drop itself | — | recommendation 3 |

Row 2 waits on row 1 because the station's machine bar runs `cargo test -p ka-desk-app --test
architecture`, whose layer the NFDR defines, and the sweep may change that definition when it folds
§ 3.1.

## Read

| Artifact | Where | What it said, in a line |
|---|---|---|
| flow findings | `ka-desk · tobiishi · 2026-12-09_keep-the-project-view-truthful`, `flow_findings/development-specs.md` | 0 blocking, 5 change-local (the in-between state of a return, a loss with a changed offer, CP-115's "reach", two unlogged decisions, unchanged behaviours not shown at the base), 0 skill-general |
| flow findings | the same, `flow_findings/development-content.md` | 0 blocking, 2 change-local: the return label can sit beside "No seed is picked." (carried by the station, Moves row 2), and two mis-cited sources in `change_text.md` (ends with the unit) |
| flow findings | the same, `flow_findings/development-design.md` | 0 blocking, 6 change-local (CP-115 focus read from code and not run, coverage gaps, the architecture test's reason, joined jobs), 1 skill-general (no import-cycle check in design → kaizen `design-file-layout-checks-import-cycles`, not the route's) |
| flow findings | the same, `flow_findings/development-plan.md` | 3 blocking: Task 8's absence claim (skill-general → kaizen `plan-already-green-absence-claim-is-searched`), Task 8's lost-state field value, and Task 3's `seen_at` rule against an existing test. The developer settled all three and integrity took each reading (`code-integrity-report.md` § Calls made 1–3). 2 change-local non-blocking, 1 skill-general non-blocking (→ kaizen `plan-gate-covers-existing-tests-a-behaviour-change-reaches`) |
| flow findings | the same, `flow_findings/development-implementation.md` | 0 blocking, 4 change-local (cases counted by name, rule-discrimination lines missing for Task 5, doc examples for the new `words` constants, no format check recorded; integrity shows rustfmt clean), 0 skill-general |
| code-integrity report | the same, `code-integrity-report.md` | `Integrity: pass`, no bug. Three tests added, one corrected. Handed on: the import cycle inside `project_screen` (call 4, deferred decisions entry 2), for the route. |
| security report | the same, `security-report.md` | `Security: reported`, no holes in the code. Four lines under § Left for the PM, none with a covering record (the register lists each as "not accepted"). `system/projects/ka-desk/journey/tobiishi/trail/2026-12-09_keep-the-project-view-truthful/security-report.md` line 9: the bookkeeping tool cannot read `cargo audit` or `pnpm audit` output; work in the shared core, recommendation 2. `…/security-report.md` line 10 is carried by this report's `## Absent` line for `products/ka-desk/docs/threats.md`. `…/security-report.md` line 11: default window used for RUSTSEC-2026-0543; the NFDR already states it names no window on purpose (Considered row 5). `…/security-report.md` line 12: no audit reads the exception record; security seed recommended: recommendation 1. Commit read: c1068e180ca303ae53d3383d2c0f756cc6bdb8f0. Judged on: 2026-12-09 — the committer date of the commit read, in UTC. |
| developer's closing commit | 6a8fcec7 | "implementation complete". Divergences recorded: `seen_at` recorded only when the slot takes an answer or on a loss, `now` taken per core, a repaired fixture in `desk/tests.rs` (3502ce18), Task 8's scan narrowed to the five parts' words and exact keys, and the lost-state field asserted withdrawn. One instruction case counted as not delivered (Task 8's whole-body scan). |
| deferred decisions | the same, `deferred_decisions.md` | Two entries, both "Owner: none — for shukuba-refine". (1) `ka-desk-core` has no required architecture test. (2) `project_screen` and its children import each other. Both now go to the architecture companion § 3.1 (Moves row 3), because no NFDR obligation checks a unit's internal modules and the product pins no `cargo-modules`. |
| the closing commit's `Deferred:` lines | 6a8fcec7 | absent — no line begins `Deferred:` (`git log -1 --format=%B 6a8fcec7 \| grep -n '^Deferred:'` prints nothing) |
| corrections owed | `tl_instruction.md` § Corrections owed while there (the design reads `Needs a plan: yes`) | absent — the plan has no such section (`grep -n '^## ' tl_instruction.md` → Project layout, TL Review Notes, Gate environment inputs) |
| work handed on | `change_spec.md` § Out of Scope | The look, motion, pause, focus start, reflow, offline typefaces, `look-and-read.spec.ts` and the sign-off are the open station's own bar (items 5, 7, 8, the machine bar, § Sign-off). QC-36's warn lines are item 10 of the same station. The place in the chain is settled by SDD v9 (Moves rows 1 and 2). Other forms of "run", other readings withdrawn and announcing a withdrawal only fence; they hand nothing on. |

## Upstream

`git log --since=2026-12-08T15:55:34+01:00 --name-status -- products/ka-desk/docs` (the seed's first
commit). What the earlier refines listed is unchanged. Since the last one:

- 2e64235b → 3d1abd31 → 87518da1 → 061d85d4, SDD v9: S-1's running step's place in the chain says it
  cannot be shown yet (RN-21); the SDD companion closed to `trail/sdd/cycle-7.md`. The seed's
  checklist line and station item 5 still said the step is named with its place; both now say what
  S-1 says (Moves rows 1 and 2).

Live `*_open_issues.md` before this run: none (`find products/ka-desk/docs -name '*_open_issues.md'`
printed nothing). After it: `architecture_open_issues.md`, raised here.

## Held

None. `system/logs/chain-ka-desk-state.json` reads `ended: settled`, `pending: null`, so no product
chain is in flight. `system/logs/chain-walk-ka-desk-state.json` names this unit with `pending: refine`,
which is this run. No change unit is open: the only folder at `journey/tobiishi/`'s root is the
untracked one holding the first unit's `halt_report.md` and no `change_request.md` (Considered row 9).

## Moves

| Move | On | Why | Source | Commit |
|---|---|---|---|---|
| modify a seed | `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live` | Shape 3: the checklist line said running now names the step and its place in the chain; SDD v9 now asks only that the place says it cannot be shown yet. Rewritten, with a dated divergence line. | `products/ka-desk/docs/SDD.md` line 326; 061d85d4; `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live` (line 21, before the edit) | f574bb91 |
| modify a station | `ka-desk · shukuba · 2026-12-08_look-and-read` | The same fact in item 5 is rewritten to S-1's words (a re-aim, the first any refine has made of this bar). A dated note says the two defects the 2026-12-09 note handed here are fixed, and carries the content audit's finding that the return label "Open stations and picked seed shown again" is drawn in the same part as "No seed is picked.", so it reads as saying a seed is picked. | `products/ka-desk/crates/ka-desk-core/src/domain/project_screen/stands.rs` lines 16–27; `products/ka-desk/crates/ka-desk-core/src/domain/words.rs` lines 212, 234, 244, 249; `flow_findings/development-content.md` (first finding) | f574bb91 |
| raise a companion item | `products/ka-desk/docs/architecture_open_issues.md` § 3.1, opened from `architecture_open_issues_template.md` | Shape 5 and both deferred decisions: NFDR layer 6 checks only the graph between units, the shared doctrine asks each multi-module unit for a cycle check and its public items, the product pins no `cargo-modules`, and three cycles stand today. Which check ka-desk adopts and its pin are the NFDR's call. | `products/ka-desk/docs/nfdr.md` line 579; `products/ka-desk/crates/ka-desk-core/src/domain/project_screen.rs` lines 9–11, `project_screen/running.rs` line 5, `project_screen/stands.rs` line 6, `project_screen/changed.rs` line 6; `deferred_decisions.md` (both entries); `code-integrity-report.md` § Calls made 4 | f7174899 |

## Considered, not moved

| Seed, station or document | Why it stays | Source |
|---|---|---|
| `ka-desk · shukuba · 2026-12-08_look-and-read` | Not reached, and reachable where it stands (shape 6): the scene and motion, pause, focus start, reflow, `look-and-read.spec.ts`, the timing proof and the sign-off are the station's own work, and the place in the chain now asks only words the product already draws. Its next change is owed. No owner's-act row: changes are still owed before the sign-off, and its bar has been re-aimed once, by this run (Moves row 2), which is under two. | `products/ka-desk/docs/SDD.md` line 326; `ls products/ka-desk/web/src` (no `motion/`); `ls products/ka-desk/web/tests/e2e` (no `look-and-read.spec.ts`); `ka-desk · shukuba · 2026-12-08_look-and-read` § Sign-off ("None yet."); `products/ka-desk/crates/ka-desk-core/src/domain/words.rs` line 213 |
| `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live` | Its one station is unticked and open, so no retire is owed. | `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live` (line 21) |
| `products/ka-desk/.behave/features/` | The merge added three feature files and a steps file there. The card's `Test command:` runs no `behave`, so they run outside the gate. The earlier refines named the same folder, and the card has not changed. A `re-run the card` row is owed again. | `git diff --name-only --diff-filter=A c1068e18^1 c1068e18` → 3 `.feature` files under `products/ka-desk/.behave/features/`; `system/projects/ka-desk/project.md` `Test command:` |
| `products/ka-desk/crates/ka-desk-app/tests/journey_withdrawal.rs` | Added by the merge, and covered: the card runs `cargo test -p ka-desk-app`. | `git diff --name-only --diff-filter=A c1068e18^1 c1068e18`; `system/projects/ka-desk/project.md` `Test command:` |
| `products/ka-desk/docs/nfdr.md` QC-23 (security report line 11, default window) | The NFDR already says it names no window on purpose and that the security step flags each exception for this (RN-30), so a second item would ask what the document has answered. | `products/ka-desk/docs/nfdr.md` § 2 QC-23 and RN-30; fe46b5d6 |
| CP-115's focus index (design finding 1) | Read from code and not run, so no occurrence is cited: a form that could occur does not occur. A later unit on the station may test it. | `flow_findings/development-design.md` (first finding: "Read from the code, not run") |
| plan's three blocking findings | Each was settled inside the unit, and integrity took the developer's reading as the only one under which the kept tests hold. Nothing is owed on the route; the skill-general one is kaizen's. | `code-integrity-report.md` § Calls made 1–3; 3502ce18; 6a8fcec7 |
| the other change-local flow findings (19) | Each is about this unit's own records or tests and ends with it. None names work that has no owner. | the five `flow_findings/*.md` above |
| the untracked folder of the first unit's key at the change units' root | Unchanged since the earlier refines. It holds only the `halt_report.md` of that unit's first failed worktree creation, and that unit sealed. A review does not delete files. | `git status --short` → `?? system/projects/ka-desk/journey/tobiishi/2026-12-08_add-an-instance-on-first-use/` |
| `ka-desk · nemawashi · 2026-11-25_install-ka-desk-from-a-disk-image`, `ka-desk · nemawashi · 2026-12-08_pick-a-seed-and-see-the-result` | Each rests on this seed's app. Nothing the unit found touches them. | their *Relation* sections |

## Absent

- `products/ka-desk/docs/threats.md` — the product has no threats file, so nobody has looked at its trust boundaries and threat classes, and no item asking for them is owed.
- The halt report: a sealed unit produces none in its trail folder.
- The plan's § Corrections owed while there: `tl_instruction.md` has no such section.
- The closing commit's `Deferred:` lines: none in 6a8fcec7.
