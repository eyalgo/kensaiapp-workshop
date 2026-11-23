# 宿場 Shukuba refine — `2026-11-23_webkit-leg`

*Unit `2026-11-23_webkit-leg`, sealed Tobiishi, reviewed 2026-11-23. Key named by the caller.
Station `2026-11-23_webkit-leg` (root). Seed `2026-11-17_run-the-suite-in-four-browsers-offline`.*

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | the owner's act | owner | none — walk that station yourself: in `products/tracker18`, with the network on, run `uv run playwright install webkit` once, then resume with `<CORE>/launchers/build-idea/launcher.sh tracker18` | — | Considered row 1 |
| 2 | sweep the product's companions | owner | `<CORE>/launchers/product-docs/launcher.sh tracker18` | — | the companion item raised (Moves row 3) |
| 3 | cut a seed | Principal PM | none — answered by `nemawashi-refine` after the seed's retire | — | recommendation 1 |

## Read

| Artifact | Where | What it said, in a line |
|---|---|---|
| flow findings | `flow_findings/development-specs.md` | 0 blocking, 0 skill-general, 5 change-local (commit shape prescribed, roles' verdicts prescribed, CP-767 unchecked, a Verified Claims row that is a reading, `git diff main` anchored to the tip); each ends with the unit |
| flow findings | `flow_findings/development-design.md` | 0 blocking, 1 skill-general (kaizen `design-fake-contract-check`, not the route's), 3 change-local; the fake-contract one is the deferred contract suite below, the `evaluate` edge and the fresh-leg note end with the unit |
| flow findings | `flow_findings/development-plan.md` | 1 blocking, change-local: ordering edges G → K and K → L held by numbering, not by `Dependencies:`; the tasks landed in order (commits `9f779347` task 7 before `b625e06b` task 9 before `582ca1e1` task 10), so it ends with the unit. 2 non-blocking: unlogged added tests (end with the unit), and the ADR-0009 correction handed on with no owner (see corrections owed) |
| flow findings | `flow_findings/development-content.md` | 0 blocking, 2 change-local: "administrator rights" against the carried positional-words row, and no standard for the end-to-end run's terminal lines, raised for the second change running; both now a companion item (Moves row 3) |
| flow findings | `flow_findings/development-implementation.md` | 0 blocking, 5 change-local, all about the closing commit's evidence; none names work with no owner |
| code-integrity report | `code-integrity-report.md` | `Integrity: pass`, `owners-mac — no CI`; one bug fixed (the QC-76 walk missed `from playwright import __main__`, red `e9d5692b`, green `5526335c`); not verified: the WebKit leg against a real build; the packet departure on unchecked stand-ins handed on to `deferred_decisions.md` |
| security report | `security-report.md` | `Security: clean`; § Left for the PM: none; both `uv audit` runs and three scanners found nothing |
| developer's closing commit | `6384f9c2` | `Suite: red`, one failing case `test_smoke.py::test_the_first_page_opens[webkit]`, deferred to task 11 |
| deferred decisions | `deferred_decisions.md` | (1) the README's account of the WebKit leg, FDR R-138 to R-140 and R-205 to R-207, owner none — R-138 to R-140 were on `setup-text` already, R-205 to R-207 now are (Moves row 1); (2) no contract suite for the Playwright stand-ins, owner architect — no seed or station carries it; recommendation 1 |
| the closing commit's `Deferred:` lines | `6384f9c2` | one: `Deferred: task 11 — the end-to-end run shows three PASSED smoke lines only with the WebKit build installed …`. Read as (c): the fix is the owner's setup step, neither a document nor a spec is wrong, and the open station's bar 6 already asks for it. Measured: `ls ~/Library/Caches/ms-playwright \| grep -c -i webkit` prints `0` |
| corrections owed | `tl_instruction.md` § Corrections owed while there (`change_design.md` reads `**Needs a plan:** yes`) | one *Owed outside this change's reach* line, ADR-0009's Consequences bullet: the record already says it — the developer edited it on the branch (`a4e6a253`), and `docs/adr/0009-…md:156` now reads "The harness now meets this record."; no companion item |
| work handed on | `change_spec.md` § Out of Scope | setup text → `setup-text` (now with R-205 to R-207); carried files and network-off run → `carried-e2e-through-browsers` and `network-off-run`, already on the route; `fetch_drivers.py`, gate environments' WebKit build, WebKit behaviour readings, Playwright's other browsers: fences, nothing owed; the docstrings outside `tests/e2e/` that list Safari: `test_selenium_imports.py` fixed by the unit, `tests/architecture/test_image_definitions.py:4` still says "Chrome, Firefox and Safari", handed to nobody — now on `setup-text` (Moves row 1) |

## Upstream

No chain in flight: `system/logs/chain-tracker18-state.json` has `ended: settled`, `pending: null`.
Seed first committed 2026-11-17T22:31:39+01:00. Under `products/tracker18/docs/` since then, the
2026-11-23 folds of the WebKit ruling landed before the unit opened: PRD v5 (`b1863a67`), SRS v5
(`5dcaa3d3`), SDD v8 (`2c538bc6`), FDR v6 (`d9dccf7d`), ADR-0009 and NFDR v26 (`789f884f`); the one
later commit is the unit's own ADR-0009 bullet (`a4e6a253`). Live `*_open_issues.md` before this run:
none (`ls products/tracker18/docs/*open_issues*` matched nothing). This run opened
`products/tracker18/docs/CONTENT_open_issues.md`.

## Held

None. The walk state `system/logs/chain-walk-tracker18-state.json` shows `pending: refine` on this
key, which is this run; no change unit is open at `journey/tobiishi/`'s root.

## Moves

| Move | On | Why | Source | Commit |
|---|---|---|---|---|
| modify a seed | `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline` (line 57) | `setup-text` named R-139 and R-140 for the WebKit step but not R-205 to R-207, which the unit handed on with no owner; and one docstring still lists Safari among the legs with nobody owed its fix. Divergence logged (line 33) | `deferred_decisions.md` entry 1; README measured: `grep -c -i 'webkit\|playwright' products/tracker18/README.md` prints `0`; `products/tracker18/docs/fdr.md:159-167`; `products/tracker18/tests/architecture/test_image_definitions.py:4`; `products/tracker18/docs/SRS.md:5` (NFR-11 at v5) | `c8ea6cad` |
| modify a station | `tracker18 · shukuba · 2026-11-22_carried-e2e-through-browsers` (parked) | its guardrail still allowed a WebKit skip "on a machine it does not run on", and bars 3 and 4 waited on a leg id the folds have now fixed; the folded QC-82 drops no leg for its machine and the leg's id is `webkit`. A pointer to the same leg, not a re-aim | `products/tracker18/docs/nfdr.md:562-568`; `products/tracker18/tests/e2e/legs.py:78` | `c8ea6cad` |
| raise a companion item | `products/tracker18/docs/CONTENT_open_issues.md` § 3.1 | the language's scope leaves out a check script's output, yet the end-to-end run's release lines and leg-failure messages are read by the person running it, and two changes have written them with no rule; the "rights" question rides with it | `products/tracker18/docs/CONTENT.md:26-28`; `products/tracker18/tests/e2e/failures.py:123`; `flow_findings/development-content.md` findings 1 and 2 | `bb09669e` |

## Considered, not moved

| Seed, station or document | Why it stays | Source |
|---|---|---|
| `tracker18 · shukuba · 2026-11-23_webkit-leg` (open) | Not reached, so no close is owed yet. Bars 1 to 5 hold on `main`, but bar 6 (the smoke test PASSED under `webkit`) and bar 7 (the card's Test command exits 0) need the WebKit build, which only the owner installs (its guardrail: "The setup step is a command the owner runs"). No change is left to build. Once the build is installed and both runs pass, the close is the Scrum Master's. Re-aims since the owner was last asked: none by a refine (the station was added on 2026-11-23 and not changed since), so the owner's-act row stands on the owner-only step, not on a re-aim count | `ls ~/Library/Caches/ms-playwright \| grep -c -i webkit` → `0`; `code-integrity-report.md` § Test evidence: e2e "2 passed, 1 error … `WebKitNotInstalled`", full card exited 1; `grep -rn safaridriver products/tracker18/tests/e2e` → nothing; `grep -n -i playwright products/tracker18/pyproject.toml` → `17: "playwright==1.65.2",` |
| `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`, next unticked after `webkit-leg` | `carried-e2e-through-browsers` can be met where it stands once `webkit-leg` closes: its bars need the four carried files and seam methods (its own work), the `webkit` leg (lands now), and both images (built by `browser-images`); nothing it requires is a later station's | `tracker18 · shukuba · 2026-11-22_carried-e2e-through-browsers` bars 1-5; `products/tracker18/docs/nfdr.md:562-568` |
| the plan's blocking ordering finding | Change-local; the tasks landed in the design's order, so nothing on `main` is out of order | `git log` of the unit: `9f779347` (task 7) before `b625e06b` (task 9) before `582ca1e1` (task 10) |
| the design's `evaluate` edge, CP-767's missing case | A form that could fail, with no measured failure and no site of a wrong behaviour; no carrier | `flow_findings/development-design.md`, `development-specs.md` |
| re-run the card | Not owed: the unit's new test files, `tests/unit/test_e2e_webkit.py` and `tests/integration/test_e2e_webkit_absent.py`, sit under `products/tracker18/tests/`, which the card's `pytest products/tracker18/tests/` covers | `git diff --name-only --diff-filter=A c451c679^1 c451c679 -- products/tracker18` ; `system/projects/tracker18/project.md` **Test command:** |
| seeds in `unpicked/` | None reads the WebKit ruling's documents in a way this unit changed; their bars are about the surface, not the harness | the five files in `journey/nemawashi/unpicked/` |

## Absent

None. Every row of the unit's shape was on disk; `deferred_decisions.md` was present.
