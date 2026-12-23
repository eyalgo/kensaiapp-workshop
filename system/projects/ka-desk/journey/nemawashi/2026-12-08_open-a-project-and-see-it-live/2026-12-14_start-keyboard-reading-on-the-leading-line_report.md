# 宿場 Shukuba refine — `ka-desk · tobiishi · 2026-12-14_start-keyboard-reading-on-the-leading-line`

*Halted unit reviewed 2026-12-23. The caller supplied the unit key; the PM context names the same open unit, and the walk's state file ended `halted` on it. Station `ka-desk · shukuba · 2026-12-08_look-and-read` (root). Seed `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live` (root). Starting commit: 73c485fc1cd2b0d3e466b905e2390cc4c1a1a8c4. Unit commits: `git log main..2026-12-14_start-keyboard-reading-on-the-leading-line`, tip e6d5269b.*

The unit is kept and continued. Its keyboard work is finished on its branch. It stopped because the whole suite was red on one check, the Rust import-cycle check of QC-47, and starting the walk again now would stop at the same place. Rows 1 to 3 below are the way back, in order.

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | sweep the product's companions | owner | `<CORE>/launchers/product-docs/launcher.sh ka-desk` | — | Moves row 2; `products/ka-desk/docs/architecture_open_issues.md` §§ 3.1–3.2 |
| 2 | the owner's act | owner | none — have the project card on `main` and the unit's branch repaired as the three steps under this table say, then resume with `<CORE>/launchers/build-idea/launcher.sh ka-desk` | 1 | Considered row 1 |
| 3 | walk the next change | owner | `<CORE>/launchers/walk/launcher.sh ka-desk` | 2 | Considered row 1; Moves row 2 |
| 4 | the owner's act | owner | none — walk that station yourself, then resume with `<CORE>/launchers/build-idea/launcher.sh ka-desk` | 3 | Considered row 2 |
| 5 | route across projects | Principal PM | none — a `principal-pm:` session, on that recommendation | — | recommendation 1 |
| 6 | cut a seed | Principal PM | none — answered by `nemawashi-refine` after the seed's retire, which writes new product work onto the product's documents for `seeds-from-product-docs` to cut, and cuts work no document should state through `seeds-from-idea` | — | recommendation 2 |
| 7 | drop a seed | Principal PM | none — decided by `nemawashi-refine` after the seed's retire, which runs the drop itself | — | recommendation 3 |

