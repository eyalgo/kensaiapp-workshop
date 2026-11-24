# 宿場 Shukuba refine — `2026-11-23_webkit-start-press-and-date-field`

*Unit `2026-11-23_webkit-start-press-and-date-field`, sealed Tobiishi, reviewed 2026-11-24 (again, after its seal; the earlier review of its halt stays in git). Key named by the caller.
Station `2026-11-22_carried-e2e-through-browsers` (root). Seed `2026-11-17_run-the-suite-in-four-browsers-offline`.*

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | sweep the product's companions | owner | `<CORE>/launchers/product-docs/launcher.sh tracker18` | — | Moves rows 2 and 3, the companion items raised |
| 2 | the owner's act | owner | none — is `tracker18 · shukuba · 2026-11-22_carried-e2e-through-browsers` done? Its end-to-end layer passed 50 of 50 in three of four runs on the merge, and two Chrome cases failed on the first step after their page helper in the fourth; this run made bar 4 ask for three passing runs in a row, so the station stays open unless you rule one passing run enough. Not done: resume with `<CORE>/launchers/build-idea/launcher.sh tracker18`, and the next change makes those steps wait | — | Moves row 1; Considered row 1 |

## Read

| Artifact | Where | What it said, in a line |
|---|---|---|
| flow findings | `tracker18 · tobiishi · 2026-11-23_webkit-start-press-and-date-field`, `flow_findings/` (five steps: specs, design, plan, content, implementation) | 0 blocking. 19 change-local, all about the unit's own records (unmapped edges, record lines, a stale closing note), ending with it. 1 skill-general (implementation: a red that fails at collection names no rule), not the route's. The content finding that the design's cause words were not updated points at the content step's *Findings for the Content Manager*, now companion items (Moves row 3) |
| code-integrity report | the unit's `code-integrity-report.md` | `Integrity: pass`, `owners-mac — no CI`. No code wrong; one bare-mock test rewritten with stand-ins, six cases added or strengthened; the card's command green at 4,155 passed, 2 skipped, and 50 e2e passed, each release line `1 launch`. Surfaced, not fixed: the stand-ins' home (deferred decisions, below), and one fresh-clone timing case red once at a load of 13 to 15 (Call 5, left to the PM: Considered row 3) |
| security report | the unit's `security-report.md` | `Security: clean`. § Left for the PM: none. Both QC-40 audits, osv-scanner, Semgrep and gitleaks found nothing |
| developer's closing commit | `d4e1ff34` | `Suite: green`. Divergences: `setCustomValidity('')` added to the shared fill script, which integrity Call 4 found loosens nothing; the semicolon in the in-page script, read as outside the JavaScript packet, which integrity let stand; a found-while-walking `-c maintenance.auto=false` in the fresh-clone test. It still carries lines of the superseded red close `92e69c30` (flow finding, change-local) |
| deferred decisions | the unit's `deferred_decisions.md` | one entry, the browser libraries' stand-ins in the unit tests (a packet departure, owner none, open). Given an owner: architecture companion item 3.1 (Moves row 2) |
| the closing commit's `Deferred:` lines | `d4e1ff34` | absent — the commit carries no line beginning `Deferred:`, and the integrity report says the same |
| corrections owed | the unit's `tl_instruction.md` § Corrections owed while there (`change_design.md` reads `**Needs a plan:** yes`) | `tests/conftest.py:34`'s count of walks rode Task 5. Owed outside this change's reach: none |
| work handed on | the unit's `change_spec.md` § Out of Scope | unchanged from this unit's earlier review: the page-requests test and network-off run → `network-off-run`, the README → `setup-text`, both on the seed (lines 56 and 57). QC-11's entry points → recommendation 1 of the refine of `tracker18 · tobiishi · 2026-11-23_carried-e2e-through-browsers`, not raised again. The `playwright` pin → the change that measures a later release, none exists (Considered row 6). ADR-0009's *Dependence* and *Binds* → the record that supersedes it, as NFDR QC-89 and § 9 state. The count on a leg that fails before any launch → settled by NFDR v28. The rest are fences |

## Upstream

Seed first committed 2026-11-17T22:31:39+01:00 (`5a23b85b`). `git log --since=2026-11-24T00:00 --
products/tracker18/docs/` lists nothing after NFDR version 28 (`b15d24d7`, 00:19), which this unit's
earlier review read and which lands before the unit's spec. Nothing moved under the unit. Live
`*_open_issues.md` before this run: none (`find products/tracker18/docs -name '*_open_issues.md'`
outside `trail/` printed nothing). This run opened two (Moves rows 2 and 3).

## Held

None. `system/logs/chain-tracker18-state.json` reads `ended: settled`, `pending: null`, so no
document chain is in flight. No unit is open under `journey/tobiishi/` (`ls` lists only `drop` and
`trail`).

## Moves

