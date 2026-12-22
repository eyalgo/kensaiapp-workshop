# 宿場 Shukuba refine — `2026-12-09_open-a-named-project-and-read-it-live`

*Unit `2026-12-09_open-a-named-project-and-read-it-live`, sealed Tobiishi, reviewed 2026-12-09.
Station `look-and-read` (root). Seed `2026-12-08_open-a-project-and-see-it-live`.*

The caller named the key. `CONTEXT_PM.md` names the same key with `**Status:** Sealed`. The station
was resolved from the unit's `Shukuba:` trailers (`2026-12-08_look-and-read` on every unit commit),
and the seed from the station's item line.

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | sweep the product's companions | owner | `<CORE>/launchers/product-docs/launcher.sh ka-desk` | — | the companion item raised (SDD companion § 5.1) |
| 2 | walk the next change | owner | `<CORE>/launchers/walk/launcher.sh ka-desk` | 1 | Considered row 1 |
| 3 | re-run the card | Principal PM | none — `<CORE>/launchers/product-card/launcher.sh ka-desk`, which adds that run to the card | — | Considered row 3 |
| 4 | re-run the card | Principal PM | none — `<CORE>/launchers/product-card/launcher.sh ka-desk`, which adds that run to the card | — | Considered row 4 |
| 5 | cut a seed | Principal PM | none — answered by `nemawashi-refine` after the seed's retire, which writes new product work onto the product's documents for `seeds-from-product-docs` to cut, and cuts work no document should state through `seeds-from-idea` | — | recommendation 1 |
| 6 | route across projects | Principal PM | none — a `principal-pm:` session, on that recommendation | — | recommendation 2 |
| 7 | drop a seed | Principal PM | none — decided by `nemawashi-refine` after the seed's retire, which runs the drop itself | — | recommendation 3 |

Row 2 waits on row 1 because the next change on this station reads SDD § 6 S-1, and the sweep may
change it when it folds § 5.1.

## Read

