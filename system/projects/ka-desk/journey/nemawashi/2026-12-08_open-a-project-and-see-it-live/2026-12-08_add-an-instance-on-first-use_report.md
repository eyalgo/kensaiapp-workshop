# 宿場 Shukuba refine — `2026-12-08_add-an-instance-on-first-use`

*Unit `2026-12-08_add-an-instance-on-first-use`, sealed Tobiishi, reviewed 2026-12-09.
Station `look-and-read` (root). Seed `2026-12-08_open-a-project-and-see-it-live`.*

The key was named by the caller; `CONTEXT_PM.md` names the same key with `**Status:** Sealed`. The
station was resolved from the unit's `Shukuba:` trailers; the seed from the station's item line.

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | sweep the product's companions | owner | `<CORE>/launchers/product-docs/launcher.sh ka-desk` | — | the companion item raised (architecture companion § 3.1–3.7) |
| 2 | walk the next change | owner | `<CORE>/launchers/walk/launcher.sh ka-desk` | 1 | Considered row 1 |
| 3 | re-run the card | Principal PM | none — `<CORE>/launchers/product-card/launcher.sh ka-desk`, which adds that run to the card | — | Considered row 4 |
| 4 | drop a seed | Principal PM | none — decided by `nemawashi-refine` after the seed's retire, which runs the drop itself | — | recommendation 3 |
| 5 | cut a seed | Principal PM | none — answered by `nemawashi-refine` after the seed's retire, which writes new product work onto the product's documents for `seeds-from-product-docs` to cut, and cuts work no document should state through `seeds-from-idea` | — | recommendation 1 |
| 6 | route across projects | Principal PM | none — a `principal-pm:` session, on that recommendation | — | recommendation 2 |

Row 2 waits on row 1 because the next change on this station (the journey server connection and the
project view) reads the NFDR and ADR-0008, which the sweep may move.

## Read

