# Change Design — tracker17's tracker carried into tracker18, running on 8018

**Date:** 2026-11-18
**Category:** feature
**Behaviour:** changing
**Publishes text:** yes — the README's opening, and its sections "Starting the tracker again" and "Setting saved data aside"; the product name in every page's title and header
<!-- Decided by the CP-438 test: does this change put text in front of a person to read? `yes` names each place, as the person knows it. Otherwise write `no`. The chain reads the first word, which must be exactly `yes` or `no`. -->
**Language resolution:** Python — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/python/README.md` opened, and its six concern files beside it and `testing_python.md` read; JavaScript — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/javascript/README.md` opened, and its concern files bind no file here: the change writes no `.js`, `.mjs` or `.cjs` file, and `web/surface/` stays as it is at the base

---

## 1. Change Summary

tracker18's product root holds an empty frame today. This change copies tracker17's four Python
parts, `domain/`, `application/`, `persistence/` and `web/`, with `errors.py`, `main.py` and
`web/style.css`, into it. It copies tracker17's unit, integration and architecture tests with
`tests/conftest.py`, `tests/fakes.py` and `tests/timed_run.py`. The product code keeps tracker17's
syntax tree, except for the port in `main.py` and the eleven name strings in `web/pages.py` (CP-2).
Its docstrings and comments are re-pointed at tracker18's own records (CP-8 to CP-11). The tests
change only to fit tracker18 (CP-7), apart from four seams this design fixes:

- **The import path.** pytest puts the product root on the import path from `pyproject.toml`, so
  `tests/conftest.py` loses its `sys.path` shim.
- **The timed run.** Run by its path, `tests/timed_run.py` runs itself again as the module
  `tests.timed_run` from the product root. Its test imports it by that name (CP-17).
- **The trace test.** It reads tracker18's SDD § 4 TS-3 table and SRS § 3.1 (CP-12 to CP-15). It
  also gains a sweep of every docstring and comment, which makes CP-8 to CP-11's mechanical half
  hold whenever the suite runs.
- **The timed run's clock and day.** The harness is handed its clock and its day instead of
  building or reading them, so the midnight test no longer depends on the real date (CP-29).

A new architecture test walks every module for QC-72 (CP-16). `pyproject.toml` takes the 3.11 floor
and the three exact pins, and `uv.lock` is made. `.gitignore` takes `data/`, and the frame's
placeholder test is removed. The README loses its "not built yet" sentences and gains the two start
sections. `.behave/` keeps the starter, and QA's committed scenarios stand beside it.

---

## 2. Blast Radius

**Placement (Step 2).** The change adds no new product logic. Every carried module lands in the
part whose `Lives in` unit the SDD § 3 parts table gives it. All four parts are "as tracker17's
SDD § 3 states it", in the product root unit. The only new logic is test code: the QC-72 walk, the
TS-3 reader, the pointer sweep and the timed run's re-run guard. No part's `Owns` column covers
test code, so it sits under `tests/`, where NFDR § 9 places layer 6 and § 5 places the timed run
(Architect Review Notes, *Placement*).