**Row 2 is not the kind's usual use.** `the owner's act` normally names a station only the owner walks. No kind in the table names a repair on a halted unit's branch, and without a row here `build-idea` would start the walk straight after the sweep and halt again. The row makes it wait. Its three steps:

1. **The card on `main`** (`system/projects/ka-desk/project.md` lines 12–13). Add the pinned install to `Setup command:` and `Dependencies command:`, `cargo install crawk --version 0.7.1 --locked`, ahead of what each line holds. No launcher writes these two lines, because `product-card` does not; earlier edits to them were the owner's own commits (ddc65372, 9bfdbfdb, d98fe73d, 2f3f5967). The same install is needed once on the machine where step 3's tests are run.
2. **Where the shared types go.** An `architect:` session, in the unit's worktree, decides how the loop between `ports` and `domain` is broken, following row 1's answer on ADR-0008, and amends the unit's `change_design.md`.
3. **The unit's branch.** A `developer:` session, in the same worktree, brings `main` in, taking `main`'s two card lines over the branch's `cargo-modules` ones; changes both `tests/architecture.rs` files to run `crawk -p <crate root> check -c <config file>`; adds a `crawk.toml` to each crate; breaks the loops; and commits as `fix: 2026-12-14_start-keyboard-reading-on-the-leading-line — close-suite-red`. It is done when `cargo test -p ka-desk-core --test architecture` and `cargo test -p ka-desk-app --test architecture` both exit 0 from `products/ka-desk`.

**What row 3 then does.** The walk sweeps the documents, finds every step up to the security review already on disk, and goes in at the close: the whole suite, then the scenarios, then the audits and the seal. It starts no developer for a red close, which is why row 2 comes first.

Row 4 is the real-Mac sign-off. It is written after row 3 as the last part of the station, not as leave to skip the changes the station still owes; the refine after row 3's unit names what is next.

## Read

Filenames without a folder belong to the unit, read off its branch.

| Artifact | Where | What it said, in a line |
|---|---|---|
| flow findings | absent — the walk halted at the close, before the audits that write them | None read. |
| code-integrity report | `code-integrity-report.md` | `Integrity: pass`. It confirms both deferrals are real, adds tests and two wait fixes, finds no production defect and asks for no split. |
| security report | `security-report.md` | `Security: reported`; no owner's question. Three left lines, each accounted for below. Commit read: 73c485fc1cd2b0d3e466b905e2390cc4c1a1a8c4, judged on 2026-12-22 (its committer date in UTC). The register command exited 0 and listed no acceptance record. The report is on the branch only, so it is absent at that commit and its lines match no entry. |
| security left line 11 | `system/projects/ka-desk/journey/tobiishi/2026-12-14_start-keyboard-reading-on-the-leading-line/security-report.md` line 11 | Uncovered. Both audits ran and exited 0; the shared bookkeeping tool could not read either output. Recommendation 1. |
| security left line 12 | the same report, line 12 | Uncovered. It asks the NFDR to state a window. QC-23 names none on purpose, and RN-30 records why. Considered row 5. |
| security left line 13 | the same report, line 13 | Uncovered. The audit commands do not read the exception record. Recommendation 2. |
| developer's closing commit | 0e30f8d9 | Tasks 1–4, 6, 7 and 9–11 landed; tasks 5 and 8, the two Rust architecture proofs, are deferred. |
| deferred decisions | `deferred_decisions.md` | One entry, owner none: focus on a waiting item and on a resting next move. Neither form occurs in the product. Considered row 4. |
| the closing commit's `Deferred:` lines | 0e30f8d9 | Two lines, task 5 and task 8, both on `products/ka-desk/docs/nfdr.md` § QC-47: the required command rejects a type and its own methods as a loop. Both routed to (a), companion item § 3.1 (Moves row 2). |
| corrections owed | absent — `change_design.md` reads Needs a plan: yes, and `tl_instruction.md` holds no Corrections owed while there section | The plan's review notes say none is owed. |
| work handed on | `change_spec.md` § Out of Scope | Reflow, offline typefaces, scene and availability transitions, logging, the motion assembly and the sign-off are already on the station. Waiting and resting forms do not occur (Considered row 4). |

**Why the close was red.** The close's log records `error: no such command: modules`: the tool was not installed where the suite ran. The close takes its install line from the card on `main`, which installs no cycle tool, so the branch's own card edit had no effect. The rejection the two `Deferred:` lines describe is a second fault, which the shared core has since answered by replacing the tool.

## Upstream

`git log --since=2026-12-08T15:55:34+01:00 --name-status -- products/ka-desk/docs/`, from the seed's first commit. Since the last refine (2026-12-14), one live document moved: `CONTENT.md` now states the wording of live item updates and their ages (494a4fc1), which closed the content companion that refine opened. Nothing on the route follows from it. The documents that moved before then were answered in the last refine's report.

One source outside the product moved. The Rust guide QC-47 traces to now requires `crawk` in place of `cargo-modules` (`<CORE>/doctrine/engineering/languages/rust/testing.md` § *The cycle rule (layer 6)*).

No live `*_open_issues.md` existed at the start. This run opens one, `products/ka-desk/docs/architecture_open_issues.md`.

## Held

None. The document chain's state reads `ended: settled` and `pending: null` (`system/logs/chain-ka-desk-state.json`). The unit under review is the only open one, and it holds neither its own station nor its seed.

## Moves

| Move | On | Why | Source | Commit |
|---|---|---|---|---|
| modify a station | `ka-desk · shukuba · 2026-12-08_look-and-read` | Its notes named `cargo-modules` and three loops, and both facts are out of date. The new note states the tool, where the card has to install it, the loops still standing, and that this unit is continued. The reached-when is unchanged. | `<CORE>/doctrine/engineering/languages/rust/testing.md` § *The cycle rule (layer 6)*; `system/projects/ka-desk/project.md:12-13`; `products/ka-desk/crates/ka-desk-core/src/ports/journey.rs:6`; `ports/settings.rs:6`; `domain/project.rs:11`; `domain/view.rs:8`; `domain/command.rs:7` | e3db0d24 |
| raise companion items | `products/ka-desk/docs/architecture_open_issues.md` §§ 3.1–3.2, opened from `architecture_open_issues_template.md` | QC-47 and three entries beside it name the replaced tool. ADR-0008 gives as a reason that `domain` and `ports` import each other, which the cycle rule forbids. | `products/ka-desk/docs/nfdr.md:138-155,634,735,1030-1047`; `products/ka-desk/docs/adr/0008-split-the-code-into-two-rust-crates-and-one-web-package.md:42`; `<CORE>/doctrine/engineering/arch_defaults.md` § *The four layers* | 57f06752 |

## Considered, not moved

| Seed, station or document | Why it stays | Source |
|---|---|---|
| `ka-desk · tobiishi · 2026-12-14_start-keyboard-reading-on-the-leading-line` | Not dropped. Its subject still holds, the documents it serves still ask for it, and what it builds occurs in the product: a first reading line takes focus. It was not halted for holding several changes. The halt needs a repair. A separate unit for the repair is not possible either: one unit may be open at a time, and the loops run through files this branch has already moved. | the walk's state, `stopped at close: close-suite-red`; `products/ka-desk/web/src/view/project-view.ts:208-209` on the branch; 0e30f8d9; `git log main..2026-12-14_start-keyboard-reading-on-the-leading-line` |
| `ka-desk · shukuba · 2026-12-08_look-and-read` | Not reached: its Sign-off reads None yet and its remaining work is its own. Not parked: it can be walked where it stands. Its bar has been re-aimed once, on 2026-12-10, and not in this run, so the question whether the station is done is not owed yet. | the station's Sign-off; `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`, its 2026-12-10 divergence line |
| `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live` and the three candidates in `unpicked/` | No line in them states the replaced tool or the old loops, and no order between them changes. | `grep -rn "cargo-modules" system/projects/ka-desk/journey/nemawashi/` finds earlier refine records only |
| waiting items and resting next moves | The forms do not occur: the part draws fixed lines for what cannot be shown. No carrier is added for a form with no site. | `products/ka-desk/crates/ka-desk-core/src/domain/project_screen.rs:208`; `deferred_decisions.md` |
| `products/ka-desk/docs/nfdr.md` QC-23 — the default window | No item: the document names no window of its own on purpose, and RN-30 records the ruling. | `products/ka-desk/docs/nfdr.md:308-315,1015-1029` |
| the owner's remarks after trying the app | They come after this unit seals, as the owner prefers. None of them concerns the halted check. The station note says each is read against S-1's approved look and `DESIGN.md` before a unit takes it; this run has not made that reading. | `system/projects/ka-desk/docs/feedbacks/after Mark every change of state live/feedback.md` at the starting commit; Moves row 1 |
| the project card's test gate | A halted unit landed nothing on `main`, so this run owes no re-run row. The last refine's row still stands undone: the card's `Test command:` runs nothing over `products/ka-desk/.behave/features/`. The close runs those scenarios separately. | `system/projects/ka-desk/project.md`; this seed's `2026-12-10_mark-every-change-of-state-live_report.md`, Next moves row 4 |
| `products/ka-desk/docs/threats.md` | The threats file states its trust boundaries and its threat classes, so no item asking for them is owed. A part holding `None.` is the product's decision. | `products/ka-desk/docs/threats.md:7-7` names a trust boundary; `products/ka-desk/docs/threats.md:20-20` names a threat class |

## Absent

- Flow findings — the walk halted before the step that writes them.
- `halt_report.md` — not in the unit's folder on the branch or on `main`, nor at the instance root. The halt was read from the walk's state file and the close's log.
- A `## Corrections owed while there` section in `tl_instruction.md`.
- `crawk` was not run by this review; the import lines were read instead. The shared core's own trial ran `crawk` 0.7.1 on this unit's branch at e6d5269b, and both crates failed: 51 `CYCLE` rows for `ka-desk-core` and 4 for `ka-desk-app`. It named three pairs: `domain/view.rs` with `domain/command.rs`, `adapters/help.rs` with `adapters/help/recorded.rs`, and `adapters/journey_server/fakes.rs` (line 14) with `fakes/mcp.rs` (line 8). The third is in neither the station note nor the companion. The two pairs in the app account for its 4 rows. The core's 51 rows are more than one pair gives, and this review read the rest as the loop between `ports` and `domain`; the check's own output decides the full list.
