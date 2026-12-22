# 宿場 Shukuba refine — `2026-11-24_chrome-steps-wait-for-their-page`

*Unit `2026-11-24_chrome-steps-wait-for-their-page`, sealed Tobiishi, reviewed 2026-12-22. Key named by the caller.
Station `2026-11-22_carried-e2e-through-browsers` (root). Seed `2026-11-17_run-the-suite-in-four-browsers-offline`.*

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | sweep the product's companions | owner | `<CORE>/launchers/product-docs/launcher.sh tracker18` | — | Moves row 3, the companion item raised |
| 2 | close the reached station | Scrum Master | `<CORE>/launchers/skill/launcher.sh shukuba-retire tracker18 2026-11-22_carried-e2e-through-browsers` | — | Considered row 1 |
| 3 | walk the next change | owner | `<CORE>/launchers/walk/launcher.sh tracker18` | 1, 2 | Moves row 1; Considered row 2 |
| 4 | cut a seed | Principal PM | none — answered by `nemawashi-refine` after the seed's retire, which writes new product work onto the product's documents for `seeds-from-product-docs` to cut, and cuts work no document should state through `seeds-from-idea` | — | recommendation 1 |
| 5 | cut a seed | Principal PM | none — answered by `nemawashi-refine` after the seed's retire, which writes new product work onto the product's documents for `seeds-from-product-docs` to cut, and cuts work no document should state through `seeds-from-idea` | — | recommendation 2 |

## Read

| Artifact | Where | What it said, in a line |
|---|---|---|
| flow findings | `tracker18 · tobiishi · 2026-11-24_chrome-steps-wait-for-their-page`, `flow_findings/` (four steps: specs, design, plan, implementation) | 0 blocking, 0 skill-general. 14 change-local, all about the unit's own records (proof sizing, a design build-sequence mismatch, a missing reason on the owed correction, an unsupported "fault is at the base" claim in `load_wait_evidence.md`, the hand-run lane under the skill's version). They end with the unit. The implementation audit's last line hands the false QC-90 sentence to this review (Moves row 3) |
| code-integrity report | the unit's `code-integrity-report.md` | `Integrity: pass`, `owners-mac — no CI`. No bug found and nothing moved; six cases added in `tests/unit/test_e2e_pages.py`. It names the QC-90 correction as owed outside the change's reach (Moves row 3). Surfaced no candidate seed |
| security report | the unit's `security-report.md` | `Security: reported`. Dependency audits (`uv audit --locked`, twice) found nothing; Semgrep CE and gitleaks found nothing. § Left for the PM, three lines, none accepted at the commit read. `system/projects/tracker18/journey/tobiishi/trail/2026-11-24_chrome-steps-wait-for-their-page/security-report.md` line 15 (osv-scanner did not run, denied by the approval check) — Security seed recommended: recommendation 2. `system/projects/tracker18/journey/tobiishi/trail/2026-11-24_chrome-steps-wait-for-their-page/security-report.md` line 16 is carried by this report's `## Absent` line for `products/tracker18/docs/threats.md`. `system/projects/tracker18/journey/tobiishi/trail/2026-11-24_chrome-steps-wait-for-their-page/security-report.md` line 17 (Semgrep partly parsed `images/chrome/Dockerfile` and `images/firefox/Dockerfile`) — Security seed recommended: recommendation 2. Commit read: 88c6e266418e72265aafa66eef187850abed5634. Judged on: 2026-12-22 — the committer date of the commit read, in UTC. |
| developer's closing commit | `33f344e7` | `Suite: green`. Divergences: the named-state case runs for three states per adapter; a boolean time origin reads as no reading; Task 1 names the branch from the traceback, not the log. The card's whole command ran twice: the first exited 1 on a Chrome `WaitedPastBound` from a plain page open ("Timed out receiving message from renderer"), the second exited 0 (Moves row 1). It names the QC-90 correction owed outside its reach |
| deferred decisions | the unit's `deferred_decisions.md` | one entry: QC-90's stand-ins (`FakeElement`, `FakeDriver`; `FakeLocator` to `FakeEntryPoint`) and its class walk, a record gap handed on by `development-specs`, owner none, open. Given an owner: recommendation 1 |
| the closing commit's `Deferred:` lines | `33f344e7` | absent — the commit carries no line beginning `Deferred:`, and the integrity report says the same |
| corrections owed | the unit's `tl_instruction.md` § Corrections owed while there (`change_design.md` reads `**Needs a plan:** yes`) | three docstring corrections rode Tasks 2 and 3. Owed outside this change's reach: `products/tracker18/docs/nfdr.md` QC-90 *verified by*, "As read on 2026-11-24 the walk allows neither unit-test module" — the record still says it (`products/tracker18/docs/nfdr.md:321-322`), so it became the companion item (Moves row 3) |
| work handed on | the unit's `change_spec.md` § Out of Scope | the page-requests test and network-off run → `network-off-run` (`tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline` (line 59)); the README → `setup-text` (line 60); new-surface tests → the seeds that build it. The stand-ins and QC-90's class walk → recommendation 1. How `open`, `go` and `reload` wait stays as at the base (CP-864) — a fence, but the measured open timeout is carried by Moves row 1. WebKit's start press, the pins and the images, and the design's own choices are fences |

## Upstream