| Module | Status | What changes |
|---|---|---|
| `errors.py` | Modified (replaced by the carried file) | tracker17's `errors.py`. Its base is `AppError`, the frame's name too. Docstring re-pointed |
| `domain/` | New (carried) | tracker17's 15 `.py` files, at the same paths, with the same syntax tree (CP-1, CP-2). Docstrings and comments re-pointed (CP-8 to CP-11). The eleven TS-3 entry modules name tracker18's SRS requirements and its own `application/`, `web/` and `tests/` files, and no `tests/e2e/` module (CP-13) |
| `application/` | New (carried) | tracker17's 3 `.py` files, the saving contract `application/contracts.py` included. Same syntax tree. Docstrings re-pointed |
| `persistence/` | New (carried) | tracker17's 3 `.py` files. Same syntax tree. Docstrings re-pointed. `persistence/location_use.py`'s bare "ADR-0009" becomes "tracker17's ADR-0009" (CP-11) |
| `web/` | New (carried) | tracker17's 4 `.py` files and `web/style.css`, byte for byte (CP-3). In `web/pages.py`, `PRODUCT_NAME` and the ten title constants read `tracker18` where they read `tracker17` (CP-2's second exception; the eleven lines the spec's first Verified Claim lists). Docstrings re-pointed, `web/routes.py`'s two bare "ADR-0006" among them (CP-11). `web/surface/` is not touched |
| `main.py` | Modified (replaced by the carried file) | tracker17's `main.py` with `ADDRESS = ("127.0.0.1", 8018)` (CP-2's first exception). Docstring re-pointed |
| `tests/conftest.py`, `tests/fakes.py` | Modified / New (carried) | tracker17's files. `conftest.py` loses its `sys.path.insert` line, and the docstring sentence on the shim says where the import path comes from (CP-17) |
| `tests/unit/test_the_harness_runs.py` | Removed | The frame's placeholder (spec, Locked Answers, Gap 2) |
| `tests/unit/`, `tests/integration/` (all but the timed-run test) | New (carried) | tracker17's modules. Port and name fit (CP-7), test docstrings re-pointed (CP-9 to CP-11, CP-15). In `test_start.py`, the set-aside folder name becomes `tracker18-set-aside`. A README check is added (§ 5) |
| `tests/timed_run.py`, `tests/integration/test_timed_run.py` | New (carried), modified signatures | `HOST` is `127.0.0.1:8018`, and the landing titles end ` - tracker18` (CP-7, CP-18). Run by its path, the script runs itself as the module `tests.timed_run`, and the test imports it by that name (CP-17). Modified signatures: `_open_volume(saved_data, state, clock)`; every `open_*_volume(saved_data, clock)`; `measure_project_summary(*, site, saved_data, timer, today)`; and each `_run_*` block that opens a volume, which takes the clock `main` builds, with `_run_summary` also taking the day reader. `main(directory, timer)` keeps its signature and is the one place the harness builds `SystemClock()` and picks the real day reader `_local_today`. Callers in the test pass a clock, and the midnight test is rewritten (CP-29) |
| `tests/architecture/` | New (carried + one new module) | tracker17's eight modules. `test_trace.py` is rewired to TS-3's `Entry point` column and SRS § 3.1, and gains the pointer sweep (CP-8 to CP-15). New `test_copy_stands_alone.py` holds the QC-72 walk (CP-16, CP-17). `test_pins.py` gains the dev-group check (CP-21) |
| `pyproject.toml` | Modified | `requires-python = ">=3.11"`, ruff `py311`, mypy `3.11`, the dev group exactly `mypy==2.4.0`, `pytest==9.1.1` and `ruff==0.16.10` (CP-21), and `pythonpath = ["."]` beside `testpaths` |
| `uv.lock` | New | Made by `uv lock` from that manifest (CP-22) |
| `.gitignore` | Modified | Adds `data/` (CP-23) |
| `README.md` | Modified | Drops the three "not built yet" sentences and the `web/surface/` and Selenium sentences, and gains the two start sections (CP-24 to CP-27). The Content Editor writes the words |
| `.behave/` | Unchanged by this design | The starter is byte for byte as at the base. QA's committed files stand (CP-19, CP-20) |
| `web/surface/`, `docs/` | Unchanged | — |

**The forbidden-imports check (NFDR § 1.2).** The carried import graph is tracker17's, and CP-2
holds it fixed, so QC-13 to QC-19 hold as they held in tracker17. Their carried walks run in the
suite. Nothing outside the product root imports the product, and the product imports nothing from
tracker17's copy (QC-72), so this change has no transitive blast radius.

---

## 3. Sub-jobs

The product sub-jobs are one per module. `tests/` is cut below module granularity into four seams.
They are separate files changed for separate reasons, with real ordering edges between them: the
import-path seam must land with the manifest, the walk passes only once both shims are gone, and
the trace test passes only once every docstring is re-pointed (Architect Review Notes, *Sub-job
cut*).

### Sub-job A — `errors.py`
**Scope:** Replace the frame's file with tracker17's. Re-point the docstring.
**Exposes:** tracker17's `AppError` base, unchanged (CP-2).
**Depends on:** none

### Sub-job B — `domain/`
**Scope:** Copy the 15 modules and re-point their docstrings and comments. The eleven entry modules
name tracker18's own participants (CP-13).
**Exposes:** tracker17's `domain` surface, unchanged.
**Depends on:** Sub-job A (every part imports `errors.py`)

### Sub-job C — `application/`
**Scope:** Copy the 3 modules and re-point them.
**Exposes:** tracker17's `Tracker` and the two contracts, unchanged.
**Depends on:** Sub-job B

### Sub-job D — `persistence/`
**Scope:** Copy the 3 modules and re-point them.
**Exposes:** tracker17's `SavedData`, `LocationUse`, `DEFAULT_LOCATION` and the rest, unchanged.
**Depends on:** Sub-job B

### Sub-job E — `web/`
**Scope:** Copy the 4 modules and `style.css`. Change the eleven name constants in `pages.py`.
Re-point the docstrings.
**Exposes:** tracker17's `Site`, `listen`, `listen_unreadable` and the rest, unchanged. Every page
says `tracker18`.
**Depends on:** Sub-job C

### Sub-job F — `main.py`
**Scope:** Copy it, set the port to 8018, and re-point it.
**Exposes:** tracker17's `main`, `start`, `SystemClock` and the rest, on 8018.
**Depends on:** Sub-jobs C, D, E

### Sub-job G — the manifest and the lock (`pyproject.toml`, `uv.lock`)
**Scope:** The floor, the targets, the three pins, `pythonpath = ["."]`, then `uv lock`.
**Exposes:** For every pytest run, from the product root or from the worktree root through the card's
`Test command:`, the product root is on the import path. `tests` imports as a namespace package,
because `tests/` holds no `__init__.py`.
**Depends on:** none

