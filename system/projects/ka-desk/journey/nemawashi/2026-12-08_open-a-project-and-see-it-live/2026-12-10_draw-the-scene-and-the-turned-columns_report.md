# 宿場 Shukuba refine — `2026-12-10_draw-the-scene-and-the-turned-columns`

*Unit `2026-12-10_draw-the-scene-and-the-turned-columns`, sealed Tobiishi, reviewed 2026-12-10.
Station `look-and-read` (root). Seed `2026-12-08_open-a-project-and-see-it-live`.*

The caller named the key. `CONTEXT_PM.md` names the same key with `**Status:** Sealed`. The station
was resolved from the unit's `Shukuba:` trailers (`2026-12-08_look-and-read` on every unit commit),
and the seed from the station's item line. Starting commit: 87951e521e9a0782d8daa0d43c6de6f5df62b6ec,
the unit's merge.

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | sweep the product's companions | owner | `<CORE>/launchers/product-docs/launcher.sh ka-desk` | — | the companion items raised (SDD companion § 5.1, architecture companion § 3.1) |
| 2 | walk the next change | owner | `<CORE>/launchers/walk/launcher.sh ka-desk` | 1 | Considered row 1 |
| 3 | re-run the card | Principal PM | none — `<CORE>/launchers/product-card/launcher.sh ka-desk`, which adds that run to the card | — | Considered row 3 |
| 4 | route across projects | Principal PM | none — a `principal-pm:` session, on that recommendation | — | recommendation 1 |
| 5 | drop a seed | Principal PM | none — decided by `nemawashi-refine` after the seed's retire, which runs the drop itself | — | recommendation 2 |

Row 2 waits on row 1 because the next change on this station adds motion to the scene, and both
items the sweep folds bear on where that code goes: SDD § 3 says which part owns the scene, and NFDR
QC-8 says what `web/src/view/` may import.

## Read

