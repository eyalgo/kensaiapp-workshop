# 宿場 Shukuba refine — `2026-12-23_draw-the-approved-scene`

*Unit `2026-12-23_draw-the-approved-scene`, sealed Tobiishi, reviewed 2026-12-23. The caller named the key, and the PM context names the same unit as sealed.
Station `2026-12-08_look-and-read` (root). Seed `2026-12-08_open-a-project-and-see-it-live` (root). Starting commit: 824a4d0c89b80feafcc58f4d08f917c2b1a26e67. Unit commits: `git log 824a4d0c^1..824a4d0c^2`.*

The scene now matches the approved look: the sun with its rays and ring, the approved gate, post and stones, no road and no clouds. The station is not reached. Its sign-off is missing and it still has work of its own. The route holds, and the next change can be walked where the station stands.

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | walk the next change | owner | `<CORE>/launchers/walk/launcher.sh ka-desk` | — | Considered row 1; Moves row 1 |
| 2 | the owner's act | owner | none — walk that station yourself, then resume with `<CORE>/launchers/build-idea/launcher.sh ka-desk` | 1 | Considered row 1 |
| 3 | re-run the card | Principal PM | none — `<CORE>/launchers/product-card/launcher.sh ka-desk`, which adds that run to the card | — | Considered row 10 |
| 4 | route across projects | Principal PM | none — a `principal-pm:` session, on that recommendation | — | recommendation 1 |
| 5 | cut a seed | Principal PM | none — answered by `nemawashi-refine` after the seed's retire, which writes new product work onto the product's documents for `seeds-from-product-docs` to cut, and cuts work no document should state through `seeds-from-idea` | — | recommendation 2 |
| 6 | drop a seed | Principal PM | none — decided by `nemawashi-refine` after the seed's retire, which runs the drop itself | — | recommendation 3 |

No companion is live and this run raised none, so no sweep is owed. Row 2 is the owner's real-Mac sign-off. It comes after row 1 as the station's last part. It does not let anyone skip the work the station still owes.

## Read

| Artifact | Where | What it said, in a line |
|---|---|---|
| flow findings | `flow_findings/development-specs.md` | 0 blocking, 3 change-local, 0 skill-general. The one with a route bearing: no rule says what a plate draws for an empty station name (Considered row 5). |
| flow findings | `flow_findings/development-design.md` | 0 blocking, 3 change-local: two edges with no named test row, a test-file shape handed down, and one change to `look-and-read.spec.ts` that Gap 12 does not list. They end with the unit. |
| flow findings | `flow_findings/development-plan.md` | 0 blocking, 2 change-local: CP-567 is named by no task, and Task 2 is large. The close ran the whole suite, Behave included, green (Considered row 6). |
| flow findings | `flow_findings/development-implementation.md` | 0 blocking, 2 change-local: no per-rule red notes for Task 2, and the host gate run is not stated as a divergence from the TypeScript packet. They end with the unit. |
| code-integrity report | `code-integrity-report.md` | It found and fixed two stylesheet bugs: the running ball's side, and a farther stone painted over a nearer one. It added tests for four behaviours the intent names. It raised no candidate seed. |
| security report | `security-report.md` | `Security: reported`; no owner's question. Three left lines, none covered by a record. `system/projects/ka-desk/journey/tobiishi/trail/2026-12-23_draw-the-approved-scene/security-report.md` line 11: uncovered. The bookkeeping tool could read neither audit's output. This is work in the shared core, not this product: recommendation 1. Line 12: uncovered. The chrono exception holds under the default window. Not raised on the NFDR (Considered row 4). Line 13: uncovered. Neither audit command reads the exception record. Security seed recommended: recommendation 2. Commit read: 824a4d0c89b80feafcc58f4d08f917c2b1a26e67. Judged on: 2026-12-23 — the committer date of the commit read, in UTC. |
| developer's closing commit | 5bd4c6c4 | Its divergences: the reflow helper, the sun's centring, the water plane's depth, where the rays and plate sit, and a hint that was set aside. Each has its reason. The gates ran on the host, and the guest run was the close's. |
| deferred decisions | `deferred_decisions.md` | Five entries, owner none. Two are already this station's work: a step-state change's movement, and what waits in the scene. The station holds the first, and the second has no site (Considered row 3). The chain of steps as stones, the unpicked seeds as rings and the finish line on the horizon need readings the server does not give (Considered row 2). |
| the closing commit's `Deferred:` lines | 5bd4c6c4 | absent — `git log -1 --format=%B 5bd4c6c4 \| grep -c '^Deferred:'` prints 0. |
| corrections owed | `tl_instruction.md` § Corrections owed while there | Four lines, all on files the unit opened itself (`scene.ts`, `motion/index.ts`, `ambient.ts`, `style.css`). None is owed outside the change's reach. |
| work handed on | `change_spec.md` § Out of Scope | The step-state movement, the withdrawal word and movement, the panels' remarks, reflow and typefaces, QC-36, the motion assembly, the two motion-rule tests and the sign-off are this station's work, and the station's new note lists them (Moves row 1). The `desk-dispatch` part needs no work (Considered row 7). The chain, seed rings, finish line and waiting forms are Considered rows 2–3. Labels on stones and the blue rings only mark the edge of this change and pass no work on. |