### Sub-job H — `.gitignore`
**Scope:** Add `data/`.
**Exposes:** `git check-ignore -q data/probe` exits 0 from the product root.
**Depends on:** none

### Sub-job I — `README.md`
**Scope:** Remove the sentences CP-24 and CP-27 name, and add the two sections with tracker18's
commands. The words are the Content Editor's `change_text.md`.
**Exposes:** The headings `Starting the tracker again` and `Setting saved data aside`, each with its
first fenced block as CP-25 and CP-26 state. `test_start.py` reads both.
**Depends on:** none

### Sub-job J — test support (`tests/conftest.py`, `tests/fakes.py`, the placeholder)
**Scope:** Copy them, drop the shim line, and remove `tests/unit/test_the_harness_runs.py`.
**Exposes:** tracker17's fixtures (`walk_of`, `behave_walk_of`, the session fixture, the collection
rule) and fakes (`FakeClock`, `FakeSaver` and the rest), unchanged.
**Depends on:** Sub-job G (the `pythonpath` line)

### Sub-job K — the carried unit and integration tests (all but the timed-run test)
**Scope:** Copy them, fit port and name (CP-7), re-point docstrings, and add the README check (§ 5).
**Exposes:** nothing downstream.
**Depends on:** Sub-jobs A to F (their subjects), J, H (`test_data_is_ignored_by_version_control`),
I (the README tests)

### Sub-job L — the timed run (`tests/timed_run.py`, `tests/integration/test_timed_run.py`)
**Scope:** Copy them, then: fit `HOST` and the titles; add the re-run guard in place of the
`sys.path.insert` line; make the fixture import `tests.timed_run`; add the clock and day seams with
their signatures (§ 2); move every caller to them; and rewrite the midnight test (CP-29).
**Exposes:** `tests.timed_run` importable under pytest, and `python3 tests/timed_run.py` exiting 0
from the product root.
**Depends on:** Sub-jobs A to F, G (the import path `tests.timed_run` needs), J (`FakeClock`)

### Sub-job M — the architecture tests (`tests/architecture/`)
**Scope:** Copy the eight modules. Rewire `test_trace.py` and add its pointer sweep. Add
`test_copy_stands_alone.py`. Add the dev-group check to `test_pins.py`.
**Exposes:** nothing downstream.
**Depends on:** Sub-jobs B to F (the entry docstrings, and every product docstring the sweep reads),
G (the pins), J and L (the walk passes only with both shims gone), K (the trace and the sweep read
every test module)

**Build sequence:**
```
Parallel start: A, G, H, I
After A: B
After B: C, D          [parallel]
After C: E
After C + D + E: F
After G: J
After A–F + H + I + J: K
After A–F + G + J: L
After B–F + G + J + K + L: M
```

**Atomic-landing edge:** G's `pythonpath` line + J's removal of the `sys.path.insert` line — no
green point between them: without the line, no test imports its subject; with both the line and
the shim, the walk M adds fails.

---

## 4. Code Strategy

