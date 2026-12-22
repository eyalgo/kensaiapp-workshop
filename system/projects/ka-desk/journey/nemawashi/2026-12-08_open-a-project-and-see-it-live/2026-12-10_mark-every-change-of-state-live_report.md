# 宿場 Shukuba refine — `ka-desk · tobiishi · 2026-12-10_mark-every-change-of-state-live`

*Sealed unit reviewed 2026-12-14. Station `ka-desk · shukuba · 2026-12-08_look-and-read` is open; seed `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live` is active. The caller supplied the unit key; the PM context names the same sealed unit. Merge and starting commit: 05fc64f2e7ad4b5550d7c8525f27bd4b920168a6. Unit commits: `git log 05fc64f2^1..05fc64f2^2`; the seal's station trailer resolves the station, whose item line resolves the seed.*

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | sweep the product's companions | owner | `<CORE>/launchers/product-docs/launcher.sh ka-desk` | — | Moves row 3; `products/ka-desk/docs/CONTENT_open_issues.md` §§ 3.1–3.2 |
| 2 | walk the next change | owner | `<CORE>/launchers/walk/launcher.sh ka-desk` | 1 | Considered row 1; Moves row 1 |
| 3 | the owner's act | owner | none — walk that station yourself, then resume with `<CORE>/launchers/build-idea/launcher.sh ka-desk` | 2 | Considered row 2 |
| 4 | re-run the card | Principal PM | none — `<CORE>/launchers/product-card/launcher.sh ka-desk`, which adds that run to the card | — | Considered row 4 |
| 5 | route across projects | Principal PM | none — a `principal-pm:` session, on that recommendation | — | recommendation 1 |
| 6 | cut a seed | Principal PM | none — answered by `nemawashi-refine` after the seed's retire, which writes new product work onto the product's documents for `seeds-from-product-docs` to cut, and cuts work no document should state through `seeds-from-idea` | — | recommendation 2 |
| 7 | drop a seed | Principal PM | none — decided by `nemawashi-refine` after the seed's retire, which runs the drop itself | — | recommendation 3 |

Row 2 follows the content sweep because the remaining availability marks need words under the standard it may move. Row 3 is the real-Mac sign-off after the remaining code work, not permission to stop that work early. Row 4 is independent: this review does not make the next change wait for a card run, but QC-47 work cannot pass without its tool installed. No next move above is executed by this review.

## Read

All change-relative filenames below belong to `ka-desk · tobiishi · 2026-12-10_mark-every-change-of-state-live`.