## Upstream

`git log --since=2026-12-08T15:55:34+01:00 --name-status -- products/ka-desk/docs/`, from the seed's first commit. Since this seed's last review, four commits moved the documents. 100e7eb9 and 518220b1 answered and folded the design companion into DESIGN version 8: the scene has no clouds (RN-14), and the companion is gone. 64aa3b5c and 648deb56 answered and folded the SDD companion into SDD version 11: § 3 gains the `desk-dispatch` part, which owns the core's ports, their values and the desk (RN-25), and the companion is gone. The unit was built on both. The route follows from them only through the station's note (Moves row 1).

No live `*_open_issues.md` exists: `ls products/ka-desk/docs/*_open_issues.md` matches nothing.

## Held

None. The document chain's state reads `ended: settled` and `pending: null` (`system/logs/chain-ka-desk-state.json`). The walk's state names only this review, its `refine` step, pending (`system/logs/chain-walk-ka-desk-state.json`), and no change chain state file exists. No change unit is open. The one folder at the root of the project's tobiishi folder, `2026-12-08_add-an-instance-on-first-use`, holds no tracked file (`git ls-files` prints nothing), and that unit is sealed in the trail.

## Moves

| Move | On | Why | Source | Commit |
|---|---|---|---|---|
| modify a station | `ka-desk · shukuba · 2026-12-08_look-and-read` | Its last note said the scene draws no sun and that the clouds wait on the design companion's fold. Both facts are now false. A new dated note says what is on `main`, says the `desk-dispatch` part adds no work, and lists the owner's panel remarks and the other work still open. The reached-when is unchanged. | `products/ka-desk/web/src/view/scene.ts:36-52`; `grep -c "scene-path\|cloud" web/src/style.css web/src/view/scene.ts` prints 0 and 0; 518220b1; 648deb56; `close_verdict.md` (close passed, macOS guest, 185 scenarios); `system/projects/ka-desk/docs/feedbacks/after Mark every change of state live/feedback.md:16-19,90-104` | beb02a8d |

## Considered, not moved