| Sub-job / change | Hint |
|---|---|
| A — `errors.py` | None |
| B — `domain/` | Copy the files, then edit only docstrings and comments. To check CP-2, compare `ast.dump(tree, include_attributes=False)` of tracker17's file and the copy after removing each docstring node: the leading string-constant `Expr` of a module, class or function body. Run the comparison outside the product tree, because a committed check would have to name tracker17's copy, which CP-16's walk refuses (§ 5, row R-1). The sweep M adds lists every stale pointer, so run it while re-pointing |
| C — `application/` | As B |
| D — `persistence/` | As B |
| E — `web/` | As B. The eleven constants are the lines the spec's first Verified Claim lists. Copy `style.css` with a byte copy, never through a text round trip |
| F — `main.py` | As B, with the one `ADDRESS` value changed |
| G — the manifest and the lock | `pythonpath` under `[tool.pytest.ini_options]` is read relative to the file that holds it, whichever directory pytest starts in. That is what makes the card's worktree-root `Test command:` and the product-root `pytest tests/` agree. Run `uv lock` after the manifest is final and commit both together |
| H — `.gitignore` | None |
| I — `README.md` | None. Place the Content Editor's words verbatim |
| J — test support | None |
| K — the carried unit and integration tests | Find the sites with a search for `8017` and `tracker17` across the copied tests: 29 lines hold `8017`, in 17 modules (timed run included). A port that stands for the tracker's own address, a "right port, wrong host" `localhost:8017` included, becomes `8018`. A port that stands for something else, such as `127.0.0.1:9999` or a test's free port, stays (CP-7) |
| L — the timed run | **The re-run guard** goes where the `sys.path.insert` line stood, above the product imports. A script run by its path has an empty `__package__`. In that case it runs `sys.executable -m tests.timed_run` with the product root as the working directory, through `subprocess.run` with `check=False` written out, and exits with that run's return code. Ruff 0.16.10's default rules flag a `subprocess.run` with no explicit `check` (PLW1510), and they do not flag the product imports after that `if` (both measured). The test's fixture imports `tests.timed_run` by name. Do not add `tests/__init__.py`: it would change how pytest names every test module. **The seams:** the clock reaches `_open_volume` and the day reaches `measure_project_summary` as parameters, with no default on either. `main` builds `SystemClock()` once and passes it, with `_local_today`, to its `_run_*` blocks. **The midnight test, and the other Summary tests in that file:** hand the site `tests.fakes.FakeClock` at one fixed aware-UTC instant. Take the expected day as that instant's `.astimezone().date()`, which is how `application/tracker.py` derives it, so no machine timezone changes the answer. Hand `measure_project_summary` a scripted day reader in place of `monkeypatch.setattr(harness, "_local_today", …)`. Before the edits, assert that the fixed day, and the day on either side of it, each make every edit the test applies change the page. This holds by construction, where today it fails whenever the real day's due-on count equals the one written |
| M — the architecture tests | **TS-3:** find the table by a header row with an `Entry point` cell, take that column for every row up to the table's end, and fail when no row is read (CP-12). Keep a listed set of the eleven landed entry points, and check it both ways. Each listed one must exist and name its parts. Every row whose entry file exists must be listed (CP-13; Architect Review Notes, *CP-13's two halves*). **SRS § 3.1:** a requirement is known when it has an entry line `- **ID:**`, or falls in a single ID or an `X-a to X-b` range in the § 3.1 table's carried or restated column, never its `Not carried` column (CP-14). **Paths:** resolve each named path from the product root, or from the instance root when it begins `products/`, `system/` or `core/`, and fail when the resolved path lies inside tracker17's copy, whatever its spelling (CP-14). Leave out a path under `data/` (CP-8). **The pointer sweep:** read every docstring through `ast` and every `#` comment through `tokenize`, in every `.py` file under the product root except `.behave/`, a `.venv` and `__pycache__`. Apply the path check and the requirement check, and look up each identifier of a kind CP-10 lists in the record CP-10 names for it, by that record's entry lines and its carried list or table. Refuse tracker17's change-unit forms `D-<n>`, `P<n>` and `T<n>`. Refuse a bare `ADR-<n>` with no file in `docs/adr/`, and a `tracker17's ADR-<n>` outside CP-11's nine. **The walk:** `ast` over every `.py` file under the product root, CP-16's leave-outs only. Catch `sys.path` as an assignment, augmented-assignment, item or slice target, and as the base of a method call. Catch a call whose dotted name ends `spec_from_file_location`, or names one of `importlib.machinery`'s file loaders. Catch a string constant with a part exactly the old product's name after splitting at `/` and `\`. **Self-reference:** a test that must spell the old product's name builds it from parts, so no single literal is that segment and the walk passes on its own source (CP-17) |

---

## 5. Test Additions

Rows R-1 to R-3 are checks the suite cannot hold. Each says why, and names who runs it.

| Sub-job | Test file | Layer | Fakes handed in | What to add / modify |
|---|---|---|---|---|
| B–F | (no suite file) — R-1, the identity comparison | review, at `development-implementation` and `development-code-integrity` | none | The § 4 B comparison over every `.py` file CP-1 names, against tracker17's copy at the base commit, plus a byte comparison of `web/style.css`. It passes with exactly CP-2's two exceptions. It also confirms the carried parts hold no `.py` file tracker17's copy lacks (CP-1). It cannot be a suite test: it must name tracker17's copy, which CP-16's walk refuses, and which ADR-0007 keeps the suite from reaching |
| B–F, J–M | (no suite file) — R-2, the pointer meaning review | review, at `development-code-integrity` | none | What the sweep cannot decide: no tracker17 `CP-` number survives (CP-9); an identifier that exists in a tracker18 record means there what the pointer means, such as SDD `S-8` (CP-10's last clause); and a bare `ADR-0006` or `ADR-0007` claims the decision tracker18's record makes (CP-11) |
| — | (no suite file) — R-3, the scenario folder's diff | review, at `development-code-integrity` | none | `git diff --name-status` of `.behave/` from the base shows only added files, all from QA's commits, and none of tracker17's three (CP-19) |
| E, F | `.behave/features/*.feature` (committed by QA's step) | 7 — Specification | none — a tracker started from a scratch copy, through the browser way in | Already committed: the serving address, the stylesheet, the name on seven pages and the unreadable-data page, the operator's typed `tracker17`, and a save kept across a restart. The close runs them (CP-20) |
| F | `tests/unit/test_address.py`, `tests/unit/test_start_message.py`, `tests/unit/test_unreadable_message.py` | 1 — Unit | none (as carried) | Modify: assert `8018`, written once in `main.py`, and tracker18's start and unreadable lines (CP-4, CP-7) |
| E | `tests/integration/test_pages.py`, `test_unreadable_pages.py` and the other page modules | 4 — UI (in-process, with layer 3) | as carried: `FakeSaver`, `FakeClock` | Modify: every title ends ` - tracker18`; the header check and the name check read `tracker18` (CP-6, CP-7) |
| E | `tests/integration/test_routes.py` and every route module holding `8017` | 3 — Application | as carried | Modify: the tracker's own `Host` is `127.0.0.1:8018`, and the wrong-host case refuses `localhost:8018`, still for the host name (CP-7) |
| F | `tests/integration/test_single_tracker.py`, `test_start.py`, `test_unreadable_path.py`, `test_saved_data.py` | 2 — Integration | none — real files in the test's temporary folder, a real process | Modify: the start line, the refusal on `127.0.0.1:8018`, `data` inside tracker18's product root. The real-address test needs 8018 free (CP-4, CP-5, CP-28) |
| H, I | `tests/integration/test_start.py` | 2 — Integration | none — the README read from the product root; the set-aside block run in a copy with a scratch home | Modify: `tracker18-set-aside`, the two headings, and the commands `cd products/tracker18` and `python3 main.py` (CP-25, CP-26), plus the carried `test_data_is_ignored_by_version_control` (CP-23). Add: the README holds none of CP-24's three sentences. It names no browser product (Chrome, Edge, Firefox, Safari, Chromium), no Selenium, no Playwright and no `web/surface/`, and every address it shows is `http://127.0.0.1:8018` (CP-25, CP-27) |
| L | `tests/integration/test_timed_run.py` | 3 — Application (as carried) | the site's clock: `FakeClock` at one fixed instant in the Summary tests, the real `SystemClock` elsewhere as today; the day reader: a scripted one, through `measure_project_summary`'s new parameter | Modify: the fixture imports `tests.timed_run` (CP-17); `HOST` and titles (CP-18); every call passes the clock its site gets. Rewrite `test_timed_summary_accepts_a_run_that_crosses_midnight` on the fixed instant, with its precondition asserted and its three outcomes kept: either bracketing day passes, and a row fitting neither fails (CP-29). Every Summary test's `_local_today()` becomes the fixed day |
| L | `python3 tests/timed_run.py`, from the product root | outside the layers — NFDR § 5's measurement, gated at `development-implementation` | none | Exits 0, at 1,000 tasks of 20 comments, addressed to `127.0.0.1:8018` (CP-18) |
| M | `tests/architecture/test_trace.py` | 6 — Architecture | none — reads the product's own records and source; self-tests read strings and `tmp_path` trees | Rewire and add: the `Entry point` reader (15 rows; 11 landed; a renamed header reads none and fails); the listed eleven, checked both ways (deleting `domain/labels.py` fails); each entry names a requirement, an `application/`, a `web/` and a `tests/` path; the § 3.1-aware requirement check (`FR-10` and `AC-15` pass, `FR-41` fails); the path check refusing `../tracker17/domain/projects.py`-style paths though the file exists; the test-module requirement check (CP-12 to CP-15). The pointer sweep, with self-tests: a `tests/e2e/test_people.py` path fails, a `data/tracker.json` comment passes, `SD-2` and `SM-3` pass on the real SDD, `D-6` fails, a bare `ADR-0008` fails, and `tracker17's ADR-0003` fails (CP-8, CP-10, CP-11) |
| M | `tests/architecture/test_copy_stands_alone.py` (new) | 6 — Architecture | none — reads the product's source; self-tests read `tmp_path` trees | The walk passes on the real tree, itself, `tests/` and `.behave/` included (CP-17). Self-tests, each naming file and line: `sys.path.insert(0, …)` in a `conftest.py` fails, `spec_from_file_location` fails, `"products/tracker17/main.py"` under `.behave/` fails, a `sys.path` edit under `.behave/.venv/` is not read, `"tracker17's ADR-0014"` passes, and an empty root fails (CP-16). Its docstring names SRS NFR-9 |
| M | `tests/architecture/test_pins.py` | 6 — Architecture | none | As carried (QC-39, QC-59), plus: the dev group names exactly `mypy`, `pytest` and `ruff`, each pinned with `==`, and no browser-driving library (CP-21) |
| G | `uv lock --check`, from the product root | the suite gate, QC-39's row | none | Exits 0 (CP-22) |
| all | `uv run --locked pytest tests/` from the product root; the card's `Test command:` from the worktree root; `ruff format --check .`; `ruff check .`; `mypy main.py errors.py domain application persistence web`; `python3 -m compileall -q .` | gates | none | Each exits 0, with 8018 free (CP-28, CP-30) |

**What this change stops proving.** Each carried assertion it retires, with what re-proves its clause:

- `test_trace.py`'s `Feature word` reader and its five reader tests, and the `LANDED_FEATURE_WORDS`
  reverse check over `domain/<word>.py` → re-proved by the `Entry point` reader and the two-way
  check on the listed eleven (CP-12, CP-13). tracker18's TS-3 has no `Feature word` column, so those
  assertions could not hold.
- `test_trace.py`'s per-feature participant lists that name a `tests/e2e/` module (Assignees,
  Labels, Comments, Workflow, Filtering, Sorting, Summary, both deletion slices, Rename), and
  `test_the_slice_completeness_check_can_fail`'s `tests/e2e/` case → the clause itself is gone from
  this change. QC-11's "the test modules that check it", for the end-to-end layer, is handed on with
  that layer (`deferred_decisions.md`, *The four-browser end-to-end layer*). The lists keep every
  non-e2e module, and the completeness self-test keeps its failing case on a module that exists.
- The old `missing_paths` passing a path into tracker17's copy, and `unknown_requirements` refusing
  carried IDs → these were defects against QC-11, not assertions. Their replacements are stricter.
- The midnight test's dependence on the real day → re-proved for any day, by the fixed instant.
- `tests/unit/test_the_harness_runs.py` (the harness imports the product) → re-proved by every
  carried test that imports its subject.

**Coverage map.** Every Example in `change_spec.md`, by its rule:

- **CP-1 to CP-3** (the `projects.py`, `pages.py` and `main.py` comparisons, the `domain/display.py`
  example and the `style.css` hash) → R-1. The kept behaviour is shown at layer 7.
- **CP-4 and CP-5** → the start-message and start rows, with QA's address scenario.
- **CP-6** (the Projects title, the operator's typed `tracker17`) → the page rows and QA's
  name scenarios.
- **CP-7** (`test_address.py`, the `localhost:8018` refusal) → the address and route rows.
- **CP-8** (the `tests/e2e/` path, the `data/tracker.json` comment) → the sweep's self-tests.
- **CP-9** (`CP-102`) → R-2.
- **CP-10** → `FR-41`, `SD-2` and `SM-3`, and `D-6` are the sweep's self-tests. The `S-8` meaning is
  R-2.
- **CP-11** (`ADR-0006` and `ADR-0007` meant as tracker17's) → R-2. The mechanical forms are the
  sweep's self-tests.
- **CP-12 to CP-15** (the TS-3 read, the renamed header, the deleted `labels.py`, the
  `../tracker17` path, `FR-10` and `AC-15`, the module naming no requirement) → `test_trace.py`'s
  rows.
- **CP-16 and CP-17** (the `conftest.py` insert, the `spec_from_file_location` load, the
  `.behave` literal, the `.venv` module, `tracker17's ADR-0014`) → `test_copy_stands_alone.py`'s
  rows.
- **CP-18** → the timed-run command.
- **CP-19 and CP-20** (QA's feature, the copied tracker17 feature, the close) → R-3 and layer 7.
- **CP-21** (`selenium` in the dev group) → `test_pins.py`.
- **CP-22** → `uv lock --check`.
- **CP-23** → the carried ignore test.
- **CP-24 to CP-27** (the three sentences, the two README blocks, the Selenium sentence) → the
  README rows.
- **CP-28** (the product-root run and the card run) → the gates row.
- **CP-29** (the run on 2026-11-18) → the timed-run test row.
- **CP-30** (`ruff check .` with `.behave/` included, `compileall`) → the gates row.
- **CP-31** → *Architect Review Notes*, *Review gates*, below.

**Rule-implied edges.**

- The walk and the TS-3 reader each fail on an empty read (rows above).
- A `tests/` module with no docstring at all fails CP-15, which is covered by the test-module row.
- A § 3.1 range's two ends are both known, and the ID past its end is not: covered by the
  requirement-check row, which adds `FR-40` passing and `FR-41` failing.

---

## Testing the change from outside the code

- **The tracker serves on its own address.** It is reached through the browser way in (NFDR § 9,
  `Behave way in: browser`). A scenario starts `python3 main.py` from a scratch copy of the
  product folder and opens `http://127.0.0.1:8018` to find the Projects page.
- **Every page names tracker18.** Through the browser way in, scenarios open seven pages and the
  unreadable-data page, and read each title and header. They then create a project named `tracker17`
  and find it shown as typed, under a title ending ` - tracker18`.
- **The pages keep tracker17's look.** Through the browser way in, a scenario finds the page drawn
  with the stylesheet the tracker serves at `/style.css`.
- **The carried rules keep working.** Through the browser way in, a scenario makes a project and a
  task, stops the tracker with Ctrl-C, starts it again from the same folder, and finds both saved,
  the task at `todo`.

QA's step committed all four as the change's red (`qa_record.md`). This design adds no way in and
changes no scenario.

---

## Records this change makes false

None. I read `docs/adr/` (the index, and ADR-0001 and ADR-0007 in full), `docs/nfdr.md` (in full),
`docs/fdr.md` (its headings, its carry table, § *Running beside tracker17* and § *The written
setup instructions*, and PD-20), `docs/SDD.md` § 3 (in full) and
§ 4 (its carried list, TS-3 and TS-4), and `docs/SRS.md` § 3.1. Nothing in them goes false.

Three sentences there describe a target this change does not reach. Each was unmet before the
change too, so it is not made false, and each is handed on already in `deferred_decisions.md`:

- QC-39's "pytest, ruff, mypy and `selenium`";
- QC-11's surface rows and its end-to-end module names;
- SDD § 3's `domain/display.py`.

The one sentence this change makes true is SDD § 3's "`pyproject.toml`, `uv.lock` and `tests/`
there". There was no `uv.lock` before.

---

## Architect Review Notes

- **How the tests and the timed run reach the product (b — locking what request item 5 left to
  this design).** pytest takes `pythonpath = ["."]` from `pyproject.toml`. `tests/` stays without an
  `__init__.py`, so `tests` imports as a namespace package. The timed run, run by its path, runs
  itself again as `python3 -m tests.timed_run` from the product root, and its test imports
  `tests.timed_run`. *Why:* this is the one form found that keeps QC-48's command,
  `python3 tests/timed_run.py`, as it is, needs no `sys.path` call and no `importlib` file load, and
  works from both places the suite starts. *Measured* on 2026-11-18, in a disposable clone at
  `50ee2fa`, on a copy of tracker17's product with these edits only:
  - `pytest tests/integration/test_timed_run.py` from the product root: 359 passed, and 2 failed,
    the midnight pair, as at the base;
  - `pytest products/tracker17/tests/unit products/tracker17/tests/architecture` through
    `uv run --project`, from the clone's root: 1050 passed;
  - `python3 tests/timed_run.py`: exit 0 from the product root, and exit 0 from another directory.

  *Ruled out:*
  - making the product installable, which adds a build system that `python/toolchain.md`
    § Build system says a product does not carry;
  - setting `PYTHONPATH`, which changes QC-48's command;
  - `runpy.run_path`, which loads a file by its path in all but name.

  The subprocess call sits in the script's entry, the one place it starts anything, so it is
  wiring, not a unit reaching a collaborator (`python/conventions.md` § Constructs).
- **The timed run's clock and day are handed in (d — beyond CP-29's one test, made by the packet).**
  `_open_volume` builds `SystemClock()` in a helper body, and `measure_project_summary` reads the
  machine's day from its body. Both are a collaborator the code reaches for itself, which Pre-flight
  says this design fixes on either `Behaviour`
  (`<CORE>/doctrine/engineering/languages/README.md` § *A fix that hands a collaborator in is not a
  topology decision*; `python/conventions.md` § Constructs, "Do not reach a collaborator from a
  unit's body"). The fix is the seam CP-29's repair needs: the midnight test hands a fixed clock and
  a scripted day, in place of `monkeypatch.setattr(harness, "_local_today", …)`. The other Summary
  tests in that file move to the same fixed instant, because they read the real day the same way.
  They pass today only while the suite does not cross midnight. Every assertion they make is kept.
  `main`'s own signature is unchanged.
- **CP-29 realized by construction (b, check 5).** The rewritten test asserts its precondition: on
  the fixed day and either side of it, every edit it applies changes the page. Before, a guard
  inside `_in_group` failed mid-test whenever the real day's due-on count already matched.
- **CP-13's two halves (b — locking a reading the spec's lines leave open; nothing set aside).**
  CP-13 says a row is landed when its entry file exists, and it also says the test fails when a
  landed entry is missing. Its Example has `domain/labels.py` deleted and the test failing. The test
  therefore keeps the listed eleven as well as the existence rule. A listed entry point must exist,
  so the deletion fails. A row whose file exists must be listed, so `domain/display.py` landing
  unlisted fails too. This is tracker17's own two-way shape, and it keeps every CP-13 line and its
  Example.
- **The pointer sweep (b — realizing CP-8 to CP-11 by construction, check 5).** Request item 2's
  rules would otherwise rest on one hand-made pass over about four hundred files. So `test_trace.py`
  sweeps every docstring and comment in the product's code and tests for what a command can decide.
  That is a path that does not exist or leads into tracker17's copy, an identifier no tracker18
  record states, tracker17's change-unit forms, and the two ADR forms. R-2 keeps the rest for
  review, because whether a number means what the pointer means cannot be decided by a command.
  *Scope:* `.behave/` is left out. The starter's files must stay byte for byte (CP-19) and are not
  this change's, so the sweep cannot ask them to change. QA's step checked its own files against
  CP-8 to CP-10 (`qa_record.md`, note 8). The sweep starts no process and reads only the product's
  own tree and records.
- **CP-1 to CP-3 are not suite tests (b).** A suite check would have to name tracker17's copy, which
  CP-16 refuses and ADR-0007 keeps the suite from reaching. The identity is R-1, a comparison run
  outside the product tree at implementation and at code integrity. QA's scenarios show the
  behaviour it keeps.
- **Placement (e — no part owns the logic).** The walk, the TS-3 reader, the sweep and the re-run
  guard are test code. No row of SDD § 3 owns test code, and `tests/` sits beside the parts (NFDR
  QC-1). Layer 6 goes under `tests/architecture/` and the timed run under `tests/`, as NFDR § 9 and
  § 5 place them. The new module's name, `test_copy_stands_alone.py`, avoids the old product's name,
  so no docstring that cites it reads as a path into tracker17's copy.
- **Sub-job cut (d — below module granularity).** `tests/` is split into four seams (J, K, L, M).
  The import-path seam has no green point apart from the manifest. The walk needs both shims gone,
  and the trace test needs every docstring re-pointed. A single `tests/` delta would hide all three
  edges.
- **The README check (b).** CP-24, CP-25 and CP-27 had no test of their own beyond the two headings
  and the set-aside run. The added check refuses CP-24's three sentences, the browser product names,
  Selenium, Playwright and `web/surface/`, and pins every address to 8018. The word "browser" stays
  allowed, as CP-27 allows it.
- **The dev-group check (b).** CP-21's "exactly … with no other entry" is checked by name, not
  version, so a later pin move under QC-40 does not have to edit the test.
- **A packet departure is handed on.** `test_timed_run.py` still has tracker17's four
  `monkeypatch.setattr(harness, …, rejected)` sites, which stand in for a seam `main` does not offer.
  That is against `testing_python.md` § Rules, "The seam is a hand-written fake passed to the
  constructor — not `monkeypatch.setattr` on the module under test". Fixing them means `main` takes
  its measurements as collaborators, which reshapes the harness beyond what this carry asks. That
  entry is in `deferred_decisions.md`.
- **Review gates CP-31 asks for, and the ones this stage is named for (the sweep of `nfdr.md` and
  `adr/`).**
  - **QC-12: holds.** The change adds no part. Every carried module is in a part SDD § 3 names, and
    the requirements behind it are SRS FR-1 to FR-40, carried. The one new test module and the
    trace additions pay for NFR-9 through QC-72 and QC-11.
  - **QC-25 and QC-26: hold.** `persistence/` and the saving contract `application/contracts.py`
    arrive with tracker17's syntax tree (CP-2), and the carried walks QC-14 and QC-15 still keep
    the other parts from knowing the format.
  - **QC-27: holds for the inner parts.** A look swap still leaves `domain`, `application`,
    `persistence` and `main.py` alone. Today the look lives in `web/style.css`, `web/pages.py` and
    the `/style.css` route in `web/routes.py`, as tracker17's does. The seed that puts the design
    system on every page replaces those (`deferred_decisions.md`, *The surface*).
  - **QC-23's no-rule half: holds.** `web` arrives with tracker17's tree, eleven strings apart.
  - **QC-40: no advisory found.**
    - An OSV batch query, `api.osv.dev/v1/querybatch`, on 2026-11-18 returned no advisory for
      either set. The first is the thirteen packages `uv lock` resolves from CP-21's manifest
      (ast-serialize 0.13.1, colorama 0.4.6, iniconfig 2.3.1, librt 0.16.0, mypy 2.4.0,
      mypy-extensions 1.2.0, packaging 26.3, pathspec 1.1.1, pluggy 1.7.0, pygments 2.21.0,
      pytest 9.1.1, ruff 0.16.10, typing-extensions 4.16.0; "Resolved 14 packages", the project
      itself among them). The second is the sixteen in `.behave/uv.lock`.
    - The package feed is still **down**: the repository's Dependabot alerts endpoint answered 403,
      "Dependabot alerts are disabled for this repository".
    - This run did not compare the browser build that `.behave/`'s pinned `playwright==1.65.1`
      installs with Chromium's security releases. That half of the review is not made here, and
      the change does not move that pin.
  - **QC-41: holds.** A search of the carried files for key, token, password and private-key
    patterns found only the word "token" in sort-field and page-parsing code. No secret.
  - **QC-60: holds.** In a disposable clone at `50ee2fa`, `uv run --locked --python 3.11 pytest
    tests/ -q` in tracker17's product, on CPython 3.11.15, gave 3433 passed, 2 skipped and 3
    failed. The three are the spec's own: the real-address test, with a running tracker17 holding
    8017, and the two midnight cases. This design adds `tomllib`-era code only. Ruff's `py311`
    target (CP-21) flags syntax newer than 3.11.
  - **Not triggered:**
    - QC-39's `uv lock --check --project .behave`: QA's commits changed neither
      `.behave/pyproject.toml` nor `.behave/uv.lock`;
    - QC-46's saved-field review: the change adds tracker17's fields, no new one;
    - QC-67, QC-70, QC-73 and QC-84 (`tracker18.css`, `fonts/`, `motion.js`), and QC-74 (the
      `tests/e2e/` harness): untouched.