| Move | On | Why | Source | Commit |
|---|---|---|---|---|
| modify a station | `tracker18 · shukuba · 2026-11-22_carried-e2e-through-browsers` (*What it is*, bars 1 and 4, Amended) | What it said of the third unit (halted, still open) is false since its seal. One passing run did not show the carried tests pass in Chrome: two Chrome cases failed in one of four runs, so bar 4 now asks for three runs in a row and *What it is* names the cases. Bar 1's whole-line diff could never print nothing, because the carried signatures take tracker18's fixtures, so it compares names only; by name the one difference is the test CP-805 leaves out. Both are re-aims | a disposable clone at `c8a752db`: `pytest tests/e2e/ -v -rs`, `50 passed`, exit 0; the card's command, static checks and `pytest tests/` `4155 passed, 2 skipped`, then `pytest tests/e2e/` `2 failed, 48 passed`, `test_tasks.py:96` and `:129`, `NotOnPage` for `#task-title` and for a link holding 'Alpha', `[chrome]`, at a load average near 10; `pytest tests/e2e/` twice more, `50 passed` each; bar 1's command prints signature lines, and with `grep -ho '^def test_[A-Za-z0-9_]*'` prints only `test_an_address_with_no_project_shows_the_not_found_page`; `tracker18 · tobiishi · 2026-11-23_carried-e2e-through-browsers` `change_spec.md` CP-788, CP-805 | `9faafef5` |
| raise a companion item | `products/tracker18/docs/architecture_open_issues.md` § 3.1, on `nfdr.md` QC-64 | The deferred decision on the libraries' stand-ins has no owner, and it says the call is the records': QC-64 asks for a verified fake per contract, while QC-74 and QC-19 keep the libraries out of the unit tests and layer 2 starts no browser | the unit's `deferred_decisions.md`; `tests/unit/test_e2e_drivers.py` (`FakeDriver`, `FakeElement`), `tests/unit/test_e2e_webkit.py` (`FakePage`, `FakeLocator`); `products/tracker18/docs/nfdr.md` QC-64 row (line 958) | `fc409004` |
| raise a companion item | `products/tracker18/docs/CONTENT_open_issues.md` §§ 3.1 to 3.5, on `CONTENT.md` | The content step left five findings for the Content Manager, each a string the product now prints that CONTENT has no rule for or words differently, and nothing else carries them to that seat | the unit's `change_text.md` § Findings for the Content Manager; `products/tracker18/docs/CONTENT.md:325`; `tests/e2e/failures.py:152-154`, `:161-166`; `tests/e2e/releases.py:21` | `f46c0639` |

## Considered, not moved

| Seed, station or document | Why it stays | Source |
|---|---|---|
| `tracker18 · shukuba · 2026-11-22_carried-e2e-through-browsers` (open), close | Not reached, so no close is owed: bar 4 as amended needs three passing runs in a row, and the last two of this run's four passed after one that failed. Shape 6: what bar 4 now needs is the Chrome steps waiting for their page, the station's own work; bars 1 to 3 hold now (bar 3: 16 ids each for `[chrome]`, `[firefox]`, `[webkit]`, and `test_start_command.py`'s test once with no id); bar 5 is the card's command, which exists. Re-aims since the owner was last asked whether it is done (never, by any earlier report's `## Next moves`): the refine of `tracker18 · tobiishi · 2026-11-22_carried-e2e-through-browsers` (reviewed again), bars 2 to 4, and this run's bars 1 and 4. Two, so Next moves row 2 asks the owner and no walk row is written | Moves row 1's runs; `--collect-only -q` counts; `tracker18 · shukuba · 2026-11-22_carried-e2e-through-browsers` § Amended |
| `tracker18 · tobiishi · 2026-11-23_webkit-start-press-and-date-field`, drop | Never: the unit is sealed | `2a717935`, `c8a752db` |
| the fresh-clone timing case red once (integrity Call 5) | One red at a load of 13 to 15; it passed alone three times, in the integrity's second full run, and in this run's `pytest tests/` (4,155 passed). Its deadline is QC-48's, set by an earlier unit. One failure under extreme load is too thin to re-route on; a second would be | the unit's `code-integrity-report.md` § The finding, Call 5; this run's `pytest tests/` output |
| the station's guardrail | Three runs in a row is not a test run again: each is a whole run of the layer, and QC-82's no-rerun walk is about a test within a run | `tracker18 · shukuba · 2026-11-22_carried-e2e-through-browsers` § Guardrail |
| integrity Calls 2 and 3 (what counts as a miss) | Each keeps the design's reading, with no product document wrong | the unit's `code-integrity-report.md` § Calls made |
| the `playwright` pin move (Out of Scope) | No later release exists, and the pinned one delivered the press on 1 launch in every run here | NFDR § 9; this run's release lines |
| `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`, `network-off-run` and `setup-text`; the five seeds in `unpicked/` | Nothing this unit left, and nothing upstream, bears on their lines | the seed (lines 55 to 57); Upstream |
| re-run the card | Not owed: the merge added test files under `tests/unit/`, `tests/integration/` and `tests/architecture/`, and the card's `pytest products/tracker18/tests/` covers all three | `git diff --name-only --diff-filter=A c8a752db^1 c8a752db -- products/tracker18`; `project.md` `Test command:` |

## Absent

The closing commit's `Deferred:` lines (none written). The halt report (the unit sealed). Nothing
else.