| Artifact | Where | What it said, in a line |
|---|---|---|
| flow findings | `ka-desk · tobiishi · 2026-12-09_open-a-named-project-and-read-it-live`, `flow_findings/development-specs.md` | 0 blocking, 6 change-local (absence claims read from the server's code and not run, rules with no Examples row, an in-flight-loss edge, CP-69's unrecorded change, mechanism anchors, a downstream gate named), 0 skill-general |
| flow findings | the same, `flow_findings/development-content.md` | 1 blocking: "Run: {run name}" uses "run", which `CONTENT.md` § Terminology rejects. It shipped (`products/ka-desk/crates/ka-desk-core/src/domain/words.rs` line 208) and is now carried by the open station, Moves row 1. 2 change-local: a time with no date, and the undefined word "chain". |
| flow findings | the same, `flow_findings/development-design.md` | 0 blocking, 3 change-local (CP-102's seat-variable check has no design row, file rows that join jobs, CP-79's no-scroll bar has no row) |
| flow findings | the same, `flow_findings/development-plan.md` | 0 blocking, 1 change-local (CP-100, CP-107, CP-108 and CP-109 mapped to no task. The close ran the card's whole command green, `close_verdict.md`.) |
| flow findings | the same, `flow_findings/development-implementation.md` | 0 blocking, 5 change-local (the developer's coverage lines missed six defects that integrity found, two gate-environment lines, a packet divergence, one line cited for two files, `native_fakes.rs` not noted), 1 skill-general (no red-per-rule note → kaizen `implementation-red-per-rule-note`, not the route's) |
| code-integrity report | the same, `code-integrity-report.md` | `Integrity: pass` after six fixes (CP-73, CP-91, CP-67/68, CP-71, CP-77, CP-79) and two test repairs. Handed on: the journey reading withdrawn while open (a deferred decision, below), and the card's `Test command:` never runs `tests/native_fakes.rs` (Considered row 4). Seven calls made. Call 3 is the PM's, Considered row 9. |
| security report | the same, `security-report.md` | `Security: reported`, no holes in the code. Four lines under § Left for the PM, none with a covering record (the register lists each as "not accepted"). Line 20: the bookkeeping tool's `normalise` cannot read `cargo audit` or `pnpm audit` output. This is work in the shared core, recommendation 2. Line 21: no `docs/threats.md`. The NFDR names the trust boundaries and threats, so nothing is owed (Considered row 7). Line 22: default window used for RUSTSEC-2026-0543. The NFDR already says it names no window on purpose and that this flag recurs (Considered row 6). Line 23: no audit reads the exception record. Security seed recommended: recommendation 1. Commit read: 6a740d927abb0dc4cdf873d357aa7a85033d642b. Judged on: 2026-12-09 — the committer date of the commit read, in UTC. |
| developer's closing commit | 281f5a4b | "implementation complete". It records one packet divergence (`conventions.md:49`, doc examples) and says no card command cannot pass, though the whole command was not run. |
| deferred decisions | the same, `deferred_decisions.md` | Six entries, all "Owner: none — for shukuba-refine". The scene and motion, where focus starts, and reflow with the no-scroll bar are the open station's own bar, items 5, 7 and 8. The trail's entries by name go to SDD § 6's `find-and-copy`, which no seed carries (Considered row 8). A step's place in the chain → the SDD companion § 5.1 (Moves row 2). The journey reading withdrawn while open → carried by the open station (Moves row 1). |
| the closing commit's `Deferred:` lines | 281f5a4b | `Deferred: none.` — no line names a deferred task (`git log -1 --format=%B 281f5a4b \| grep '^Deferred:'` → line 119, `Deferred: none.`) |
| corrections owed | `tl_instruction.md` § Corrections owed while there (the design reads `Needs a plan: yes`) | Six lines, all in files the unit opened itself, so none is owed outside its reach. Each now reads as corrected on `main`: `desk.rs` line 1 says "the eleven ports"; `native.rs` lines 1–2 list the clock; `main.rs` line 59 names the one shared `Arc`; `architecture.rs` lines 90–93 name `journey_server`; `port.ts` line 160 says "seven". |
| work handed on | `change_spec.md` § Out of Scope | The scene, motion, focus start, reflow, the no-scroll bar, offline typefaces and `look-and-read.spec.ts` are the open station's own bar (items 5, 7, 8 and the machine bar). Trail entries by name → `find-and-copy` (Considered row 8). A step's place in the chain → SDD companion § 5.1. Waiting items, the finish line and unpicked seeds are bounded by FDR OOS-17 and hand on nothing. Several instances → `switch-and-continue`, as the earlier refine recorded. The installer and CI → `ka-desk · nemawashi · 2026-11-25_install-ka-desk-from-a-disk-image`. The sign-off → the station's `## Sign-off`. |

## Upstream

`git log --since=2026-12-08T15:55:34+01:00 --name-status -- products/ka-desk/docs` (the seed's first
commit, 2be39662). What the earlier refine of this seed listed (2276ba34, 7e3dea74 → 92f45c64,
f808cbc7 → 6dd9209b, 26df16d4) is unchanged. Since then:

- 027f6076 → b2b04d96 → c9c65349, NFDR v8: six architecture items folded (`std::fs` owners,
  `window_title`, QC-25 entry points, layer 5's reach, one `warn` line per continued failure).
- 8229c50a → fe46b5d6, NFDR v9: QC-23 names no advisory window, on purpose (RN-30). The architecture
  companion is closed.

None of these changes the station's bar. S-1's *Reached when* (`products/ka-desk/docs/SDD.md` line
326) has not moved since the seed was cut.

Live `*_open_issues.md` before this run: none (`find products/ka-desk/docs -name '*_open_issues.md'`
printed nothing). After it: `SDD_open_issues.md`, raised here.

## Held

None. `system/logs/chain-ka-desk-state.json` reads `ended: settled`, `pending: null`, so no product
chain is in flight. No change unit is open, because the only folder at `journey/tobiishi/`'s root
holds a `halt_report.md` and no `change_request.md` (Considered row 11).

## Moves

| Move | On | Why | Source | Commit |
|---|---|---|---|---|
| modify a station | `ka-desk · shukuba · 2026-12-08_look-and-read` | Two defects the unit shipped now have an owner: the open station, whose guardrail 3 and bar they fail. The held journey reading stays on screen, unmarked, after `read_journey` is withdrawn. "Run:" uses a term `CONTENT.md` rejects. The note also says item 5's place in the chain waits on the SDD item. The reached-when is unchanged, so this is not a re-aim. | `products/ka-desk/crates/ka-desk-core/src/domain/project_screen/stands.rs` lines 11–16; `deferred_decisions.md` § A journey reading withdrawn while a project is open; `products/ka-desk/crates/ka-desk-core/src/domain/words.rs` line 208; `products/ka-desk/docs/CONTENT.md` line 99; `flow_findings/development-content.md` (the blocking finding) | 141c823b |
| raise a companion item | `products/ka-desk/docs/SDD_open_issues.md` § 5.1, opened from `sdd_open_issues_template.md` | Shape 6: item 5's "its place in the chain" cannot be met where it stands, and nothing on the route lands it. None of the three readings S-1 limits itself to gives a chain or a position, and FDR R-21/R-68 say such a part says it cannot be shown yet. Which reading S-1 takes is the SDD's call. | `products/ka-desk/docs/SDD.md` line 326; the shared core's `mcp/kensai_mcp/entrypoints/kensaiapp/server.py` lines 389–397 (`read_change_step` gives a name and a run per waiting step); `products/ka-desk/docs/fdr.md` lines 129, 234; `products/ka-desk/crates/ka-desk-core/src/domain/words.rs` line 209 | 2e64235b |

## Considered, not moved

| Seed, station or document | Why it stays | Source |
|---|---|---|
| `ka-desk · shukuba · 2026-12-08_look-and-read` | Not reached. Shape 6: except item 5's place in the chain (the SDD item), everything its bar still needs is the station's own work: the scene, motion and pause, where focus starts, reflow, `look-and-read.spec.ts`, the two defects, and the owner's sign-off. Nothing waits on a later station. Its next change is owed. No owner's-act row: changes are still owed before the sign-off, and no refine has re-aimed its bar, so the count is 0. | `products/ka-desk/docs/SDD.md` line 326; `ls products/ka-desk/web/src` (no `motion/`); `ls products/ka-desk/web/tests/e2e` (no `look-and-read.spec.ts`); `ka-desk · shukuba · 2026-12-08_look-and-read` § Sign-off ("None yet.") |
| `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live` | Its one station is unticked and open. Its checklist line names the place in the chain as the SDD does, and the SDD's words govern, so it waits on the fold, not on an edit here. | `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live` (line 21) |
| `products/ka-desk/.behave/features/` | The merge added five feature files, two scripted-server fixtures and a steps file there. The card's `Test command:` runs no `behave`, so they run outside the gate, and only the close ran them (84 scenarios passed). The earlier refine named the same folder, and the card has not changed. A `re-run the card` row is owed again. | `git diff --name-only --diff-filter=A 6a740d92^1 6a740d92` → 5 `.feature` files under `products/ka-desk/.behave/features/`; `system/projects/ka-desk/project.md` `Test command:`; `close_verdict.md` |
| `products/ka-desk/web/tests/e2e/` | The merge added `project.spec.ts`. The card runs `vitest run`, whose projects include only `tests/unit`, `tests/integration`, `tests/application`, `tests/architecture` and `tests/ui`, and no `playwright test`. That run should also settle the integrity report's hand-on: `crates/ka-desk-app/tests/native_fakes.rs` runs only with `--features test-bridge`, which the card does not pass. | `git diff --name-only --diff-filter=A 6a740d92^1 6a740d92` → `products/ka-desk/web/tests/e2e/project.spec.ts`; `products/ka-desk/web/vitest.config.ts` lines 14–25; `code-integrity-report.md` § Calls made, Handed on |
| `products/ka-desk/docs/nfdr.md` | The NFDR names at least one trust boundary and at least one threat class, so no item asking for them is owed. | `products/ka-desk/docs/nfdr.md:203-207` names a trust boundary; `products/ka-desk/docs/nfdr.md:208-210` names a threat class |
| `products/ka-desk/docs/nfdr.md` QC-23 (security report line 22, default window) | The NFDR already says it names no window on purpose and that the security step flags each exception for this. That is the owner's ruling, folded in v9, so a second item would ask what the document has answered. | `products/ka-desk/docs/nfdr.md` lines 741–743 and 949 (RN-30); fe46b5d6 |
| `products/ka-desk/docs/nfdr.md` § 2 (security report line 21, no `docs/threats.md`) | Not a hole and not a gap in the product's records. The NFDR names the trust boundaries and threats, and the review used them (it cites "NFDR § 2 (a)"). A separate threats file is the security step's convention, not one ka-desk's records adopt. | `products/ka-desk/docs/nfdr.md` lines 203–210; `security-report.md` line 51 |
| SDD § 6 `find-and-copy` (trail entries and unpicked seeds by name, with the find field) | Handed on by the spec and the deferred decisions. The SDD carries it as a later slice, and no seed does yet. The docs cut the Principal PM's `nemawashi-refine` names at this seed's retire covers slices no candidate carries, so it is not recommended separately here. | `products/ka-desk/docs/SDD.md` § 6 S-1 *Not in this slice*; `ls system/projects/ka-desk/journey/nemawashi/unpicked/` (three seeds, none for it) |
| code-integrity call 3 (the reopening waits while a tool is missing or a core is being looked for) | The PM's call. It holds: CP-71's "after the first look" read with CP-59's screens in front of the list, and no station line asks otherwise. | `code-integrity-report.md` § Calls made, 3 |
| change-local flow findings (the 16 not routed above) | Each is about this unit's own artifacts and ends with it. None names work that has no owner. The spec's in-flight-loss edge and its rules with no Example row are tests later units on the same station may add. They are not route work. | the five `flow_findings/*.md` above |
| the untracked folder of the first unit's key at the change units' root | Unchanged since the earlier refine. It holds only the `halt_report.md` of that unit's first, failed worktree creation, and that unit sealed. A review does not delete files. It is named here so a cold reader is not misled. | `git status --short` → `?? system/projects/ka-desk/journey/tobiishi/2026-12-08_add-an-instance-on-first-use/` |
| `ka-desk · nemawashi · 2026-11-25_install-ka-desk-from-a-disk-image`, `ka-desk · nemawashi · 2026-12-08_pick-a-seed-and-see-the-result` | Each rests on this seed's app. Nothing the unit found touches them. | their *Relation* sections |

## Absent

- The halt report: a sealed unit produces none in its trail folder.
- `change_design.md` § Records this change makes false is not the source: the design reads
  `Needs a plan: yes`, so the plan's § Corrections owed while there was read.
