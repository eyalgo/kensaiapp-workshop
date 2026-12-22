# 宿場 Shukuba refine — `2026-12-10_set-the-scene-moving-and-let-it-stop`

*Unit `2026-12-10_set-the-scene-moving-and-let-it-stop`, sealed Tobiishi, reviewed 2026-12-10.
Station `look-and-read` (root). Seed `2026-12-08_open-a-project-and-see-it-live`.*

The caller named the key. `CONTEXT_PM.md` names the same key with `**Status:** Sealed`. The station
was resolved from the unit's `Shukuba:` trailers (`2026-12-08_look-and-read` on every unit commit),
and the seed from the station's item line. Starting commit: efe791422fe0eb44ba706cb09cc3fd77d464d9b3,
the unit's merge.

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | sweep the product's companions | owner | `<CORE>/launchers/product-docs/launcher.sh ka-desk` | — | the companion items raised (architecture companion §§ 3.1, 3.2; DESIGN companion § 3.1) |
| 2 | walk the next change | owner | `<CORE>/launchers/walk/launcher.sh ka-desk` | 1 | Considered row 1 |
| 3 | re-run the card | Principal PM | none — `<CORE>/launchers/product-card/launcher.sh ka-desk`, which adds that run to the card | — | Considered row 3 |
| 4 | route across projects | Principal PM | none — a `principal-pm:` session, on that recommendation | — | recommendation 1 |
| 5 | cut a seed | Principal PM | none — answered by `nemawashi-refine` after the seed's retire, which writes new product work onto the product's documents for `seeds-from-product-docs` to cut, and cuts work no document should state through `seeds-from-idea` | — | recommendation 2 |
| 6 | drop a seed | Principal PM | none — decided by `nemawashi-refine` after the seed's retire, which runs the drop itself | — | recommendation 3 |

Row 2 waits on row 1 because the station's remaining work builds under the records the sweep may
move: the architecture check asserts QC-12's adapter list and QC-25's entry points, and the entrance
of the panel holding focus is the DESIGN item.

## Read