| Artifact | Where | What it said, in a line |
|---|---|---|
| flow findings — specs | the unit, `flow_findings/development-specs.md:14-18` | One blocking change-local finding: QC-47 was handed on in place of its required test. The missing core test and absent installation in the card are confirmed; Moves row 1 retains the obligation and prerequisite. One non-blocking change-local finding concerns hypothetical checker verdicts not actually exercised; it does not establish a current gate failure and ends with this unit's evidence limitation. |
| flow findings — design | the unit, `flow_findings/development-design.md:8-8` | One non-blocking change-local finding: CP-525's measurement mapped only to budgets. The product's actual measurement command and fail-on-unmeasured setting remain present (`products/ka-desk/docs/code-quality.md:63-85`; `code-quality.json:70`). No new product work follows solely from an old mapping omission. |
| flow findings — plan | the unit, `flow_findings/development-plan.md:13-15` | Two non-blocking change-local findings: the plan weakened a readonly sketch and invented a review subsection. The implementation retains readonly (`products/ka-desk/web/src/view/change-mark.ts:5-14`); 42fc7c4 supplies the semantic/logger review verdicts. The handoff records stay frozen; no mutable implementation or unowned product fix was established. |
| flow findings — implementation | the unit, `flow_findings/development-implementation.md:23-27` | Three non-blocking change-local findings: missing key assertion for pending/refused/superseded openings, incomplete isolated-rule failure evidence for the ledger and line rise, and focused host checks outside prescribed environments. The first two become station proof work (Moves row 1); retain the environment limitation without presenting focused host runs as guest/container evidence. |
| flow findings — content | the unit, `flow_findings/development-content.md:9-36` | Clean. Its input still names two missing standing wording rules (`change_text.md:128-138`); their occurrences are shipped strings, so Moves row 3 raises them with the Content Manager. |
| code-integrity report | the unit, `code-integrity-report.md` §§ The tests added or fixed, The finding, Calls made, How the tests were run | `Integrity: pass`; four added cases, no production repair, readonly decision retained. Focused host verification is expressly limited; this review certifies no fresh suite pass. The implementation audit's key/proof gaps remain accounted for rather than being erased by this verdict. |
| security report | the unit, `security-report.md` | `Security: reported`; no owner's question under Why the run stopped. Four left lines are individually accounted for below. The register command exited 0 at the starting commit; its displayed output was truncated, so the four target entries were not retained. No acceptance was established from that display. The separate committed-tree check returned no acceptance records. Commit read: 05fc64f2e7ad4b5550d7c8525f27bd4b920168a6. Judged on: 2026-12-14 — the committer date of the commit read, in UTC, independently verified as 2026-12-14T07:15:57+00:00. No second register read was made. |
| security left line 9 | `system/projects/ka-desk/journey/tobiishi/trail/2026-12-10_mark-every-change-of-state-live/security-report.md` line 9 | Uncovered. Cargo and pnpm commands completed with exit 0; bookkeeping refused both outputs. Recommendation 1 carries shared-core work. These are normalization refusals, not failed tests or denied audit commands. |
| security left line 10 | `system/projects/ka-desk/journey/tobiishi/trail/2026-12-10_mark-every-change-of-state-live/security-report.md` line 10 | Uncovered. The recorded OSV approval denial preceded execution; no scan result exists from that operation. Recommendation 2 carries the outstanding coverage and approval prerequisite. This run neither repeats nor replaces that denied scan. |
| security left line 11 | `system/projects/ka-desk/journey/tobiishi/trail/2026-12-10_mark-every-change-of-state-live/security-report.md` line 11 | Uncovered. The default window is already explicit and intentional in QC-23 and RN-30; Considered row 9 records why no duplicate companion item is owed. No exception or acceptance record is changed. |
| security left line 12 | `system/projects/ka-desk/journey/tobiishi/trail/2026-12-10_mark-every-change-of-state-live/security-report.md` line 12 | Uncovered. Exception-aware auditing is executable work no live seed carries; recommendation 2 asks for a security seed. QC-23's bare commands and the existing exception file were read directly. |
| developer's closing commit | a097f4faf3794b51ce0e26c86f390aa32b49456c | Latest `Role: Developer` commit in the prescribed merge range: the scene/window sizing repair, which reports its earlier guest failures and prototype result. The implementation-specific closing marker 42fc7c40030da805553c03e8996df6ad4b3bfce6 was read as well: independent lifetimes/reopening work, named review verdicts, ten extra cases, and disclosed focused host verification. Their historical results are not fresh runs here. |
| deferred decisions — scene | the unit, `deferred_decisions.md:14-19` | Owner was none. UX-F2 step 5's scene transition still has a site: `products/ka-desk/web/src/view/scene.ts:101-114` redraws and attaches recurring effects. Moves row 1 gives this existing obligation to the open station. |
| deferred decisions — availability | the unit, `deferred_decisions.md:21-26` | Owner was none. `project_screen/running.rs:18-55` and `changed.rs:18-30` still leave the other two readings' availability changes without the journey-style change line. Moves row 1 carries the occurring forms, with unavailable information still never claimed changed. |
| deferred decisions — waiting | the unit, `deferred_decisions.md:28-33` | No waiting item occurs: the product's `waits_part()` draws fixed unavailable-kind lines (`products/ka-desk/crates/ka-desk-core/src/domain/project_screen.rs:204-221`). Considered row 6 is the non-occurrence; no carrier, companion or recommendation is added for hypothetical waiting items. |
| the closing commit's `Deferred:` lines | a097f4faf3794b51ce0e26c86f390aa32b49456c; supplemental marker 42fc7c40030da805553c03e8996df6ad4b3bfce6 | Absent: filtering both commit bodies for lines beginning `Deferred:` returned `[]` for each. |
| corrections owed | absent — the unit's `change_design.md:8` reads Needs a plan: yes, so `tl_instruction.md` is the source | The plan has no Corrections owed while there heading and no Owed outside this change's reach entry (`rg -n 'Corrections owed|Owed outside'` on that plan found none). No fallback to the design's section is made. |
| work handed on | the unit, `change_spec.md:332-357` | Scene and availability work go to Moves row 1; waiting has no occurrence (Considered row 6). Focus/reflow/offline typefaces, QC-36 warn lines, moving the motion assembly, the earlier motion-rule tests and sign-off remain on the existing station. The move/write restrictions fence scope and hand no work on. |

