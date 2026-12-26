# 宿場 Shukuba refine — `2026-12-25_both-panel-columns-stand-straight`

*Unit `2026-12-25_both-panel-columns-stand-straight`, sealed Tobiishi, full lane, reviewed 2026-12-26. The caller named the key.
Station `2026-12-08_look-and-read` (root). Seed `2026-12-08_open-a-project-and-see-it-live` (root). Starting commit: 9284eda027e1085c2718211afcccc6df70774218. Unit commits: `git log 9284eda0^1..9284eda0^2`, twenty-one, the seal 1c347df4.*

The left column now stands straight, so no panel column turns at any width, as the design language rules. The station still owes the finished steps' blue stones, which take a change of their own, and then the owner's sign-off on a real Mac.

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | walk the next change | owner | `<CORE>/launchers/walk/launcher.sh ka-desk` | — | Considered row 1 |
| 2 | the owner's act | owner | none — walk that station yourself, then resume with `<CORE>/launchers/build-idea/launcher.sh ka-desk` | 1 | Considered row 1 |
| 3 | route across projects | Principal PM | none — a `principal-pm:` session, on that recommendation | — | recommendation 1 |
| 4 | route across projects | Principal PM | none — a `principal-pm:` session, on that recommendation | — | recommendation 2 |
| 5 | cut a seed | Principal PM | none — answered by `nemawashi-refine` after the seed's retire, which writes new product work onto the product's documents for `seeds-from-product-docs` to cut, and cuts work no document should state through `seeds-from-idea` | — | recommendation 3 |
| 6 | cut a seed | Principal PM | none — answered by `nemawashi-refine` after the seed's retire, which writes new product work onto the product's documents for `seeds-from-product-docs` to cut, and cuts work no document should state through `seeds-from-idea` | — | recommendation 4 |
| 7 | drop a seed | Principal PM | none — decided by `nemawashi-refine` after the seed's retire, which runs the drop itself | — | recommendation 5 |

Row 1 is the finished steps' blue stones, the station's last piece of build work. Row 2 is the station's sign-off, after it.

## Read

| Artifact | Where | What it said, in a line |
|---|---|---|
| flow findings | `flow_findings/development-specs.md` | 0 blocking, 4 change-local, 0 skill-general. The plate-clear and focus-ring claims were not run in the spec's fold (the integrity review and the close ran them green since); rules carry file and test names; the spec reaches into the plan; the 960 by 900 width is left out of the pointer-turn clamp (Considered row 3). |
| flow findings | `flow_findings/development-design.md` | 0 blocking, 1 change-local, 0 skill-general. The design does not say why its sweep for "turned" stops at the named sites; the one fixture string left is out of scope by the spec. |
| flow findings | `flow_findings/development-implementation.md` | 0 blocking, 3 change-local, 0 skill-general. All three are about the form of the closing commit's language-resolution lines. Nothing on the route. |
| code-integrity report | `code-integrity-report.md` | `Integrity: pass`. No test added, none fixed, no code changed. Both re-pinned tests fail on the old stylesheet and pass on the branch. The plate-clear feature passed, 9 scenarios. Nothing surfaced that it could not fix. |
| security report | `security-report.md` | `Security: reported`. No owner's question. Three left lines, none covered by a record. `system/projects/ka-desk/journey/tobiishi/trail/2026-12-25_both-panel-columns-stand-straight/security-report.md` line 13: uncovered. The shared bookkeeping tool could read neither audit's output; work in the shared core: recommendation 2. Line 14: uncovered. The chrono exception holds under the default window; not raised on the NFDR (Considered row 5). Line 15: uncovered. Neither audit command reads the exception record. Security seed recommended: recommendation 3. Commit read: 9284eda027e1085c2718211afcccc6df70774218. Judged on: 2026-12-26 — the committer date of the commit read, in UTC. |
| developer's closing commit | 266ea7eb | One rule's transform removed, one comment reworded, two tests renamed and tightened. No divergence beyond the test names the design fixed. |
| deferred decisions | absent — the sealed folder holds no `deferred_decisions.md` | — |
| the closing commit's `Deferred:` lines | absent — 266ea7eb holds no line beginning `Deferred:` | — |
| corrections owed | `change_design.md` § Records this change makes false — the design reads Needs a plan: no | Its zero form: "None — read `docs/adr/` (0001 to 0010 and the index), `docs/nfdr.md` (§ 1.2 and every entry naming `development-design`), `docs/fdr.md` and `docs/SDD.md` § 3; nothing in them goes false." No corrections owed. |
| work handed on | `change_spec.md` § Out of Scope | The finished steps' blue stones stay with the station as a change of their own: the station's 2026-12-25 notes carry them, and Next moves row 1 walks them. The owner's real-Mac sign-off stays with the station: Next moves row 2. The other lines only fence. |

