# 宿場 Shukuba refine — `2026-11-23_carried-e2e-through-browsers`

*Unit `2026-11-23_carried-e2e-through-browsers`, sealed Tobiishi, reviewed 2026-11-23. Key named by the caller.
Station `2026-11-22_carried-e2e-through-browsers` (root). Seed `2026-11-17_run-the-suite-in-four-browsers-offline`.*

## Next moves

| # | Move | Whose | Command | After | From |
|---|---|---|---|---|---|
| 1 | sweep the product's companions | owner | `<CORE>/launchers/product-docs/launcher.sh tracker18` | — | the companion items raised (Moves rows 3, 4 and 5) |
| 2 | walk the next change | owner | `<CORE>/launchers/walk/launcher.sh tracker18` | 1 | Moves row 1; Considered row 1; the `Deferred:` lines (Read), routed (a) |
| 3 | cut a seed | Principal PM | none — answered by `nemawashi-refine` after the seed's retire, which writes new product work onto the product's documents for `seeds-from-product-docs` to cut, and cuts work no document should state through `seeds-from-idea` | — | recommendation 1 |

## Read

| Artifact | Where | What it said, in a line |
|---|---|---|
| flow findings | `flow_findings/development-specs.md` | 0 blocking, 0 skill-general, 3 change-local (checker verdicts read, not run; the start-command claim run as `python3 -B` from a copy; "every machine" shown on one machine); each ends with the unit |
| flow findings | `flow_findings/development-design.md` | 0 blocking, 5 change-local (the adapters' bound and teardown edges untested; `webkit.py`'s request/response decisions with no layer-1 row; plan sequencing stated in the design; the same-element contract held by two lookups; CP-821's docstring half with no named check); forms that could fail, with no measured failure — they end with the unit |
| flow findings | `flow_findings/development-plan.md` | 0 blocking, 3 change-local (ordering held by task number; the new methods' reach unchecked; QC-86 citations left in hints); the tasks landed in order and the carried tests reach the methods in Chrome and Firefox, so each ends with the unit |
| flow findings | `flow_findings/development-content.md` | 0 blocking, 3 change-local: whole strings built from nested parts (disclosed, no fixed set can cover it), a string placed at the Developer's judgment, and "killed" in the stop message, open for the Content Manager. The last now rides CONTENT's companion item (Moves row 5) |
| flow findings | `flow_findings/development-implementation.md` | 0 blocking, 4 change-local, all about the closing commit's evidence; none names work with no owner |
| code-integrity report | `code-integrity-report.md` | `Integrity: pass`, `owners-mac — no CI`; no code bug; 1 test added (15 wait-message cases), 1 test rewritten, 1 docstring corrected (`test_unreadable_data.py`, NFR-5 → QC-36). Surfaced, not fixed: WebKit rejects a date field emptied with `fill` at Enter on Save (CP-803), and `test_tasks.py`'s docstrings name NFR-4 and NFR-5 for what QC-36 states. Both are now on the open station (Moves row 1). Call 1 leaves the PM to read whether task 13's deferral is real while the fault comes and goes: read as real, because two runs of this review found the date-field case still red (Considered row 1) |
| security report | `security-report.md` | `Security: clean`; § Left for the PM: none; both `uv audit` runs and three scanners found nothing |
| developer's closing commit | `4866e272` | `Suite: red`, 14 `[webkit]` cases failing, all in `test_first_project.py` (task 13) and `test_tasks.py` (task 14). Divergences: two integration file names for the basename clash, the harness clock's `reading` for QC-64's walk, no `__version__` in harness modules, an adapter error that is neither a timeout nor a missing element left to propagate |
| deferred decisions | `deferred_decisions.md` | (1) the not-found page's display controls, owner none: carried. The pause and theme seeds put each control "on every page but the unreadable-data page" (Considered row 3). (2) The surface's stylesheets, owner none: carried by `tracker18 · nemawashi · 2026-11-17_put-the-design-system-on-every-page`'s `pages-in-the-system` (Considered row 3). (3) The board's words for a task's place, owner none: now on `tracker18 · nemawashi · 2026-11-17_draw-the-board-as-slabs-on-the-stage`'s `board-markup` (Moves row 2). (4) QC-11's entry points naming the carried modules, owner none: no seed edits `domain/`, so recommendation 1 |
| the closing commit's `Deferred:` lines | `4866e272` | `Deferred: task 13 — WebKit 27.2 delivers every mouse press about 1,200 pixels off its target … — … adr/0009-… § Decision` → (a): ADR-0009 decides the leg on that build and says nothing of a build whose clicks miss; companion item § 3.1 (Moves row 3). `Deferred: task 14 — the same WebKit fault …` → (a), the same item. It is not in the dependent shape, so it is its own entry. Measured now: the fault was absent in both of this run's runs (Considered row 1), and it was present in three of the integrity review's five |
| corrections owed | `tl_instruction.md` § Corrections owed while there (`change_design.md` reads `**Needs a plan:** yes`) | four in-reach docstring lines rode Tasks 3, 8 and 9 (the closing commit's Review Notes: "closed"). Owed outside this change's reach: (1) ADR-0009 § Decision and SDD § 4 TS-1, "every test runs once in each". Both still say it (`docs/adr/0009-…md:37`, `docs/SDD.md:620-622`), and two tests run once with no browser id. Companion items: architecture § 3.2 (Moves row 3) and SDD § 5.1 (Moves row 4). (2) QC-11's entry points: the same work as deferred decision 4, recommendation 1 |
| work handed on | `change_spec.md` § Out of Scope | the page-requests test and network-off run → `network-off-run`; README and `test_image_definitions.py` docstring → `setup-text`; both already on the route. The stand-ins' contract suite → recommended by `tracker18 · tobiishi · 2026-11-23_webkit-leg`'s refine, recommendation 1. tracker17's other e2e files and the surface's tests → the slices that build them, fences. The not-found page check → `put-the-design-system-on-every-page`'s `states-and-conditions`. The four record gaps → as the deferred decisions row says |

## Upstream

No chain in flight: `system/logs/chain-tracker18-state.json` has `ended: settled`, `pending: null`.
Seed first committed 2026-11-17T22:31:39+01:00. Under `products/tracker18/docs/` since the last
refine (`tracker18 · tobiishi · 2026-11-23_webkit-leg`, whose report lists the earlier folds), `git log
--since=2026-11-23T00:00 -- products/tracker18/docs/` adds: CONTENT version 3 (`fb0fe6e3`, RN-17,
§ Scope unchanged pending the UXD) and UXD version 4 (`73ae9390`, UX-S12 *The end-to-end run's lines*,
a new state). ADR-0009, SDD v8, NFDR v26 and FDR v6 are unchanged since then. The UXD's move makes
CONTENT's § Scope stale by its own RN-17 (Moves row 5). Live `*_open_issues.md` before this run: none
(`ls products/tracker18/docs/*open_issues*` matched nothing). This run opened
`architecture_open_issues.md`, `SDD_open_issues.md` and `CONTENT_open_issues.md`.

## Held

None. `system/logs/chain-walk-tracker18-state.json` shows `pending: refine` on this key, which is
this run, and no change unit is open at `journey/tobiishi/`'s root.

## Moves

| Move | On | Why | Source | Commit |
|---|---|---|---|---|
| modify a station | `tracker18 · shukuba · 2026-11-22_carried-e2e-through-browsers` (root) | The unit left two (b) fixes inside deferred task 14 with no carrier, and the next unit on this station needs them for bar 4. The WebKit leg must fill a date field so the form stays submittable, and `test_tasks.py`'s docstrings must name QC-36. *What it is* now carries both, and the pointer fault's question. Bars unchanged, so not a re-aim | measured: `pytest tests/e2e/test_first_project.py tests/e2e/test_tasks.py -k webkit`, run twice in a disposable clone at `d407cc7f`, gave `1 failed, 13 passed` both times, the red case `test_browser_edit_controls_and_keyboard_focus[webkit]` waiting past its bound for a new page after Enter on Save; `code-integrity-report.md` § For the PM; `products/tracker18/tests/e2e/test_tasks.py:5`, `:94`, `:117`; `products/tracker18/tests/e2e/test_tasks.py:155` | `58f2738a` |
| modify a seed | `tracker18 · nemawashi · 2026-11-17_draw-the-board-as-slabs-on-the-stage` (line 32) | CONTENT names a task's place "number {position} on the board", and the product still says "on the task list". The unit handed this to the slice that builds the board, and `board-markup` did not carry it or the carried test that checks it. Divergence logged (line 18) | `deferred_decisions.md` entry 3; site `products/tracker18/web/pages.py:1215`; `products/tracker18/docs/CONTENT.md:175`; `products/tracker18/tests/e2e/test_tasks.py:105` | `58f2738a` |
| raise a companion item | `products/tracker18/docs/architecture_open_issues.md` § 3.1 and § 3.2 | § 3.1: ADR-0009 settles the WebKit leg on a build whose mouse presses miss their target on some runs, and states no answer. The harness may not branch on the leg, so the fix is the record's. § 3.2: the Decision's "every test runs once in each" is false for the two tests that open no page | closing commit `4866e272` `Deferred:` lines and Review Notes (screenX/screenY `-10000`, press at (60, 60) arriving at (-1141, 1159)); `code-integrity-report.md` § Calls made, 1 (present in 3 of 5 runs); `products/tracker18/docs/adr/0009-…md:37`; `4866e272` Station checks: "5 collection lists 50 ids, 16 chrome, 16 firefox, 16 webkit and 2 with no id" | `7768ed54` |
| raise a companion item | `products/tracker18/docs/SDD_open_issues.md` § 5.1 | TS-1's "runs every test once in Chrome, once in Firefox and once in WebKit" is false for the two tests that open no page; the plan's correction owed outside the unit's reach | `products/tracker18/docs/SDD.md:620-622`; `4866e272` Station checks, item 5 | `caf78421` |
| raise a companion item | `products/tracker18/docs/CONTENT_open_issues.md` § 3.1 | The UXD at version 4 names the end-to-end run's lines as a state, UX-S12. CONTENT's RN-17 says § Scope widens when that happens, and § Scope has not. The content step's open "killed" question rides with it | `products/tracker18/docs/UXD.md:337`; `products/tracker18/docs/CONTENT.md:26-28`, `:481-489`; `products/tracker18/tests/e2e/failures.py:183-187`; `flow_findings/development-content.md` finding 3 | `b375cc22` |

## Considered, not moved

| Seed, station or document | Why it stays | Source |
|---|---|---|
| `tracker18 · shukuba · 2026-11-22_carried-e2e-through-browsers` (open), close | Not reached, so no close is owed. Bars 1 to 3 hold by the closing commit's station checks 1 to 5. Bar 4 fails, because one `[webkit]` case is red on every run and up to 13 more fail on runs where the pointer fault is present. Bar 5, the card's Test command, therefore exits 1. Shape 6: bar 4 needs every carried test PASSED under `webkit`. The date-field fill and the docstrings are this station's own work (Moves row 1). The pointer fault is decided by ADR-0009's fold (Moves row 3), which the sweep runs before the next change (Next moves row 2, After 1), so nothing a later station lands is needed. Re-aims of this station's bar since the owner was last asked: one, the refine of `tracker18 · tobiishi · 2026-11-22_carried-e2e-through-browsers` (reviewed again), which rewrote bars 2 to 4 for WebKit. The `webkit-leg` refine renamed the leg's id, which is a pointer, and this run changed no bar. So no owner's-act row | `4866e272` Station checks 1–5 and "Check 6 … 36 passed, 14 failed"; this run's two `-k webkit` runs, `1 failed, 13 passed`; `code-integrity-report.md` § Test evidence (verdict run exit 1); `tracker18 · shukuba · 2026-11-22_carried-e2e-through-browsers` § Amended |
| task 13's deferral, reading (a) of the integrity report's Call 1 | Task 13's nine cases passed in both of this run's runs, so they pass when the fault is absent. The deferral stays real: the fault was present in 3 of the integrity review's 5 runs, and CP-810 asks for the same result every run. It is routed (a) with task 14's line | this run's two runs; `code-integrity-report.md` § Calls made, 1 |
| `tracker18 · nemawashi · 2026-11-18_add-long-motion-and-the-pause-control`, `tracker18 · nemawashi · 2026-11-18_add-night-and-day-themes`, `tracker18 · nemawashi · 2026-11-17_put-the-design-system-on-every-page` | Deferred decisions 1 and 2 are already carried. The pause control goes "in the header on every page but UX-S9" (line 32), and the theme control "on every page but the unreadable-data page" (line 7), the not-found page included. `pages-in-the-system` (line 30) names the move off `/style.css` and the carried unreadable-data test. `states-and-conditions` (line 32) takes the not-found page's end-to-end test | `grep -n` of those lines in each seed |
| the integrity report's Call 3 (`__version__`) and Call 4 (hand-written wait condition) | Calls on house doctrine owned by the packet's and the testing doctrine's authors, not this product's route; no product document is wrong | `code-integrity-report.md` § Calls made, 3 and 4 |
| the developer's note: an adapter error that is neither a timeout nor a missing element propagates unchanged | A form that could occur; no run shows such an error reaching a test, so no carrier | `4866e272` Developer Review Notes, Task 10 and 11 |
| the design and plan coverage findings (bound and teardown edges, `webkit.py`'s request decisions, CP-821's docstring half) | Forms with no measured failure and no site of wrong behaviour; no carrier | `flow_findings/development-design.md`, `development-plan.md` |
| re-run the card | Not owed: every test file the merge added sits under `products/tracker18/tests/`, which the card's `pytest products/tracker18/tests/` covers, and the four e2e files also fall under its `pytest products/tracker18/tests/e2e/` | `git diff --name-only --diff-filter=A d407cc7f^1 d407cc7f -- products/tracker18`; `system/projects/tracker18/project.md` **Test command:** |
| `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`, `network-off-run` and `setup-text` | Unchanged. Their bars read nothing this unit moved. `network-off-run` needs the carried suite passing whole, which this station lands before it | `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline` (lines 56 and 57) |
| `tracker18 · nemawashi · 2026-11-18_travel-a-slab-to-its-new-lane` | Nothing this unit left or the documents moved bears on it | `grep` of the seed for the unit's anchors printed nothing |

## Absent

None. Every row of the unit's shape was on disk. `deferred_decisions.md` was present.