## Upstream

The seed's creation date was read with `git log --diff-filter=A --follow --format=%cI -- <seed>`:
`2026-12-08T15:55:34+01:00`. The upstream inventory was
`git log --since=2026-12-08T15:55:34+01:00 --name-status -- products/ka-desk/docs/`.
Its live-document changes are SDD, SRS, DESIGN, NFDR, threats, code-quality guidance,
ADR-0003, ADR-0010 and the ADR index; answered companions and their trails record the folds.

| Document | Consequence for the route | Checked owner/source |
|---|---|---|
| `SDD.md` | S-1 still owns the whole live read-only workflow; unavailable chain position is stated as unavailable; static scene/rendering and motion have separate owners. No later slice is imported into this station. | `products/ka-desk/docs/SDD.md:102-116,311-331`; 061d85d4, fbfa7739 |
| `SRS.md` | The offline check makes every offered move; a build offering none does not invent one. Offline typefaces remain the station's work. | `products/ka-desk/docs/SRS.md:301,342`; 663ebb34 |
| `DESIGN.md` | A focused panel enters without fading; the focus ring rides with its control. This closes the earlier design question without changing this station's bar. | `products/ka-desk/docs/DESIGN.md:446-453,529-539,699-713`; da5d2f98 |
| `nfdr.md` | QC-45's CI check is aligned; QC-47 still requires the Rust checks and installed tool; current adapter/entry-point sets include reduced motion; the whole-suite environment is the macOS guest. Product-card work is still owed. | `products/ka-desk/docs/nfdr.md:138-154,165-177,308-314,509-522,591-607,1030-1047,1065-1112`; 2276ba34, 4d340430, 08c8cebb, 1d85e185 |
| `adr/0003…`, `adr/0010…`, ADR index | ADR-0010 supersedes the older discovery order. The station already follows the current core-finding contract; no route reorder follows. | `products/ka-desk/docs/adr/0010-find-each-instances-core-in-kensaiapps-own-order.md:28-45`; 92f45c64 |
| `code-quality.md` | The program-owned measurement fails on an unmeasured production file or a file beyond budget. An omitted old design mapping does not remove that obligation. | `products/ka-desk/docs/code-quality.md:63-85`; `products/ka-desk/code-quality.json:70`; 3275dbdc |

No live product companion existed at the start (`rg --files products/ka-desk/docs` filtered for
`*_open_issues.md` returned none). This review opens only the CONTENT companion, two items,
in f8adaa90. The NFDR exists; no live companion at the start had a Companion to pointer naming it.
The threats file was read from the starting commit with line numbers, before editing; its one
outcome appears in Considered row 8.

## Held

None. The product-docs state has schema 2, `ended: settled` and `pending: null`, so it holds no
spine document (`system/logs/chain-ka-desk-state.json`; engine `STATE_SCHEMA = 2`). The open-unit
probe printed `Open units holding change_request.md: []` and `Parked stations: []`.
The untracked first-unit folder contains a halt report only, not an open intake.
The journey server reads this change walk as waiting on `refine`, which is this review,
not an unfinished unit holding the route (`read_change_step ka-desk` → running, step refine).