| Artifact | Where | What it said, in a line |
|---|---|---|
| flow findings | `ka-desk · tobiishi · 2026-12-08_add-an-instance-on-first-use`, `flow_findings/development-specs.md` | 0 blocking, 5 change-local (evidence, altitude, handed-down steps, four unlisted edges, fold reasons not in Locked Answers), 0 skill-general |
| flow findings | the same, `flow_findings/development-content.md` | 0 blocking, 1 change-local (two strings lead into a path joined at runtime; words kept) |
| flow findings | the same, `flow_findings/development-design.md` | 0 blocking, 2 change-local coverage gaps (no test asserts a leaked token absent from the view and settings file; no test asserts the `looking` state) |
| flow findings | the same, `flow_findings/development-plan.md` | 0 blocking, 4 change-local (CP-42/CP-44 keyboard and name rules unasserted; two CP-39 log cases; `choose_instance_core` on an unlisted instance; incomplete `Dependencies:` lines) |
| flow findings | the same, `flow_findings/development-implementation.md` | 0 blocking, 3 change-local (no one-rule-reverted red; Task 42's red never seen; a line count true at its commit) |
| code-integrity report | the same, `code-integrity-report.md` | `Integrity: pass` after three fixes (checking line on coming to the front, focus after removal, `createRemoval` split); handed on one packet departure, the dropped adapter errors (see deferred decisions) |
| security report | the same, `security-report.md` | `Security: reported`, no holes in the code. Four lines under § Left for the PM, none with a covering record (`## Acceptance records not taken`: none): line 9, the bookkeeping tool's `normalise` cannot read `cargo audit` or `pnpm audit` output — work in the shared core, recommendation 2; line 10, default window used for RUSTSEC-2026-0543 — raised as a companion item on the NFDR: architecture companion § 3.5; line 11, no audit reads the exception record — security seed recommended: recommendation 1; line 12, the tinypool pin's file is named by no record — raised as architecture companion § 3.6. Commit read: 032d21e9d925d30605fd9b17fff44ee33f76f242. Judged on: 2026-12-09 — the committer date of the commit read, in UTC. |
| developer's closing commit | 875542cd | "implementation complete"; its notes record Task 42 landed with its red never seen failing (a context cap), and the `renderer.ts` line count true at the commit |
| deferred decisions | the same, `deferred_decisions.md` | Eight entries, all "Owner: none — for shukuba-refine". Five (the "Project name" field and opening; the server and its three readings; the project view, live updates and timing; motion and pause; reopening on the last-open project) are owned by the open station's bar, items 2, 3, 5, 6, 7 and 9. "Add an instance…" on the project list is SDD § 6's `switch-and-continue` (several instances), which no seed carries yet — Considered row 3. The CP-45 `std::fs` reading is architecture companion § 3.1. The dropped adapter errors are architecture companion § 3.7. |
| the closing commit's `Deferred:` lines | 875542cd | absent — `git log -1 --format=%B 875542cd \| grep '^Deferred:'` prints nothing; the integrity report says the same |
| corrections owed | `tl_instruction.md` § Corrections owed while there (the design reads `Needs a plan: yes`) | Five *Owed outside this change's reach* lines. QC-12/QC-20 `std::fs` → companion § 3.1. QC-25 entry points → § 3.2. § 9 layer 5 scope → § 3.3. ADR-0008 lists and QC-12 `window_title` → § 3.4. The station's guardrail on the Behave layer → a journey file, not a product record: Moves row 1. Each product record was read on `main` and does not yet say the correction (`nfdr.md` lines 131–140, 217–222, 260–265, 545; ADR-0008 lines 24–29). |
| work handed on | `change_spec.md` § Out of Scope | The field and opening, the server, the view and timing, motion, reopening, and `look-and-read.spec.ts` all land on the open station's bar (items 2–7, 9 and the machine bar). "Add an instance…" and several instances → `switch-and-continue`, Considered row 3. The installer and CI → `ka-desk · nemawashi · 2026-11-25_install-ka-desk-from-a-disk-image`. The owner's sign-off → the station's `## Sign-off`. |

## Upstream

`git log --since=2026-12-08T15:55:34+01:00 --name-status -- products/ka-desk/docs` (the seed's first
commit, 2be39662):

- 2276ba34, NFDR v5: QC-45 now names `tests/e2e/look-and-read.spec.ts`; architecture companion closed.
  This folds what `ka-desk · nemawashi · 2026-12-08_name-the-look-and-read-check-in-the-ci-obligation`
  tracks — Moves row 2, recommendation 3.
- 7e3dea74 → 92f45c64, ADR-0010 and NFDR v6: an instance's core is found in KensaiApp's own order; the
  companion closed. The station's item 1 ("found as host or satellite, or the owner chooses") holds
  under it; the unit built the new order.
- f808cbc7 → 6dd9209b, SRS v7 and NFDR v7: the no-network check makes each move the screen offers;
  both companions closed. The station's item 10 and guardrail still hold.
- 26df16d4: `docs/code-quality.md` added. Read by the walk's code-quality step; nothing on the route
  cites it.

Live `*_open_issues.md` before this run: none (`find products/ka-desk/docs -name '*_open_issues.md'`
printed nothing). After it: `architecture_open_issues.md`, raised here.

## Held

None. `system/logs/chain-ka-desk-state.json` reads `ended: settled`, `pending: null`, so no product
chain is in flight. `system/logs/chain-walk-ka-desk-state.json` is this walk, at its `refine` step on
this unit. No change unit is open: the only folder at `journey/tobiishi/`'s root holds a
`halt_report.md` and no `change_request.md` (Considered row 5).

## Moves

| Move | On | Why | Source | Commit |
|---|---|---|---|---|
| modify a station | `ka-desk · shukuba · 2026-12-08_look-and-read` | The guardrail said the card had not made the Behave call; the card reads `Behave: behave` since 80f9ba23 (2026-12-08, before the seed's cut), NFDR RN-5 says the same, and the unit's close ran 53 Behave scenarios. Rewritten to say the Behave layer is in; the reached-when is unchanged, so this is not a re-aim. | `tl_instruction.md` § Corrections owed while there, line 5; `system/projects/ka-desk/project.md` `Behave:` line; `products/ka-desk/docs/nfdr.md` line 573; `close_verdict.md` | 9421e576 |
| modify a seed | `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live` | The same stale clause stood in "Left open"; removed, with a dated divergence line. A fact found changed is repaired everywhere it is stated. | `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live` (line 27, before the edit); `products/ka-desk/docs/SDD.md` § 6 (the machine bar supplements the applicable NFDR checks, Behave included) | 9421e576 |
| modify a seed | `ka-desk · nemawashi · 2026-12-08_name-the-look-and-read-check-in-the-ci-obligation` | It stated QC-45's old wording and the open companion § 3.1 as current; both changed. A dated note says the fold landed and its reached-when holds. | `grep -n "look-and-read.spec" products/ka-desk/docs/nfdr.md` → line 630, QC-45; 2276ba34 | 9421e576 |
| raise a companion item | `products/ka-desk/docs/architecture_open_issues.md` § 3.1–3.7 (opened from the architecture template) | Four product records the unit made false and could not edit, two security lines that say what the NFDR should state, and the adapter-logging gap only the NFDR's log rule can settle. Each item cites its site in the product. | `tl_instruction.md` § Corrections owed while there; `security-report.md` lines 10, 12; `deferred_decisions.md` § Errors the app's adapters drop without a log line; the sites each item names | 027f6076 |

## Considered, not moved

| Seed, station or document | Why it stays | Source |
|---|---|---|
| `ka-desk · shukuba · 2026-12-08_look-and-read` | Not reached, and reachable where it stands (shape 6): everything its bar requires — the server connection, the view, motion, reopening, the timing proof, `look-and-read.spec.ts` — is the station's own work, and nothing on it waits on a later station. Its next change is owed. No owner's-act row yet: the sign-off needs a build that opens a real project through the real server, and no unit has landed the server connection. No re-aim has been made by any refine. | `products/ka-desk/docs/SDD.md` § 6 S-1 *Reached when*; `crates/ka-desk-app/src/adapters/` holds no `journey_server` (`ls`); the station's `## Sign-off` reads "None yet." |
| `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live` | Its one station is unticked and open; nothing upstream moved under its S-1 source in a way that changes the bar. | Upstream above |
| SDD § 6 `switch-and-continue` ("Add an instance…" on the project list, several instances) | Handed on by the spec and the deferred decisions; the SDD carries it as a later slice and no seed yet does. The docs cut the Principal PM's `nemawashi-refine` names at this seed's retire covers SDD slices no candidate carries, so it is not recommended separately here. | `products/ka-desk/docs/SDD.md` line 330; `ls system/projects/ka-desk/journey/nemawashi/unpicked/` (three seeds, none for it) |
| `products/ka-desk/.behave/features/` | The merge added 11 Behave feature files and a steps file there; the card's `Test command:` runs `cargo test`, `clippy` and `vitest run` and no `behave` run, so these run outside the card's gate (the close ran them, 53 passed). A `re-run the card` row is owed. | `git diff --name-only --diff-filter=A 032d21e9^1 032d21e9 -- products/ka-desk` → 11 files under `.behave/features/`; `system/projects/ka-desk/project.md` `Test command:` |
| the untracked folder of the same key at the change units' root (outside `trail/`) | It holds only the `halt_report.md` of the unit's first, failed worktree creation (2026-12-08: the card's `Setup command:` named its folder from the instance root). The card's `Setup command:` now reads `pnpm --dir web install --frozen-lockfile`, and the unit sealed. It is untracked and not an open unit; a review does not delete files, so it stays, and is named here so a cold reader is not misled. | `git status --short`; the halt report's *Finding*; `system/projects/ka-desk/project.md` `Setup command:` |
| change-local flow findings (14) | Each is about this unit's own artifacts and ends with it; none names work that has no owner. The two design coverage gaps and the plan's CP-42/CP-44 gap are tests that later units on the same station may add; they are not route work. | the five `flow_findings/*.md` above |
| `ka-desk · nemawashi · 2026-11-25_install-ka-desk-from-a-disk-image` | Its CI station already names `look-and-read.spec.ts`; the block the CI seed described is lifted, and no line of this seed states it. | `ka-desk · nemawashi · 2026-11-25_install-ka-desk-from-a-disk-image` (line 15) |
| `ka-desk · nemawashi · 2026-12-08_pick-a-seed-and-see-the-result` | Rests on this seed's app; nothing the unit found touches it. | its *Relation* section |

## Absent

- The closing commit's `Deferred:` lines: none in 875542cd.
- `change_design.md` § Records this change makes false is not the source: the design reads
  `Needs a plan: yes`, so the plan's § Corrections owed while there was read.
- The halt report: a sealed unit produces none in its trail folder (the untracked one is Considered row 5).