Seed first committed 2026-11-17T22:31:39+01:00. `git log --since=2026-11-17T22:31:39+01:00 --format='%h %cs %s' -- products/tracker18/docs/`
ends, newest first, at `6ddcd43c` (2026-11-24 19:01, NFDR version 29: QC-82's start-press words and
the new QC-90 folded, companion removed), `7259291c` (2026-11-24 18:48, CONTENT version 6) and
`b15d24d7` (NFDR version 28). All three come before this unit opened (`167b36b6`, 2026-11-24 22:55),
so nothing moved under the unit. The unpicked seeds name none of QC-64, QC-82 or QC-90 (`grep` over
`journey/nemawashi/unpicked/*.md` printed nothing). Live `*_open_issues.md` before this run: none
(`ls products/tracker18/docs/*open_issues*` matched nothing). This run opened one (Moves row 3).

## Held

None. `system/logs/chain-tracker18-state.json` reads `ended: settled`, `pending: null`, so no
document chain is in flight. `journey/tobiishi/` holds only `drop` and `trail`, so no unit is open.

## Moves

| Move | On | Why | Source | Commit |
|---|---|---|---|---|
| modify a seed | `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline` | A measured Chrome failure in the card's gate has no carrier: a plain page open timed out (`WaitedPastBound` after 15 s, "Timed out receiving message from renderer"), the unit left page opens as they were (CP-864), and every later station here seals through that command. A station `chrome-page-opens-under-load` is added after `carried-e2e-through-browsers` with its divergence line | the unit's `load_wait_evidence.md` § *The card's `Test command:`* (lines 336-348: first run exit 1, `1 failed, 49 passed`); `33f344e7` Developer Review Notes; the unit's `change_spec.md` § Out of Scope | `5c4d52a9` |
| modify a station | `tracker18 · shukuba · 2026-11-22_carried-e2e-through-browsers` | Its *What it is* still says the carried tests are not steady in Chrome and hands the fix to the next unit; that unit sealed and its three runs passed. A dated amendment says so and points the open timeout at the new station. The bars are unchanged, so this is no re-aim | `88c6e266`; the unit's `load_wait_evidence.md` § *The result — three runs* (lines 307-318) | `5c4d52a9` |
| raise a companion item | `products/tracker18/docs/architecture_open_issues.md` § 3.1, opened from `architecture_open_issues_template.md`, on `nfdr.md` QC-90 | The plan's owed correction: QC-90 says the import walk allows neither unit-test module, and the walk now allows both | `products/tracker18/docs/nfdr.md:321-322`; `products/tracker18/tests/architecture/test_selenium_imports.py:5-10`; the unit's `tl_instruction.md` § Corrections owed while there (last bullet) | `25930ffb` |

## Considered, not moved

| Seed, station or document | Why it stays | Source |
|---|---|---|
| `tracker18 · shukuba · 2026-11-22_carried-e2e-through-browsers` | Its reached-when holds, so its close is owed to the Scrum Master (Next moves row 2), not made here. Bar 1: the name diff prints only `test_an_address_with_no_project_shows_the_not_found_page`, which CP-805 lists as not applying (FDR R-152, R-172, R-175). Bar 2: the grep prints nothing. Bar 3: 50 collected, 16 each `[chrome]`, `[firefox]`, `[webkit]`, `test_start_command.py`'s test once with no id. Bar 4: three runs one after another, each exit 0, `50 passed`, three release lines, no `SKIPPED`/`XFAIL`/`XPASS`. Bar 5: the card's command exited 0 and the close passed on that tree. The product under `products/tracker18` has not changed since | bars 1-3 run on `88c6e266` in this review (`diff … ; echo $?` → the one line, 1; `grep -ln …` → nothing; `pytest --collect-only -q` → `50 tests collected`); bar 4: the unit's `load_wait_evidence.md` lines 307-318; bar 5: the same file lines 345-348 and `close_verdict.md` ("whole suite green at e709abb"); `git diff --stat e709abbf 88c6e266 -- products/tracker18` → empty |
| `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`, its new `chrome-page-opens-under-load` line (shape 6) | Can be met where it stands: the card's **Test command** is defined in the project card and runs today; both images are built; QC-82's no-skip rule exists. Naming the cause and the three green runs are the station's own work | `system/projects/tracker18/project.md` (line 10); `products/tracker18/docs/nfdr.md` QC-82; the unit's `load_wait_evidence.md` lines 314-316 (all three legs launched) |
| `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`, the re-aim count for `carried-e2e-through-browsers` | No owner's-act row is owed. The refine of `tracker18 · tobiishi · 2026-11-23_webkit-start-press-and-date-field` (after its seal) put every earlier re-aim to the owner in its `the owner's act` row, and the owner resumed past it. This run made no re-aim of the station's bars | that report's `## Next moves` row 2; Moves row 2 above |
| the four candidate seeds in `unpicked/` | Nothing upstream moved under them and none cites a row this unit touched | `## Upstream` above |
| the review audit's finding that `load_wait_evidence.md` calls the open timeout "the base's own fault" with no kept evidence | A finding about the unit's own record. The timeout itself is carried by Moves row 1, which asks for the cause from evidence | `flow_findings/development-implementation.md` (line 9) |

## Absent

- `products/tracker18/docs/threats.md` — the product has no threats file, so nobody has looked at its trust boundaries and threat classes, and no item asking for them is owed.
- The closing commit's `Deferred:` lines — none in `33f344e7`.
- `system/logs/chain-change-tracker18-state.json` — no such file.