## Moves

| Move | On | Why | Source | Commit |
|---|---|---|---|---|
| modify a station | `ka-desk · shukuba · 2026-12-08_look-and-read` | Record delivered marks, timing-test assertions and return wording; carry the occurring scene/availability deferrals and key/rule proof gaps; retain the required Rust architecture work and its card prerequisite. Remove the false parenthetical that the browser spec is absent. The reached-when is unchanged. | `products/ka-desk/crates/ka-desk-core/src/domain/change_marks.rs:146-170`; `words.rs:254`; `products/ka-desk/web/tests/e2e/project.spec.ts:21-59`; the unit's deferred decisions, implementation/specs findings; the checked absent core architecture test | 61bca0d0 |
| modify seeds | `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`; `ka-desk · nemawashi · 2026-11-25_install-ka-desk-from-a-disk-image`; `ka-desk · nemawashi · 2026-12-08_name-the-look-and-read-check-in-the-ci-obligation` | Remove the active seed's false skeleton-only claim and repair the folded CI wait wherever live seed prose still states it. Each departure has its divergence line; no ticked line, delivery order or scope changes. | `products/ka-desk/docs/nfdr.md:591-607`; 2276ba34; the project-view implementation at 05fc64f2; search anchors QC-45, the companion path and tracking-seed name across this project's journey | 61bca0d0 |
| raise companion items | `products/ka-desk/docs/CONTENT_open_issues.md` §§ 3.1–3.2, opened from `content_open_issues_template.md` | The shipped item-change strings and their observed-time ages have no standing pattern/meaning in the verbal language. The Content Manager owns those rules. | `products/ka-desk/docs/CONTENT.md:80-84,99,134-199`; `products/ka-desk/crates/ka-desk-core/src/domain/words.rs:275-279`; `change_marks.rs:156-166,190-215`; unit `change_text.md:128-138` | f8adaa90 |

No park, un-pick, close or drop is made. The sealed unit is not droppable, and the active station
still has its own reachable work; its seed slot is not blocked by a later station (Considered row 1).

## Considered, not moved