## Upstream

Since the last review of this seed (d08280ce, starting commit b8159aa5), no document under `products/ka-desk/docs/` moved: `git log b8159aa5..9284eda0 -- products/ka-desk/docs` prints nothing. No `*_open_issues.md` is live there. The earlier movements since the seed was cut are in the earlier reports beside this one.

## Held

None. The document chain's state reads `ended: settled` and `pending: null` (`system/logs/chain-ka-desk-state.json`). The walk's state names this unit with its pending step `refine`, which is this run. No other change unit is open: the one other folder at the root of the project's tobiishi folder, `2026-12-08_add-an-instance-on-first-use`, is untracked and holds no change request.

## Moves

| Move | On | Why | Source | Commit |
|---|---|---|---|---|
| modify a station | `ka-desk · shukuba · 2026-12-08_look-and-read` | A new dated note says the left column is done, with the rule and the three tests that now hold it, so the two notes before it no longer name it as owed. The reached-when is unchanged, so this is not a re-aim. | `products/ka-desk/web/src/style.css:836-839`; `products/ka-desk/web/tests/ui/frame.test.ts:199`; `products/ka-desk/web/tests/e2e/look-and-read.spec.ts:148`; `products/ka-desk/.behave/features/ka_desk_stands_both_panel_columns_straight.feature`; `grep -n rotateY products/ka-desk/web/src/style.css` prints nothing; `close_verdict.md` line 3 | 58b091b3 |

## Considered, not moved

| Seed, station or document | Why it stays | Source |
|---|---|---|
| `ka-desk · shukuba · 2026-12-08_look-and-read` | Not reached: the blue stones and the owner's sign-off are still owed. The blue stones can be walked where they stand: UXD UX-F2 step 4 asks for them and `CONTENT.md` § Item updates, *A kept step*, gives their words, so nothing on the route lands later than them. Not parked. Its bar was re-aimed once, on 2026-12-10, so asking the owner whether the station is done is not owed. No reached verdict is written. | `ka-desk · shukuba · 2026-12-08_look-and-read` (its `## Sign-off`, `*None yet.*`); `products/ka-desk/docs/UXD.md` UX-F2; `products/ka-desk/docs/CONTENT.md:225-239`; `products/ka-desk/crates/ka-desk-core/src/domain/scene.rs` `running_stones` |
| `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`, and the three candidates in `unpicked/` | None of them states the left column as owed. | `grep -n "left column"` over the seed and `unpicked/` prints nothing |
| the pointer-turn clamp at 960 by 900 (specs finding 4) | No move. The spec left this width out with its reason, and no check shows a plate meeting a part there. The close ran every scenario green. | `change_spec.md` § Locked Answers, Gap 5; `close_verdict.md` line 3 |
| the project card's test gate | The unit's merge added a Behave feature and its step file under `products/ka-desk/.behave/features/`. The card's `Test command:` runs nothing over that folder. Its `Behave: behave` line puts that layer in every change's close, which ran 238 scenarios green, as earlier reviews of this seed found. | `git diff --name-only --diff-filter=A 9284eda0^1 9284eda0 -- products/ka-desk`; `system/projects/ka-desk/project.md:10-11`; `close_verdict.md` line 3 |
| `products/ka-desk/docs/nfdr.md` QC-23 — the default window (security line 14) | No item. The NFDR names no window on purpose. The exception holds to 2026-12-30, and its upkeep row is due that day. | `products/ka-desk/docs/nfdr.md:326-333`; `system/upkeep.md:7` |
| `products/ka-desk/docs/threats.md` | The threats file states its trust boundaries and its threat classes, so no item asking for them is owed. A part holding `None.` is the product's decision. | `products/ka-desk/docs/threats.md:7-16` names a trust boundary; `products/ka-desk/docs/threats.md:20-27` names a threat class |

## Absent

- `deferred_decisions.md` — the unit wrote none.
- `tl_instruction.md` — the design reads `Needs a plan: no`, so no plan was written.
- `halt_report.md` — the unit sealed.
- This review ran no suite. The close ran the whole suite green at 1957c95 in the macOS guest.