| Artifact | Where | What it said, in a line |
|---|---|---|
| flow findings | `ka-desk · tobiishi · 2026-12-10_draw-the-scene-and-the-turned-columns`, `flow_findings/development-specs.md` | 0 blocking, 2 change-local (CP-471 claims a green base with no cargo run recorded; CP-442's closed set of scene objects shuts out DESIGN.md's clouds, unrecorded), 1 skill-general (a required check the card cannot run → kaizen `specs-required-check-the-card-cannot-run`, not the route's). The clouds are now carried by the open station (Moves row 1). |
| flow findings | the same, `flow_findings/development-design.md` | 1 blocking: the design set aside CP-467's core half (the core's QC-47 test) as a packet departure and misattributed it to the spec; "the route should treat CP-467's core half as unmet and owed, with the card line first". Carried by the open station (Moves row 1), with the card's install line owed on the card (Considered row 3). 7 change-local non-blocking, each settled by the plan or ending with the unit. |
| flow findings | the same, `flow_findings/development-plan.md` | 0 blocking, 6 change-local (order of gates and posts never tested, the path running through every object unproven, the columns' outer edges, layer order seen only by hit tests, the 960 threshold with scrollbars that take room, unlogged added behaviours). Integrity closed three; the rest end with the unit (Considered rows 6 and 7). |
| flow findings | the same, `flow_findings/development-implementation.md` | 0 blocking, 3 skill-general (→ kaizen `rule-discrimination-lines-skipped-at-close`, `gate-environment-answered-as-bore-on-nothing`, `skills-run-checklist-on-a-resumed-close`; not the route's), 2 change-local (`makeObject` typed `string`; the trail band placed by a fixed `calc(100vh - 250px)`; Considered row 7). |
| code-integrity report | the same, `code-integrity-report.md` | `Integrity: pass`, no code fixed. Three tests added (posts' order, the columns at the outer edges, the scene painted under every line and control). Four calls made: call 1 (the Behave steps file's budget) is the Python guide owner's; calls 2 and 3 are the spec's and end with the unit; call 4 (the 960 threshold with scrollbars that take room) is Considered row 6. |
| security report | the same, `security-report.md` | `Security: reported`, no holes in the code. One line under § Left for the PM. `system/projects/ka-desk/journey/tobiishi/trail/2026-12-10_draw-the-scene-and-the-turned-columns/security-report.md` line 9: the dependency audit did not run, because the bookkeeping tool's `normalise` refused both `cargo audit --json` and `pnpm audit` output. Not accepted (the register lists it "not accepted"). Work in the shared core, not in this product: recommendation 1. Commit read: 87951e521e9a0782d8daa0d43c6de6f5df62b6ec. Judged on: 2026-12-10 — the committer date of the commit read, in UTC. |
| developer's closing commit | b7ac216e | "implementation complete". Divergences recorded: no rule landed alone (Tasks 2, 4, 5, 6), the water's tilt applied to its strokes, the ground line 20% above the window's bottom, 6px more room for the focus ring, the scrollbar gutter reserved on both edges (columns start a little above 960px where scrollbars take room), Task 7's wait on both readings, QA's scenario changed (230f2380). |
| deferred decisions | the same, `deferred_decisions.md` | Four entries, all "Owner: none — for shukuba-refine". (1) All motion, (2) the "Pause motion" control and macOS reduced motion, (3) focus starting on the leading line: each is the open station's own bar, items 5, 7 and 8, so each has an owner. (4) `ka-desk-core` has no required architecture test: handed on by two units in a row; now carried by the open station (Moves row 1), behind the card's install line (Considered row 3). |
| the closing commit's `Deferred:` lines | b7ac216e | absent — no line begins `Deferred:` (`git log -1 --format=%B b7ac216e \| grep -n '^Deferred:'` prints nothing) |
| corrections owed | `tl_instruction.md` § Corrections owed while there (the design reads `Needs a plan: yes`) | Five lines. Four are in files the unit opened itself and are not the refine's. One is *Owed outside this change's reach*: `docs/SDD.md` § 3, the `motion-controller` row's "CSS scene". The SDD still says it (`products/ka-desk/docs/SDD.md` line 116), so it became the SDD companion § 5.1 (Moves row 2). |
| work handed on | `change_spec.md` § Out of Scope | Motion, the pause control, reduced motion and focus start → the open station's items 5, 7 and 8. The finish line and unpicked seeds on the scene → a gate on the server (FDR R-68), hands nothing on. The timing test in `look-and-read.spec.ts` → the station's timing proof. The "shown again" wording → the station's 2026-12-10 note. QC-36's warn lines → station item 10. The sign-off → the station's `## Sign-off`. Move controls, full lists, several instances, the installer and CI → the later slices and seeds the station's guardrail names. DESIGN.md's values → the design seat's; they hand nothing on. |

## Upstream

`git log --since=2026-12-08T15:55:34+01:00 --format='%h %s' -- docs/` in the product (the seed's first
commit). What the earlier refines listed is unchanged. Since the last one:

- f7174899 → db7bbc0e → 4d340430, NFDR v10: QC-47 asks every unit of two or more modules for an
  import-cycle check and a list of its public items, with `cargo-modules` installed by the card's
  `Setup command:` and `Dependencies command:` (RN-31); § 2 points at `docs/threats.md` (RN-32). The
  architecture companion closed.
- f62de408, 3275dbdc: the skeleton's code-quality guide replaced; no route fact moves.

Live `*_open_issues.md` before this run: none (`ls products/ka-desk/docs/*_open_issues.md` matched
nothing). After it: `SDD_open_issues.md` and `architecture_open_issues.md`, both raised here.

## Held

None. `system/logs/chain-ka-desk-state.json` reads `ended: settled`, `pending: null`, so no product
chain is in flight. `system/logs/chain-walk-ka-desk-state.json` names this unit with `pending: refine`,
which is this run. No change unit is open: the only folder at the change units' root is the untracked
one holding the first unit's `halt_report.md` and no `change_request.md` (Considered row 9).

## Moves

| Move | On | Why | Source | Commit |
|---|---|---|---|---|
| modify a station | `ka-desk · shukuba · 2026-12-08_look-and-read` | Shape 1 and shape 4. A dated note makes the station carry two pieces of work nobody owned: the core's QC-47 test with the breaking of RN-31's three cycles, once the card installs `cargo-modules`, and DESIGN.md's clouds with the unit that brings motion. The bar is unchanged, so this is not a re-aim. | `ls products/ka-desk/crates/ka-desk-core/tests` → "No such file or directory"; `products/ka-desk/crates/ka-desk-core/src/domain/project_screen.rs` lines 9–11, `project_screen/stands.rs` line 6, `project_screen/running.rs` line 5, `project_screen/changed.rs` line 6; `cargo modules --version` → "no such command: `modules`"; `products/ka-desk/docs/nfdr.md` lines 129–145 and 989–1006; `products/ka-desk/docs/DESIGN.md` line 517; `grep -rni cloud products/ka-desk/web/src` prints nothing; `flow_findings/development-design.md` (first finding); `deferred_decisions.md` (fourth entry) | 6983b7c2 |
| raise a companion item | `products/ka-desk/docs/SDD_open_issues.md` § 5.1, opened from `sdd_open_issues_template.md` | The corrections owed outside the unit's reach: SDD § 3 still gives `motion-controller` the "CSS scene", which the product now draws in `view-renderer`. Which part owns it is the SDD's call. | `products/ka-desk/docs/SDD.md` lines 115–116; `products/ka-desk/web/src/view/scene.ts`; `tl_instruction.md` § Corrections owed while there (last line) | 72e1199f |
| raise a companion item | `products/ka-desk/docs/architecture_open_issues.md` § 3.1, opened from `architecture_open_issues_template.md` | Shape 5: QC-8 is read as an open list by the architecture check and as a closed one by this unit's spec, and a view module imports the logger on the open reading. The design left it to the route. | `products/ka-desk/docs/nfdr.md` lines 113–117; `products/ka-desk/web/src/view/shared-controls.ts` line 2; `products/ka-desk/web/tests/architecture/imports.test.ts` lines 11–12, 35; `change_design.md` § Architect Review Notes (last note) | f0ca89a6 |

## Considered, not moved

| Seed, station or document | Why it stays | Source |
|---|---|---|
| `ka-desk · shukuba · 2026-12-08_look-and-read` | Not reached, and reachable where it stands (shape 6): motion, pause and reduced motion, focus start, offline typefaces, the timing proof and the sign-off are the station's own work, and every machine-bar command names a test that exists. Its next change is owed. No owner's-act row: changes are still owed before the sign-off, and its bar has been re-aimed once (the refine of 2026-12-10 on item 5); this run's note leaves the bar unchanged. | `products/ka-desk/docs/SDD.md` § 6 S-1 *Reached when*; `ls products/ka-desk/web/src` (no `motion/`); `grep -c "test(" products/ka-desk/web/tests/e2e/look-and-read.spec.ts` → 4; `ka-desk · shukuba · 2026-12-08_look-and-read` § Sign-off ("None yet.") |
| `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live` | Its one station is unticked and open, so no retire is owed. Its checklist line needs no change: the work this run placed is the station's, not the route's. | `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live` (line 21) |
| `products/ka-desk/.behave/features/` | The merge added two feature files and a steps file there. The card's `Test command:` runs no `behave`, so they run outside the gate. The earlier refines named the same folder, and the card has not added it. A `re-run the card` row is owed again. The card also still owes QC-47's install of `cargo-modules` in its `Setup command:` and `Dependencies command:` (RN-31), without which the station's core test cannot pass the gate. | `git diff --name-only --diff-filter=A 87951e52^1 87951e52` → 2 `.feature` files and `steps/scene_and_frame_steps.py` under `products/ka-desk/.behave/features/`; `system/projects/ka-desk/project.md` `Test command:`, `Setup command:`, `Dependencies command:`; `products/ka-desk/docs/nfdr.md` lines 989–1006 |
| the other test files the merge added | Covered: `domain/scene/tests.rs` by `cargo test -p ka-desk-core`; `web/tests/architecture/cycles.test.ts`, `web/tests/ui/frame.test.ts` and `scene.test.ts` by `vitest run`; `web/tests/e2e/look-and-read.spec.ts` by `playwright test`. | the same `git diff`; `system/projects/ka-desk/project.md` `Test command:` |
| `products/ka-desk/docs/threats.md` | The threats file states its trust boundaries and its threat classes, so no item asking for them is owed. A part holding `None.` is the product's decision. | `products/ka-desk/docs/threats.md:7-7` names a trust boundary; `products/ka-desk/docs/threats.md:20-20` names a threat class |
| `products/ka-desk/docs/DESIGN.md` § Layout (the 960 threshold with scrollbars that take room; integrity call 4, plan finding 5) | The form does not occur where ka-desk runs: macOS's default scrollbars and the test browser's take no room, and there the columns flatten at the window's 960px. Not measured otherwise. | `code-integrity-report.md` § Calls made 4; `two_columns_hold_at_960_pixels_wide` passing |
| the other change-local flow findings (17) | Each is about this unit's own records or tests and ends with it; the trail band's fixed 250px and the unproven path through every object could drift or fail, but no failure was measured. None names work that has no owner. | the four `flow_findings/*.md` above |
| the advisory exception record (earlier refines' security-seed recommendation) | This unit's report does not leave that line: the security step found the RUSTSEC-2026-0543 exception holding until 2026-12-16 through `find-lapsed`. The earlier recommendation stands in its own file. | `security-report.md` § Advisories; `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`, the 2026-12-09 refines' recommendation 1 |
| the untracked folder of the first unit's key at the change units' root | Unchanged since the earlier refines. It holds only that unit's `halt_report.md` from a failed worktree creation, and that unit sealed. A review does not delete files. | `git status --short` → `?? system/projects/ka-desk/journey/tobiishi/2026-12-08_add-an-instance-on-first-use/` |
| `ka-desk · nemawashi · 2026-11-25_install-ka-desk-from-a-disk-image`, `ka-desk · nemawashi · 2026-12-08_pick-a-seed-and-see-the-result` | Each rests on this seed's app. Nothing the unit found touches them. | their *Relation* sections |

## Absent

- The halt report: a sealed unit produces none in its trail folder.
- The closing commit's `Deferred:` lines: none in b7ac216e.
- `system/logs/chain-change-ka-desk-state.json`: no such file.