| Seed, station or document | Why it stays | Source |
|---|---|---|
| `ka-desk · shukuba · 2026-12-08_look-and-read` | Not reached: its sign-off is missing, and item 8's narrow and 200% reflow and offline typefaces, the two 2026-12-14 deferrals, QC-36's warn lines, the motion assembly and the panel remarks are still to be built. Not parked, because the next change can be walked where it stands: everything still owed is this station's own work, and the bar is S-1's *Reached when*. Its bar was re-aimed once, on 2026-12-10, and not in this run, so asking the owner whether the station is done is not owed yet. | `ka-desk · shukuba · 2026-12-08_look-and-read` (line 65, Sign-off); `products/ka-desk/docs/SDD.md` § 6 S-1 *Reached when*; `products/ka-desk/web/src/motion/index.ts:33` |
| the chain of steps as stones, the unpicked seeds as rings, the finish line on the horizon | Not this route's work. None of the three readings gives a chain, the unpicked seeds or the finish line, and S-1 asks each place to say it cannot be shown yet, which the view already does. Drawing them would show what the server does not give, which the station's guardrail forbids. | `products/ka-desk/docs/SDD.md` § 6 S-1, RN-21; `products/ka-desk/crates/ka-desk-core/src/domain/scene.rs:12-43`; `ka-desk · shukuba · 2026-12-08_look-and-read` (line 61) |
| waiting items in the scene | The form does not occur. The core gives no waiting item in this build, so no carrier is added for a form with no site. | `products/ka-desk/crates/ka-desk-core/src/domain/project_screen.rs:118-130`; `deferred_decisions.md` |
| `products/ka-desk/docs/nfdr.md` QC-23 — the default window (security line 12) | No item. The NFDR names no window on purpose, and RN-30 records the owner's ruling that the default decides it. The exception holds to 2026-12-30, and its upkeep row is due that day. | `products/ka-desk/docs/nfdr.md:1033`; `products/ka-desk/checks/deps/advisory_exceptions.toml:13`; `system/upkeep.md:7` |
| an empty station name on the gate's plate | No site and no measured failure. The plate is filled from the server's station name, and no test or record shows an empty one being drawn. | `flow_findings/development-specs.md`, its last finding; `products/ka-desk/web/src/view/scene.ts:48` |
| CP-567 named by no task | No work is left without an owner. The close ran every Behave scenario and the whole suite green, and the station's item 6 keeps the 2-second bar. | `flow_findings/development-plan.md`, its first finding; `close_verdict.md` |
| SDD v11's `desk-dispatch` part | It gives owners to code that already exists and moves no slice, so no unit is owed for it. The request had named it as later work. | `products/ka-desk/docs/SDD.md:109,119`; `products/ka-desk/crates/ka-desk-core/src/domain/desk.rs:27`; 648deb56 |
| `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live` | Its one station line still names what the station must reach. No line in it states the clouds, the sun or the companions. | `grep -n -i "cloud\|sun\|open_issues" seed.md` in the seed's folder prints nothing |
| the three candidates in `unpicked/` | Their order and their dependence on this seed are unchanged. `name-the-look-and-read-check-in-the-ci-obligation` is still finished work in the pool (recommendation 3). | `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live` (line 37); `ls system/projects/ka-desk/journey/nemawashi/unpicked/` |
| the project card's test gate | The unit's merge added four Behave scenarios under `products/ka-desk/.behave/features/` (`ka_desk_draws_the_approved_gate_post_and_stones.feature`, `ka_desk_draws_the_sun_its_rays_and_its_ring.feature`, `ka_desk_draws_the_water_at_the_approved_weight.feature`, `ka_desk_keeps_each_scene_object_in_its_place.feature`). The card's `Test command:` runs nothing over that folder. The close runs them separately. The new vitest files under `web/tests/` are covered. | `git diff --name-only --diff-filter=A 824a4d0c^1 824a4d0c -- products/ka-desk`; `system/projects/ka-desk/project.md:10`; `close_verdict.md` |
| `products/ka-desk/docs/threats.md` | The threats file states its trust boundaries and its threat classes, so no item asking for them is owed. A part holding `None.` is the product's decision. | `products/ka-desk/docs/threats.md:7-7` names a trust boundary; `products/ka-desk/docs/threats.md:20-20` names a threat class |

## Absent

- `halt_report.md` — a sealed unit produces none.
- The closing commit's `Deferred:` lines — none in 5bd4c6c4.
- Any correction owed outside the change's reach — the plan's § Corrections owed while there names only files the unit opened.
- This review ran no suite of its own. The close ran the whole suite in the macOS guest, and it passed at 89a8646 (`close_verdict.md`).