| Seed, station or document | Why it stays | Source |
|---|---|---|
| `ka-desk · shukuba · 2026-12-08_look-and-read` | Not reached. Shape 6: the full S-1 clause requires the live reading, marks/motion, focus/reflow/offline behavior, timing, recovery and real-Mac observation. Those are existing facilities or this station's own remaining work, not a later slice's. QC-35 applies only to offered moves; QC-45/46 installer execution belongs to S-2, not S-1. QC-47 requires the card tool prerequisite and Rust checks; the review does not substitute review for them or claim the entire bar passes. Continue other station work, with availability wording following the content sweep. | `products/ka-desk/docs/SDD.md:311-331,333-343` (whole S-1/S-2 clauses); `nfdr.md:138-154,441-448,591-619`; `system/projects/ka-desk/project.md:10-13`; Moves row 1 |
| the same station — owner's act and re-aim count | The station still owes the owner's real-Mac sign-off after its remaining changes, so both a walk row and a later owner's-act row are owed. Its Sign-off reads None yet. The earlier chain-position correction is one re-aim; this run changes no bar requirement, only carriers and a false absence note. There is no second re-aim forcing an immediate done question. | `ka-desk · shukuba · 2026-12-08_look-and-read`, Reached when and Sign-off; `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`, dated 2026-12-10 divergence; `products/ka-desk/docs/SDD.md:326`; `nfdr.md:635-650` |
| `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live` | The one station remains unticked, so no seed retire is owed and no un-pick frees a useful slot. The station carries the placed work; its checklist needs no recut. | the seed's Stations checklist; station Sign-off; `products/ka-desk/docs/SDD.md:325-331` |
| `products/ka-desk/.behave/features/` and the project card | The merge added five `.feature` files here; the card's Test command runs Cargo, Clippy, Vitest and Playwright but no Behave. One re-run-the-card row is owed for this folder. The same run should address QC-47's absent cargo-modules installation in Setup and Dependencies. Layer 7 remains outside that Test command until the card includes it; this says nothing against the chain's separate scenario close. | `git diff --name-only --diff-filter=A 05fc64f2^1 05fc64f2 -- products/ka-desk` → five named `.feature` files; `system/projects/ka-desk/project.md:10-13`; `products/ka-desk/docs/nfdr.md:138-154,1037-1042` |
| other added test files | Core child tests are covered by Cargo; `web/tests/ui/change-marks.test.ts` is covered by Vitest's UI project. Support Python files are not separate feature files. No further first-layer card row follows from this merge's added files. | the same added-file inventory; `products/ka-desk/web/vitest.config.ts:10-35`; project card Test command |
| waiting-item marks and announcements | The form does not occur: `waits_part()` draws fixed explanatory lines, not waiting records. The request explicitly fences waiting, and no new station, companion, seed recommendation or next move follows from this non-occurrence. | `products/ka-desk/crates/ka-desk-core/src/domain/project_screen.rs:204-221`; unit `change_spec.md:344-349`; product-source search/read |
| `ka-desk · nemawashi · 2026-12-08_pick-a-seed-and-see-the-result` | Remains a candidate: its real offer/admission/reconciliation contracts and first-slice prerequisite are unchanged. No ownerless work from this unit belongs ahead of those contracts. | `products/ka-desk/docs/SDD.md:345-355`; the seed's Rests on/entry-gate text |
| `products/ka-desk/docs/threats.md` | The threats file states its trust boundaries and its threat classes, so no item asking for them is owed. A part holding `None.` is the product's decision. | `products/ka-desk/docs/threats.md:7-7` names a trust boundary; `products/ka-desk/docs/threats.md:20-20` names a threat class |
| `products/ka-desk/docs/nfdr.md` QC-23 — default-window flag | No duplicate item: the document expressly names no window of its own, and RN-30 records the owner's deliberate default-window ruling. The flag asks for wording already settled; changing the owner's ruling is not this review's decision. | `products/ka-desk/docs/nfdr.md:308-314,1015-1029`; `products/ka-desk/checks/deps/advisory_exceptions.toml:1-9` |
| `ka-desk · nemawashi · 2026-11-25_install-ka-desk-from-a-disk-image` | Its stale companion wait is repaired, but it still follows S-1's app and native reading by the owner's delivery order. It is not picked or expanded into CI work here. | `products/ka-desk/docs/SDD.md:333-343,411-435`; Moves row 2 |
| `ka-desk · nemawashi · 2026-12-08_name-the-look-and-read-check-in-the-ci-obligation` | Its sole document alignment is complete. A drop is recommendation 3; this review never drops a seed. | `products/ka-desk/docs/nfdr.md:591-607`; 2276ba34; Moves row 2 |
| the untracked first-unit folder | It holds only an old halt report, with no change_request.md, and therefore holds no seed or station. A route review does not delete it. | initial `git status --short` lists this unrelated folder; open-intake probe returned `[]` |

## Absent

- Halt report for this unit: a sealed unit produces none in its sealed folder.
- Corrections-owed section in the selected plan, and closing `Deferred:` lines: absent as accounted for in Read.
- Live product companions at the start: none. This run's CONTENT companion is recorded in Moves.
- Parked stations, other open intakes and `system/logs/chain-change-ka-desk-state.json`: absent in the inventory.
- Relevant security-register entry text and its printed Judged on field were not retained because the command display was truncated, although the command exited 0. The captured commit and UTC date were independently checked; the captured tree holds no acceptance records. No acceptance was inferred, no register retry was made, and no acceptance file was written.
- Fresh product-suite, scanner or owner-sign-off result from this review: none; this run made static source/configuration checks and routes the existing evidence and its limits.

Language resolution for the source checks: Rust and TypeScript, step 1 from the card's Languages
field, through their packet routers. Testing destinations and the product's NFDR define test
locations; no code or test is authored by this review. The report/recommendations home is the
resolved seed folder, per the structure map § 2, journey/nemawashi folder-seed form.