| Artifact | Where | What it said, in a line |
|---|---|---|
| flow findings | `ka-desk · tobiishi · 2026-12-10_set-the-scene-moving-and-let-it-stop`, `flow_findings/development-specs.md` | 1 blocking, skill-general (the spec closed the list of Behave steps it made false at three and a fourth was false → kaizen `specs-closed-list-of-broken-tests-unverified`; the scenario was repaired in 64bad96d, so nothing is left on the route). 3 change-local (CP-473's no-ball case cannot occur; CP-479/CP-480/CP-488 collide for the focused panel — Moves row 3; two Verified Claims rows prove less than they say). 1 more skill-general (→ kaizen `specs-rules-assign-work-to-downstream-steps`). |
| flow findings | the same, `flow_findings/development-design.md` | 0 blocking, 8 change-local. The `index.ts` departure is Moves row 1 (2). The deferred entry for the focused panel understates that it departs from CP-479 as well: Moves row 3. The `test-bridge` tests the card's gate does not run: Considered row 3. The rest were settled by the plan or integrity. |
| flow findings | the same, `flow_findings/development-plan.md` | 0 blocking, 5 change-local (a confirmation over the project view untested — integrity added it; the mid-rise view; the e2e spec's closed set; Task 8's dependencies; the `test-bridge` tests outside the close's suite — Considered row 3), 1 skill-general (→ kaizen `plan-splits-over-budget-test-files`). |
| flow findings | the same, `flow_findings/development-implementation.md` | 0 blocking. 2 change-local: two motion rules no test would miss, measured on a throwaway copy (Moves row 1 (3)); a Behave step the new button made false, already fixed in 64bad96d. 2 skill-general (→ kaizen `rule-discrimination-skipped-by-admission`, `gate-environment-recorded-as-not-bearing`; not the route's). |
| flow findings | the same, `flow_findings/development-content.md` | 0 blocking, 3 change-local about the notes around the three strings; the strings ship as written. They end with the unit. |
| code-integrity report | the same, `code-integrity-report.md` | `Integrity: pass`. Six cases added for four behaviours (the pointer leaving the window three ways, passing between elements, pause twice under reduced motion, a confirmation over the project view). No code fixed, no calls made. A removed scene's endless animations were probed and found gone. |
| security report | the same, `security-report.md` | `Security: reported`, no holes in the code; the threats file names both parts and the review read them. Three lines under § Left for the PM, none with a covering record (the register lists each "not accepted"). `system/projects/ka-desk/journey/tobiishi/trail/2026-12-10_set-the-scene-moving-and-let-it-stop/security-report.md` line 11: the dependency audit did not run, because `normalise` refused both audits' output — work in the shared core, recommendation 1. Line 12: the RUSTSEC-2026-0543 exception holds under the default window, "raise it into the NFDR" — no item: the NFDR already names no window on purpose (Considered row 8). Line 13: no audit reads the exception record — work, a security seed recommended: recommendation 2. Commit read: efe791422fe0eb44ba706cb09cc3fd77d464d9b3. Judged on: 2026-12-10 — the committer date of the commit read, in UTC. |
| developer's closing commit | ba9d1444 | The latest `Role: Developer` commit: splits three Rust test files under the 800-line budget, 152 tests before and after. The implementation's own close, b8549d4a ("implementation complete"), records several rules landed together, the `index.ts` departure, and the e2e spec's object-kind assertions changed. |
| deferred decisions | the same, `deferred_decisions.md` | Six entries, all "Owner: none — for shukuba-refine". (1) Waiting motion and quieter background motion: no waiting item is shown, so it has no site (Considered row 5). (2) A word and a movement for every change of state: S-1 traces R-57, R-61 and UX-I8; now carried by the station (Moves row 1 (1)). (3) What happens when macOS's setting cannot be read: the release reader cannot fail (Considered row 6). (4) The focused panel's entrance: a DESIGN item (Moves row 3). (5) `ka-desk-core`'s QC-47 test: already carried by the station's earlier note, still behind the card (Considered row 3). (6) `motion/index.ts` assembles the controller: carried by the station (Moves row 1 (2)). |
| the closing commit's `Deferred:` lines | ba9d1444 | absent — no line begins `Deferred:` (`git log -1 --format=%B ba9d1444 \| grep -n '^Deferred:'` and the same on b8549d4a print nothing) |
| corrections owed | `tl_instruction.md` § Corrections owed while there (the design reads `Needs a plan: yes`) | Fifteen lines. Ten are in files the unit opened or named for itself and are not the refine's. Five are *Owed outside this change's reach*, and each record still says the old thing: `docs/nfdr.md` QC-12 and its § 10 row, QC-20, QC-25 and `docs/threats.md` § Trust boundaries → architecture companion § 3.1 (Moves row 2); `docs/nfdr.md` § 9's list of what no automated layer reaches → § 3.2 (Moves row 2). |
| work handed on | `change_spec.md` § Out of Scope | Waiting motion and the quieter background (deferred 1, no site). A word and a movement for unmarked changes of state (deferred 2, now on the station). The sun, rays, finish marker and seed ring → a gate on the server (FDR R-68), hands nothing on. The unreadable setting (deferred 3, no site). Item 8, the timing proof, the "shown again" wording, QC-36's warn lines, QC-47 and the sign-off → the station's own work, listed in its new note. Move controls and the rest → fences only. |

## Upstream

`git log --since=2026-12-08T15:55:34+01:00 --format='%h %s' -- products/ka-desk/docs/` (the seed's
first commit). What the earlier refines listed is unchanged. Since the last one:

- 72e1199f → a5aa13ca → fbfa7739, SDD v10: `view-renderer` owns the static scene and
  `motion-controller` its motion (RN-23). The station's note already pointed at this; the unit built
  to it.
- f0ca89a6 → db55ca4d → d3f4c8ca, NFDR v11: QC-8's view import list is closed and admits the logger
  (RN-33); QC-48 is new.

Live `*_open_issues.md` before this run: none (`ls products/ka-desk/docs/*_open_issues.md` matched
nothing). After it: `architecture_open_issues.md` and `design_open_issues.md`, both raised here.

## Held

None. `system/logs/chain-ka-desk-state.json` reads `ended: settled`, `pending: null`, so no product
chain is in flight. `system/logs/chain-walk-ka-desk-state.json` names this unit with `pending: refine`,
which is this run. No change unit is open: the only folder at the change units' root is the untracked
one holding the first unit's `halt_report.md` and no `change_request.md` (Considered row 10).

## Moves

| Move | On | Why | Source | Commit |
|---|---|---|---|---|
| modify a station | `ka-desk · shukuba · 2026-12-08_look-and-read` | Shape 2, shape 1 and shape 4. A dated note marks the earlier note's motion and clouds done, lists what remains, and carries three pieces of work no one owned: (1) a word and a movement for the changes of state the view gives no change line for, which S-1 traces (R-57, R-61, UX-I8); (2) the controller's assembly out of `motion/index.ts`; (3) tests for two motion rules that stayed green with the rule removed. The bar is unchanged, so this is not a re-aim. | `products/ka-desk/crates/ka-desk-core/src/domain/project_screen/changed.rs` lines 27–31; `products/ka-desk/docs/SDD.md` line 328 (UX-I7–UX-I11 traced); `products/ka-desk/docs/fdr.md` lines 211 and 216; `products/ka-desk/web/src/motion/index.ts` line 33; `products/ka-desk/web/src/motion/effects.ts` line 29; `products/ka-desk/web/src/motion/ambient.ts` lines 79–92; `flow_findings/development-implementation.md` (first finding); `deferred_decisions.md` (entries 2 and 6); `grep -rln -i cloud products/ka-desk/web/src` → `scene.ts`, `ambient.ts`, `timings.ts`, `style.css` | 8c608537 |
| raise a companion item | `products/ka-desk/docs/architecture_open_issues.md` §§ 3.1 and 3.2, opened from `architecture_open_issues_template.md` | The five corrections owed outside the unit's reach: QC-12, QC-20, QC-25 and the threats file's test-build boundary leave out the reduced-motion reader and the fourth test variable, and § 9 does not name the release reader. Each record still says the old thing. | `products/ka-desk/docs/nfdr.md` lines 169–187, 271–274, 313–321, 623–632 and 676; `products/ka-desk/docs/threats.md` line 16; `products/ka-desk/crates/ka-desk-app/src/main.rs` line 187; `products/ka-desk/crates/ka-desk-app/src/adapters/reduced_motion.rs` lines 3–23; `tl_instruction.md` § Corrections owed while there (last five lines) | 31731d11 |
| raise a companion item | `products/ka-desk/docs/design_open_issues.md` § 3.1, opened from `design_open_issues_template.md` | Shape 5: DESIGN.md gives every panel a rise with opacity and keeps the focus ring immediate and unanimated, and does not say which yields for the panel holding focus; the product took one reading (no fade for that panel), which departs from the entrance row. | `products/ka-desk/docs/DESIGN.md` lines 389, 445–447 and 525; `products/ka-desk/web/src/motion/entrance.ts` lines 44–50; `deferred_decisions.md` (entry 4); `flow_findings/development-design.md` (last finding) | 013a2904 |

## Considered, not moved

| Seed, station or document | Why it stays | Source |
|---|---|---|
| `ka-desk · shukuba · 2026-12-08_look-and-read` | Not reached, and reachable where it stands (shape 6): item 8, the timing proof, QC-36's warn lines, the "shown again" wording and the work this run placed are the station's own; QC-47's core test waits on the card (row 3), which a Principal PM move lands, not a later station; every machine-bar command names a test that exists. Its next change is owed. No owner's-act row: changes are still owed before the sign-off, and its bar has been re-aimed once (the refine of 2026-12-10 on item 5); this run's note leaves the bar unchanged. | `products/ka-desk/docs/SDD.md` line 326 (S-1 *Reached when*); `ls products/ka-desk/crates/ka-desk-core/tests` → "No such file or directory"; `ka-desk · shukuba · 2026-12-08_look-and-read` § Sign-off ("None yet.") |
| `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live` | Its one station is unticked and open, so no retire is owed. Its checklist line needs no change: the work this run placed is the station's. | `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live` (line 21) |
| `products/ka-desk/.behave/features/` and `crates/ka-desk-app/tests/reduced_motion.rs` | The merge added two feature files and five steps files under `.behave/features/`, and the card's `Test command:` runs no `behave`, so they run outside the gate; the earlier refines named the same folder. It also added `tests/reduced_motion.rs`, which compiles only with `--features test-bridge`, and the card passes no feature, so its CP-495 checks never run in the gate. The card still owes QC-47's `cargo-modules` install (RN-31). A `re-run the card` row is owed again. | `git diff --name-only --diff-filter=A efe79142^1 efe79142 -- products/ka-desk` → 2 `.feature` files, 5 files under `.behave/features/steps/`, `crates/ka-desk-app/tests/reduced_motion.rs` (line 2: `#![cfg(feature = "test-bridge")]`); `system/projects/ka-desk/project.md` `Test command:`, `Setup command:`, `Dependencies command:` |
| the other test files the merge added | Covered: the split core test files under `crates/ka-desk-core/src/domain/` by `cargo test -p ka-desk-core`; `web/tests/ui/motion.test.ts` and `web/tests/unit/motion-state.test.ts` by `vitest run`. | the same `git diff`; `system/projects/ka-desk/project.md` `Test command:` |
| the station, for waiting motion and the quieter background (FDR R-58, R-127; deferred entry 1) | The form does not occur: ka-desk shows no waiting item, so nothing waits to move or to quiet the rest. It arrives with the slice that shows a waiting item. | `products/ka-desk/crates/ka-desk-core/src/domain/words.rs` line 201: `WAITS_LEAD` = "Nothing waits on you that ka-desk can show." |
| the station, for what happens when macOS's setting cannot be read (deferred entry 3) | The form does not occur in a release build: the reader asks `NSWorkspace`, which answers a `bool` and cannot fail. Only the test build's scripted reader can fail, and it is no owner's case. | `products/ka-desk/crates/ka-desk-app/src/adapters/reduced_motion.rs` lines 13–23 |
| `products/ka-desk/docs/threats.md` | The threats file states its trust boundaries and its threat classes, so no item asking for them is owed. A part holding `None.` is the product's decision. | `products/ka-desk/docs/threats.md:7-7` names a trust boundary; `products/ka-desk/docs/threats.md:20-20` names a threat class |
| `products/ka-desk/docs/nfdr.md` QC-23 (security report line 12, default window) | The NFDR already says it names no window on purpose and that the security step's default decides it, the owner's ruling folded in v9, so an item would ask what the document has answered. The exception lapses 2026-12-16 and has its upkeep row. | `products/ka-desk/docs/nfdr.md` line 5 (version 9) and RN-30; `security-report.md` § Exceptions and upkeep rows |
| the other change-local flow findings | Each is about this unit's own records or tests and ends with it, or was fixed in the unit (64bad96d, dc9e2e98). None names work that has no owner. | the five `flow_findings/*.md` above |
| the untracked folder of the first unit's key at the change units' root | Unchanged since the earlier refines. It holds only that unit's `halt_report.md` from a failed worktree creation, and that unit sealed. A review does not delete files. | `git status --short` → `?? system/projects/ka-desk/journey/tobiishi/2026-12-08_add-an-instance-on-first-use/` |
| `ka-desk · nemawashi · 2026-11-25_install-ka-desk-from-a-disk-image`, `ka-desk · nemawashi · 2026-12-08_pick-a-seed-and-see-the-result` | Each rests on this seed's app. Nothing the unit found touches them. | their *Relation* sections |

## Absent

- The halt report: a sealed unit produces none in its trail folder.
- The closing commit's `Deferred:` lines: none in ba9d1444 or b8549d4a.
- `system/logs/chain-change-ka-desk-state.json`: no such file.
