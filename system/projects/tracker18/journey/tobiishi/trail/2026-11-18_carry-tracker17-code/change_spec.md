# Change Spec — tracker17's tracker carried into tracker18, running on 8018

**Date:** 2026-11-18
**Category:** feature
**Behaviour:** changing
**Request:** "Carry tracker17's tracker into `products/tracker18/` so it starts and works on its own address, 8018. Copy tracker17's `domain/`, `application/`, `persistence/` and `web/`, plus `errors.py` and `main.py`, and its unit, integration and architecture tests with `tests/conftest.py`, `tests/fakes.py` and `tests/timed_run.py`. Change them only to fit tracker18: its port, its name and its own documents. Nothing is imported from tracker17 (ADR-0007), and tracker17's rules and look stay as they are." Its nine "What must be true when it lands" items, its "What must not be weakened" and its "Not in this change" lines are in `change_request.md` beside this file. Each lands in a rule below, and the rule says which.
**Language resolution:** Python — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/python/README.md` opened; JavaScript — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/javascript/README.md` opened

---

## Change Summary

tracker18's product, at the path `project.md` `Product path:` names, holds only an empty frame today. After this change it holds a copy of tracker17's tracker and its unit, integration and architecture tests. The copy starts with `python3 main.py`, serves at `http://127.0.0.1:8018`, says "tracker18" on its pages, and keeps tracker17's rules and look. It imports nothing from tracker17's copy, and every pointer in its docstrings and comments leads to tracker18's own documents and files. The change also makes the lock file, sets the Python floor to 3.11, gives the README the two sections the carried start tests read, and keeps the Behave starter, with QA's scenarios beside it.

In every rule, "the product root" is the directory `project.md` `Product path:` names. "tracker17's copy" is tracker17's product directory as it stands at this change's base commit. "A carried file" is a file this change copies from tracker17's copy. "The carried parts" are `domain/`, `application/`, `persistence/`, `web/`, `errors.py` and `main.py`.

---

## Rules

### The carried code keeps tracker17's behaviour

- **CP-1:** The product root holds `domain/`, `application/` and `persistence/`, each with exactly the `.py` files tracker17's copy holds there, at the same relative paths. It holds `web/` with exactly the `.py` files tracker17's `web/` holds, plus `web/style.css`, and `errors.py` and `main.py`. No carried part holds a `.py` file that tracker17's copy does not hold at the same path. `web/surface/` is not a carried part: it stays as it is at the base (request item 1).
- **CP-2:** Each `.py` file CP-1 names has the same Python syntax tree as tracker17's file at the same path, once every docstring is removed from both. A docstring is what Python takes as one: a string literal standing as the first statement of a module, class or function body. Comments are not part of the syntax tree, so they may change. Line and column positions are not compared. There are exactly two exceptions (request item 1):
  - in `main.py`, the value of `ADDRESS` is `("127.0.0.1", 8018)`;
  - in `web/pages.py`, each string constant that contains `tracker17` contains `tracker18` in its place, and nothing else in that constant changes.
- **CP-3:** `web/style.css` is byte-identical to tracker17's `web/style.css` (request item 1).

### tracker18's address and name

- **CP-4:** `python3 main.py`, run from the product root with nothing listening on `127.0.0.1:8018`, writes this one line to standard output and keeps serving until stopped (FDR R-132; SRS FR-42; SDD § 4 RT-5, RT-12):
  `The tracker is running. Open http://127.0.0.1:8018 in your browser. Saved data is kept at {location}.`
  `{location}` is the absolute path of the directory `data` inside the product root. It is never a path inside tracker17's copy.
- **CP-5:** When something else holds `127.0.0.1:8018`, `python3 main.py` writes this one line to standard error and exits non-zero, with no traceback and no saved-data directory created:
  `The tracker didn't start, because something else is already using the address 127.0.0.1:8018. Stop that program, then start the tracker again.`
- **CP-6:** Every page the tracker serves has a `<title>` ending ` - tracker18`, and its header's product name reads `tracker18`. No text the tracker itself writes on a page contains `tracker17`. Text the operator typed is shown as typed (request item 3).
- **CP-7:** Wherever a carried test stands for tracker18's own port, it uses `8018`, and wherever it stands for the product's name, it uses `tracker18`. That covers the address, start-message, page-title and page-header tests, among them `test_pages.py`'s header check and `test_unreadable_pages.py`'s name check. It also covers a port inside a deliberately wrong `Host` value whose point is "right port, wrong host": `localhost:8017` becomes `localhost:8018`. A port that stands for something other than the tracker's own, such as `127.0.0.1:9999` or a test's own free port, stays as it is. Each test keeps asserting what it asserted in tracker17's copy (request item 3).

### Every pointer leads to tracker18's own documents and files

These rules cover every docstring and every comment in the carried files and in every file this change adds under the product root (request item 2; NFDR QC-11).

- **CP-8:** A path in a docstring or a comment that names a file or folder of the product's code, tests or documents exists in tracker18's tree at the path given, read from the product root. A path the docstring or comment says it writes from the instance root is read from the instance root. No such path lies inside tracker17's copy, and none names a test module under `tests/e2e/`, since tracker18 holds none. A path the running tracker creates, `data/` and the files in it, describes behaviour. It is not a pointer, and this rule does not reach it.
- **CP-9:** No `CP-` identifier from tracker17's change specs survives in a carried file. A `CP-<n>` in a docstring or a comment names a rule this spec states, on code that realizes that rule or a test that checks it.
- **CP-10:** Each identifier in a docstring or a comment is one a tracker18 record states:
  - a requirement, data, constraint or acceptance identifier (`FR-`, `NFR-`, `DR-`, `C-`, `AC-`) has an entry of its own in tracker18's `docs/SRS.md`, or falls in a range or ID listed in its § 3.1 table. `FR-41` and `AC-21` are therefore not available;
  - a quality-rule identifier (`QC-`) has an entry in tracker18's `docs/nfdr.md`, or is in its carried list;
  - a design identifier (`RT-`, `SD-`, `OB-`, `SEC-`, `TS-`, `EX-`, `SM-`, `SF-`, `MO-`, `DC-`, `FT-`) has an entry or a seam row in tracker18's `docs/SDD.md`, or is in § 4's carried list;
  - an FDR identifier (`R-`, `PD-`, `OOS-`) has an entry in tracker18's `docs/fdr.md`, or is in its carried table;
  - an experience identifier (`UX-`) has an entry in tracker18's `docs/UXD.md`;
  - a review-note identifier (`RN-`) names a note that the tracker18 document the pointer names holds;
  - an identifier of any other kind names an item a tracker18 document states under it. A slice is the SDD's `S-<n>`. An identifier only one of tracker17's change units holds does not survive, such as a task `T14`, or a design note `D-6` or `P7`.
  In every case, the item the identifier names in tracker18's record is the one the pointer means. tracker18's SDD `S-8` is "Deleting, and renaming a project", so a carried "SDD § 6 S-8" meaning tracker17's unreadable-data slice does not survive as written.
- **CP-11:** A decision identifier written alone, `ADR-<n>`, names a record in tracker18's `docs/adr/`. The decision the pointer attributes to it is the one that record makes. A tracker17 record is written `tracker17's ADR-<n>`, the form ADR-0001 § *Names* gives, and only for a record ADR-0001 says binds tracker18: tracker17's ADR-0001, ADR-0004, ADR-0007, ADR-0008, ADR-0009, ADR-0013, ADR-0014, ADR-0015 and ADR-0016. A pointer to tracker17's ADR-0001 or ADR-0013 attributes to it only the part ADR-0001 says carries.

### The trace test reads tracker18's own documents (NFDR QC-11)

- **CP-12:** `tests/architecture/test_trace.py` reads the table under SDD § 4 TS-3 from tracker18's `docs/SDD.md` each time the suite runs, by its `Entry point` column, and fails when it reads no row (request item 4; NFDR QC-11).
- **CP-13:** The trace test treats a TS-3 row as landed when the file its `Entry point` names exists. On the tree this change lands, the landed rows are exactly the eleven whose entry point is `domain/<word>.py` for `projects`, `tasks`, `workflow`, `priorities`, `assignees`, `labels`, `due_dates`, `comments`, `filtering`, `sorting` and `summary`. For each landed row it fails when the entry point is missing, and when the entry's docstring does not name at least one SRS requirement, the `application/` and `web/` modules that take part, and the test modules that check the feature (NFDR QC-11).
- **CP-14:** For every landed entry docstring and every test module's docstring, the trace test fails on each of these (NFDR QC-11):
  - a named path that does not exist;
  - a named path inside tracker17's copy, written in any form, `../tracker17/…` included;
  - a requirement identifier that tracker18's SRS neither states in an entry of its own nor carries in its § 3.1 table.
  A carried identifier such as `FR-10` or `AC-15` passes. `FR-41` fails.
- **CP-15:** Every test module under `tests/` names in its docstring at least one requirement or acceptance criterion that CP-14 accepts (NFDR QC-11).

### Nothing is imported from tracker17's copy (NFDR QC-72; ADR-0007)

- **CP-16:** A new test module under `tests/architecture/` walks every Python module under the product root, `tests/` and `.behave/` included (request item 4; NFDR QC-72). It leaves out only files inside a `.venv` folder at the product root, inside `.behave/.venv`, and inside any `__pycache__` folder. It fails on each of these, naming the file and line:
  - any assignment to `sys.path`, or to a slice or item of it, and any call of a `sys.path` method;
  - a module loaded from a file path through `importlib`, such as `importlib.util.spec_from_file_location` or `importlib.machinery.SourceFileLoader`;
  - a string literal naming `tracker17` as a path segment: a literal with a part exactly `tracker17` when split at every `/` and `\`. `"products/tracker17"`, `"../tracker17/main.py"` and a bare `"tracker17"` are caught. `"tracker17's ADR-0014"` is not.
  It fails when it reads no module. Its docstring names a requirement CP-14 accepts.
- **CP-17:** The walk of CP-16 passes on the tree this change lands, itself included. So the carried `tests/conftest.py`, `tests/timed_run.py` and `tests/integration/test_timed_run.py` reach the product's modules, and the timed run's module, with no `sys.path` call and no `importlib` file load.

### The timed run (NFDR QC-48)

- **CP-18:** `python3 tests/timed_run.py`, run from the product root on the owner's machine, exits 0. It times the actions tracker17's timed run times, at the same volume, against requests addressed to `127.0.0.1:8018` (request item 5; NFDR QC-48).

### The Behave folder

- **CP-19:** Every file `.behave/` holds at the base keeps its content byte for byte. Beyond those files, `.behave/` holds only files that this change's QA step commits. It holds none of tracker17's `summary_due_on_date.feature`, `steps/summary_steps.py` or `tracker_program.py` (request item 6).
- **CP-20:** `.behave/features/` holds at least one feature file other than `browser.feature`, `command.feature` and `server.feature`, committed by this change's QA step. The close's `uv run --locked behave`, run inside `.behave/`, reports `passed` (request item 6; NFDR § 9, layers 6 and 7).

### The manifest, the lock and the floor (NFDR QC-39, QC-59)

- **CP-21:** The product's `pyproject.toml` declares `requires-python = ">=3.11"`, ruff `target-version = "py311"` and mypy `python_version = "3.11"`. Its `dev` group is exactly `mypy==2.4.0`, `pytest==9.1.1` and `ruff==0.16.10`, with no other entry: no Playwright and no Selenium (request item 7; NFDR QC-39, QC-59).
- **CP-22:** `uv.lock` beside it is committed, and `uv lock --check` from the product root exits 0 (request items 7 and 9; NFDR QC-39).
- **CP-23:** Version control ignores `data/`: `git check-ignore -q data/probe`, run from the product root, exits 0 (NFDR QC-47, carried; its test is `test_data_is_ignored_by_version_control` in `tests/integration/test_start.py`).

### The README

- **CP-24:** `README.md` holds none of the sentences "tracker18 is defined and not built yet", "None of the tracker's code has been written yet" and "The setup instructions are not here yet" (request item 8).
- **CP-25:** `README.md` has a heading `Starting the tracker again`. Its first fenced command block is these two lines, typed at the top of a copy (request item 8):
  ```
  cd products/tracker18
  python3 main.py
  ```
  Every address the section shows is `http://127.0.0.1:8018`, every path it shows is under `products/tracker18/`, and every line it quotes as printed by the tracker is the line tracker18 prints.
- **CP-26:** `README.md` has a heading `Setting saved data aside`. Its first fenced command block, run through `/bin/sh` at the top of a copy, moves `products/tracker18/data` into a new directory under `~/tracker18-set-aside/` named for the date and time, and deletes nothing. After it, the next start is empty (request item 8).
- **CP-27:** No sentence of `README.md` describes something the product does not hold when this change lands. That rules out the sentence saying `web/surface/` holds the design system's tokens, stylesheet, script and type families, and the sentence naming Selenium and the browsers the tests drive. No sentence is about the browsers the tests drive, their drivers, the end-to-end tests, the themes or the pause. The README may tell the reader to open the address in a browser (request, "What must not be weakened").

### The suite and the gates

- **CP-28:** With nothing else listening on `127.0.0.1:8018`, `uv run --locked pytest tests/` from the product root exits 0. The card's own `Test command:` exits 0 too, run from the change worktree's root as `project.md` gives it. `test_pins.py`, `test_behave_imports.py`, `test_trace.py` and CP-16's walk are among the passes (request item 9; NFDR § 10, the "Suite" column).
- **CP-29:** The carried `test_timed_summary_accepts_a_run_that_crosses_midnight` passes on every calendar day the suite is run. It keeps asserting what it asserts in tracker17's copy: either of the two days that bracket a request passes with that day's overdue and due-on rows, and a row that fits neither day fails.
- **CP-30:** The code passes NFDR QC-62's three gates from the product root, at the pinned versions: `ruff format --check .`, `ruff check .` and `mypy main.py errors.py domain application persistence web`. It also passes the Python compile gate NFDR § 9 names, `python3 -m compileall -q .`, run from the product root with exit 0 (NFDR QC-62; NFDR § 9, "Outside the layers").
- **CP-31:** `development-design` answers, in its own record, the review gates this change reaches: QC-12 (no part that no requirement pays for), QC-25, QC-26 and QC-27 (`persistence`, the saving contract and `web` arrive as tracker17's), QC-40 (no pinned version carries a known critical advisory where a free one is published), QC-41 (no secret) and QC-60 (the tracker and its tests run on Python 3.11) (NFDR QC-12, QC-25 to QC-27, QC-40, QC-41, QC-60).

---

## Examples

| Scenario | Expected behavior | Rule |
|---|---|---|
| `domain/projects.py` is compared with tracker17's, with docstrings removed from both | The two syntax trees are equal | CP-1, CP-2 |
| `web/pages.py` is compared the same way | Equal, except `PRODUCT_NAME = "tracker18"` and the ten title constants that end ` - tracker18` | CP-2 |
| `main.py` is compared the same way | Equal, except `ADDRESS = ("127.0.0.1", 8018)` | CP-2 |
| A new helper `domain/display.py` appears in this change | Fails CP-1: tracker17's `domain/` holds no such file | CP-1 |
| `web/style.css` is hashed beside tracker17's | The two hashes are equal | CP-3 |
| `python3 main.py` from the product root, port free | `The tracker is running. Open http://127.0.0.1:8018 in your browser. Saved data is kept at <product root>/data.` The tracker keeps serving | CP-4 |
| Something already listens on `127.0.0.1:8018` | Standard error: `The tracker didn't start, because something else is already using the address 127.0.0.1:8018. Stop that program, then start the tracker again.` Exit non-zero, no `data/` created | CP-5 |
| The Projects page is requested | Title `Projects - tracker18`, header product name `tracker18` | CP-6 |
| A project named `tracker17` is created | Its page title is `tracker17: Tasks - tracker18`. The operator's text is shown as typed | CP-6 |
| The carried `test_address.py` runs | It asserts the port is `8018`, and that `8018` is written once in `main.py` | CP-7 |
| A carried route test refuses `localhost:8017` as a wrong host | It refuses `localhost:8018` instead, still for the host name | CP-7 |
| A docstring in `domain/assignees.py` names `tests/e2e/test_people.py` | Not allowed: tracker18 holds no such file | CP-8 |
| A comment says the saved data is in `data/tracker.json` | Allowed: it describes where the running tracker writes | CP-8 |
| A test docstring reads "CP-102: the Assignees entry…" | Not allowed: CP-102 is tracker17's. Either drop it, or name a rule of this spec the test checks | CP-9 |
| A docstring names `FR-41` | Not allowed: tracker18's SRS does not carry FR-41 | CP-10 |
| A docstring names `SD-2` or `SM-3` | Allowed: tracker18's SDD carries SD-2 and states SM-3 | CP-10 |
| A test docstring names "SDD § 6 S-8" for the unreadable-data slice | Not allowed as written: tracker18's S-8 is deleting and renaming. Name the tracker18 item that means it, such as SRS AC-7 | CP-10 |
| A docstring in `web/pages.py` cites "design § 3 C, D-6" | Not allowed: D-6 is one of tracker17's change designs | CP-10 |
| A docstring in `web/routes.py` says "(ADR-0006)" for the last outcome travelling in the address | Not allowed: tracker18's ADR-0006 is the display choices. It must name the tracker17 record that carries that decision, in the form `tracker17's ADR-<n>` and only if ADR-0001 lists it | CP-11 |
| `domain/text.py` cites "ADR-0007" for the text counted once | Not allowed alone: tracker18's ADR-0007 is the copy rule. `tracker17's ADR-0007` is allowed | CP-11 |
| `docs/SDD.md`'s TS-3 table is read when the suite runs | Fifteen rows by `Entry point`. Eleven are landed. `domain/display.py`, `web/surface/tracker18.css` and `web/surface/fonts/README.md` do not exist, so their rows are not | CP-12, CP-13 |
| The TS-3 table's header is renamed so no row is read | The trace test fails | CP-12 |
| `domain/labels.py` is deleted | The trace test fails on a landed feature with no entry point | CP-13 |
| An entry docstring names `../tracker17/domain/projects.py` | The trace test fails, although the file exists on disk | CP-14 |
| A test module docstring names `FR-10 and AC-15` | Passes: both are in SRS § 3.1's carried ranges | CP-14 |
| A test module's docstring names no requirement | The trace test fails on it | CP-15 |
| `tests/conftest.py` holds `sys.path.insert(0, …)` | The walk fails, naming the file and line | CP-16, CP-17 |
| A test loads `tests/timed_run.py` with `importlib.util.spec_from_file_location` | The walk fails | CP-16, CP-17 |
| A module under `.behave/` holds `"products/tracker17/main.py"` | The walk fails | CP-16 |
| `.behave/.venv/` holds a third-party module that edits `sys.path` | Not read, so no failure | CP-16 |
| A docstring reads "tracker17's ADR-0014" | Not caught by the walk | CP-16 |
| `python3 tests/timed_run.py` from the product root | Exit 0, each timed action within 1 second at 1,000 tasks with 20 comments each | CP-18 |
| QA's step adds `features/projects.feature` and its steps | Allowed. The starter's files are unchanged | CP-19, CP-20 |
| tracker17's `summary_due_on_date.feature` is copied in | Not allowed | CP-19 |
| The close runs `uv run --locked behave` | Reports `passed`, with QA's feature among the scenarios run | CP-20 |
| The `dev` group also lists `selenium==4.x` | Fails CP-21 | CP-21 |
| `uv lock --check` from the product root | Exit 0 | CP-22 |
| `git check-ignore -q data/probe` from the product root | Exit 0 | CP-23 |
| The README is searched for "The setup instructions are not here yet" | Not found | CP-24 |
| The README's `Starting the tracker again` block is read | `cd products/tracker18` then `python3 main.py`. Every address shown is `http://127.0.0.1:8018` | CP-25 |
| The README's `Setting saved data aside` block runs in a copy with a scratch home | `products/tracker18/data` moves under `~/tracker18-set-aside/<date-time>/`, and the next start shows no projects | CP-26 |
| The README still says "The tests use pytest, with Selenium driving…" | Fails CP-27 | CP-27 |
| `uv run --locked pytest tests/` from the product root, 8018 free | Exit 0 | CP-28 |
| The card's `Test command:` from the worktree root | Exit 0 | CP-28 |
| The suite is run on 2026-11-18, when no fixture task is due that day | `test_timed_summary_accepts_a_run_that_crosses_midnight` passes, bare and linked | CP-29 |
| `ruff check .` from the product root, `.behave/` included | Exit 0 | CP-30 |
| `python3 -m compileall -q .` from the product root | Exit 0 | CP-30 |
| The design record is read | It answers QC-12, QC-25, QC-26, QC-27, QC-40, QC-41 and QC-60 by name | CP-31 |

---

## Verified Claims

Every command below ran on 2026-11-18, against base commit `c6e10b3`, in a fresh clone of the repository at that commit (`<scratch>`), unless the row says it ran on the main checkout. A running tracker17 process was listening on `127.0.0.1:8017` on that machine throughout. Nothing listened on `127.0.0.1:8018`.

| Claim | Verified by | What came back |
|---|---|---|
| Outside docstrings, the only constants in tracker17's carried parts that name `tracker17` or `8017` are `main.py`'s port and eleven strings in `web/pages.py` (CP-2) | An `ast` walk of every `.py` file in tracker17's `domain/`, `application/`, `persistence/`, `web/`, `errors.py` and `main.py`, skipping docstring nodes and listing every other string constant containing `tracker17` or `8017`, and every integer `8017` | `main.py:31` `8017`, and `web/pages.py` lines 68, 631, 1845, 2066, 2099, 2127, 2633, 2648, 2654, 2689 and 2960. Nothing else |
| tracker17's behaviour, which CP-2 keeps, passes tracker17's own suite at the base | `uv run --locked pytest tests/ -q` in `<scratch>/products/tracker17` | `c6e10b3`: 3433 passed, 2 skipped, 3 failed. The 3 are listed in the next two rows |
| `test_single_tracker.py::test_the_real_second_start_command_gets_the_refusal_and_not_the_address_line` needs the tracker's real address free (CP-28's condition) | That test by itself, then `lsof -nP -iTCP:8017 -sTCP:LISTEN` | `c6e10b3`: failed with "something else is already using the address 127.0.0.1:8017". A running tracker17 held 8017. It is the machine, not the code |
| `test_timed_run.py::test_timed_summary_accepts_a_run_that_crosses_midnight[bare]` and `[linked]` fail on the real date (CP-29) | Those tests by themselves, and a read of `tests/integration/test_timed_run.py` L3805-3806 and L4457-4497 | `c6e10b3`: both failed with "nothing changed in Due dates" at L3863. The test reads the machine's date (`_local_today`, L3805) and fails when the due-on count for today already equals the one it writes. The test file's last commit is `d7ee1d3` of 2026-11-14 |
| tracker17's QC-62 gates and the timed run pass at the base (CP-18, CP-30) | In `<scratch>/products/tracker17`: `uv run --locked ruff format --check .`, `uv run --locked ruff check .`, `uv run --locked mypy main.py errors.py domain application persistence web`, `python3 tests/timed_run.py` | "378 files already formatted"; "All checks passed!"; "Success: no issues found in 28 source files"; exit 0 |
| The copied trace test reads no feature word from tracker18's SDD (CP-12) | tracker17's `feature_words` reader, taken unmodified from its `test_trace.py`, run over tracker18's `docs/SDD.md` | `[]`. The TS-3 header is `\| PRD Core Feature \| Entry point \| SRS requirements \|`, with no `Feature word` column |
| The copied path check passes a path into tracker17's copy (CP-14) | tracker17's `missing_paths`, run on "See ../tracker17/domain/projects.py." with tracker18's product root | `[]`: reported as existing |
| The copied requirement check refuses carried identifiers (CP-14) | tracker17's `unknown_requirements` over tracker18's `docs/SRS.md` for `FR-10 FR-41 AC-15 AC-22 NFR-9` | `['FR-10', 'FR-41', 'AC-15']`. FR-10 and AC-15 are carried by § 3.1's table (`docs/SRS.md` L105, L109), and the copied check reads only entry lines |
| The carried test code holds the import-path forms CP-16 refuses (CP-17) | `grep -rnE 'sys\.path\|importlib\|spec_from_file' --include='*.py'` in tracker17's copy | `tests/conftest.py:49` `sys.path.insert`; `tests/timed_run.py:77` `sys.path.insert`; `tests/integration/test_timed_run.py:20`, `:49`, `:51` `importlib.util` |
| The Behave starter at the base holds none of CP-16's forms (CP-16, CP-19) | An `ast` walk of every `.py` file under tracker18's `.behave/` outside `.venv`, run on the main checkout | 8 modules read, 0 sites |
| The Behave starter passes the Ruff gates under the settings CP-21 fixes (CP-30) | `uv run --locked ruff format --check` and `ruff check` with tracker17's `pyproject.toml` (line length 100, `py311`) over tracker18's `.behave/` | "9 files already formatted"; "All checks passed!" |
| The starter's manifest and lock are tracker17's `.behave/` ones (CP-19, CP-28) | `diff` and `cmp` of tracker18's and tracker17's `.behave/pyproject.toml` and `.behave/uv.lock`, run on the main checkout | Identical, both |
| With CP-21's manifest, the lock resolves and the copied pins and Behave-import tests pass against the starter (CP-21, CP-22, CP-28) | In `<scratch>/products/tracker18`: tracker17's carried parts and its `tests/unit`, `tests/integration`, `tests/architecture`, `conftest.py`, `fakes.py` and `timed_run.py` copied in, the frame's placeholder test removed, `pyproject.toml` set as CP-21 says; then `uv lock`, `uv lock --check`, and `uv run --locked pytest tests/architecture/test_pins.py tests/architecture/test_behave_imports.py` | "Resolved 14 packages"; `--check` exit 0; 53 passed |
| On that tree, before any change to fit tracker18, the copied suite fails in four places only (CP-12 to CP-15, CP-23 to CP-26, CP-28, CP-29) | `uv run --locked pytest tests/ -q` in the same tree | 3411 passed, 2 skipped, 25 failed: 18 in `test_trace.py`; 4 in `test_start.py` (both README headings, the set-aside commands, `test_data_is_ignored_by_version_control`); the two midnight cases; and the real-address test, on 8017 |
| The frame's placeholder test fails the copied trace test (Locked Answer 2) | The base's `tests/unit/test_the_harness_runs.py` put back in that tree, then `test_trace.py::test_every_test_module_names_a_requirement_or_acceptance_criterion` | Failed, listing `tests/unit/test_the_harness_runs.py` |
| tracker18's `.gitignore` does not ignore `data/` (CP-23) | A read of `products/tracker18/.gitignore` at the base; tracker17's ends with `data/` | No `data/` line |
| tracker18's ADR-0006 and ADR-0007 decide other things than tracker17's records of those numbers. tracker17's carried code cites tracker17's ADR-0006 to ADR-0010 bare (CP-11) | `grep -rnE 'ADR-00(06\|07\|08\|09\|10)'` over tracker17's carried files; tracker18's `docs/adr/README.md` | `domain/text.py:1` ADR-0007; `persistence/location_use.py:8` ADR-0009; `web/routes.py:585`, `:603` ADR-0006; tests cite ADR-0006, ADR-0008, ADR-0010. tracker18's ADR-0006 is the display choices, and its ADR-0007 is the copy rule |
| tracker17's carried files also cite slice and change-design identifiers whose meaning is tracker17's (CP-10) | `grep -rnE '\b(S\|D)-[0-9]+\b'` over tracker17's carried files, and tracker18's `docs/SDD.md` § 6 headings | `web/pages.py:200` D-6; `tests/integration/test_move_pages.py:238` P7, D-7; `test_unreadable_routes.py:4` and `test_unreadable_pages.py:4` "SDD § 6 S-8", meaning tracker17's unreadable-data slice. tracker18's S-8 is "Deleting, and renaming a project" (`docs/SDD.md` L1116) |
| Every design identifier in tracker17's carried files is one tracker18's SDD states (CP-10) | The distinct `RT-`, `SD-`, `OB-`, `SEC-`, `TS-`, `EX-`, `SM-` identifiers in those files, against tracker18's `docs/SDD.md` entries, seam table and § 4 carried list (L280-285) | EX-4, EX-5, EX-14, OB-1, OB-3, RT-6, RT-8, RT-10, SD-2, SD-5, SEC-2, SEC-4, TS-2, TS-5 and TS-6 are in the carried list. SM-3, SM-5 and SM-7 are seam rows. TS-3 and TS-4 are entries |
| tracker18's record holds no `CP-` rule of its own (the numbering below) | `grep -rhoE 'CP-[0-9]+'` over the product and `system/projects/tracker18/`, run on the main checkout | Only a blind review quoting tracker17's numbers. No sealed tracker18 change spec exists, so this spec starts at CP-1 |

**Language rendering:** no rule pins output that renders a language-level fact. Every pinned output, the start line, the refusal line, the titles and the README blocks, is product-chosen. CP-2's "docstring" is what Python takes as one, and no rendering of it is pinned.

---

## Out of Scope

- **The written setup instructions and their fresh-clone test** — the next station of the same seed, `tracker18 · nemawashi · 2026-11-17_carry-tracker17-and-run-it-on-its-own-address`, item 2, `setup-instructions`. FDR R-11, R-136 to R-142, R-200 and R-201 bind the README this change edits, and the request rules them out in its words: "Not in this change: the written setup instructions and their fresh-clone test". Today the README at the base holds none of them (`products/tracker18/README.md` L7). Parked as a record gap.
- **The theme and pause sentences in the instructions** (FDR R-137) — the request rules them out: "The README holds only what exists now". The carried code saves no display choice (tracker17's `persistence/saved_data.py` L28-31). Parked as a record gap. No seed holds it yet.
- **The four-browser end-to-end suite** — `tests/e2e/`, `tests/e2e/fetch_drivers.py`, the network-off run, the Selenium pin in the `dev` group (NFDR QC-39's restated suite set; ADR-0005), and the layer-5 and `tests/e2e/` checks of QC-74, QC-76, QC-79, QC-80 and QC-82 to QC-85. These go to `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`. The request rules them out: "the four-browser suite, `tests/e2e/` and the network-off run", and "Playwright, the e2e tests and the Selenium pin stay out of the product's own `pyproject.toml`". So does naming the end-to-end test modules in the `domain/` entry docstrings, which QC-11 asks for once they exist. Parked as a record gap.
- **The surface** — tokens, `tracker18.css`, `motion.js` and the fonts. Also serving `/surface/<path>` in both states (NFDR QC-7 and QC-23 as restated; QC-75), the page policy that allows one script (NFDR QC-34 restated; SDD § 4 SEC-3), and QC-1's sixth part with QC-65 to QC-71, QC-73, QC-77 and QC-78. So too the trace test reading a CSS file's opening comment and the fonts README (QC-11's surface rows), and FDR R-143, R-144, R-178 to R-184 and PD-18. These go to `tracker18 · nemawashi · 2026-11-17_put-the-design-system-on-every-page`. The request rules them out: "tracker17's rules and look stay as they are", item 1's syntax-tree identity, and "Not in this change: … tokens, fonts, the stylesheet and `motion.js`". The carried code does otherwise: it serves `/style.css` (tracker17's `web/routes.py` L155, L384), links it from every page (`web/pages.py` L72, L492), and sends `default-src 'self'; script-src 'none'; form-action 'self'; frame-ancestors 'none'` (`web/routes.py` L59). Parked as a record gap.
- **The stage and the slabs** (FDR R-147 to R-151; SDD § 3 `SM-8`) — `tracker18 · nemawashi · 2026-11-17_draw-the-board-as-slabs-on-the-stage`. The request rules them out: "Not in this change: … the stage and slabs". Parked with the surface's record gap.
- **The display choices, the pause and the themes** — `domain/display.py` and the two actions (SDD § 3), the two saved fields (FDR R-29 restated, R-185 to R-192; NFDR QC-46's two added fields), the unreadable-data page's display rules (R-193 to R-197; QC-81), the pause control and motion (R-152 to R-171), and the two themes (R-172 to R-177; PD-21). These go to SDD slices `long-motion-and-pause` and `two-themes`, which no seed holds yet. The request rules them out: "no change to behaviour". The carried code holds no display choice (tracker17's `persistence/saved_data.py` L28-31) and draws no pause or theme control. Parked as a record gap.
- **The owner's side-by-side check, SRS AC-22** (FDR R-133, R-135) — item 10 of the station `tracker18 · shukuba · 2026-11-18_carry-the-code`, run by the owner after this change seals. No test here starts tracker17, because CP-16's walk refuses a string naming `tracker17` as a path segment.
- **tracker17's own copy.** The midnight defect CP-29 fixes in tracker18's copy stays in `products/tracker17/tests/integration/test_timed_run.py`. tracker17 is kept as a finished record, and nothing in its copy changes here.
- **Any change to a tracker17 rule or to its look**, in either copy.

---

## Locked Answers (the divergence record — self-review 2026-11-18)

- **Gap 1 — the README's two sentences on things that do not exist yet go now (b):** CP-27 removes the `web/surface/` sentence and the Selenium sentence in this change. The seed had placed that removal in `setup-instructions`. *Why:* this request's "What must not be weakened" says "The README holds only what exists now, and no text about the browsers the tests drive". After this change lands, both sentences would be false. Removing them is reversible and adds nothing. `setup-instructions` will then find them already gone, which shortens its bar and breaks none of it.
- **Gap 2 — the frame's placeholder test is removed (b, f):** `tests/unit/test_the_harness_runs.py` at the base does not survive the change. What it asserts, that the suite imports the product's own module, every carried test asserts by importing the product. *Why:* its docstring says "Delete it once this product has a real test". Kept, it fails CP-15: run against the copied trace test, it was listed as naming no requirement (Verified Claims).
- **Gap 3 — `data/` is ignored (e):** CP-23 states NFDR QC-47, which the request does not name. *Why:* QC-47 is carried, and its test `test_data_is_ignored_by_version_control` is in the carried `test_start.py`. tracker18's `.gitignore` lacks the line, so item 9's suite cannot pass without it (Verified Claims).
- **Gap 4 — the Ruff, mypy and compile gates (e):** CP-30 states NFDR QC-62's three gates and the compile gate of NFDR § 9, which the request does not name. *Why:* § 10 gates QC-62 at the suite. § 9 applies the Python packet's two gates, compile and suite, and this change adds every module those gates read. All four pass on tracker17's carried code, and the starter passes Ruff (Verified Claims).
- **Gap 5 — the suite under the card's `Test command:` (e):** CP-28 adds the card's command from the worktree root to item 9's product-root command. *Why:* NFDR § 10 defines the suite gate as the card's `Test command:`, which runs from the change worktree's root. Removing the `sys.path` shim (CP-17) changes how the tests find the product, so both starting places must be shown.
- **Gap 6 — QC-11's clauses, in full (e):** CP-12 to CP-15 state NFDR QC-11's checks beyond item 4's words: fail when no row is read, fail on a path inside tracker17's copy, and accept a § 3.1-carried identifier. *Why:* item 4 says "as NFDR QC-11 states". The copied test reads a column tracker18's SDD does not have, accepts a path into tracker17's copy, and refuses carried identifiers (Verified Claims).
- **Gap 7 — the design-stage review gates (e):** CP-31 names QC-12, QC-25, QC-26, QC-27, QC-40, QC-41 and QC-60. *Why:* each is a carried or restated review at `development-design`, triggered by a change that adds `persistence`, the saving contract or `web`, adds test dependencies, or adds code to run on Python 3.11. This change does all of these.
- **Gap 8 — which checks this change owes (b):** the surface's, the display choices' and the end-to-end layer's checks are handed on, not stated as rules here. That covers QC-1's sixth part, QC-7, QC-23 and QC-34 as restated, QC-39's Selenium half, QC-46's two fields, and QC-65 to QC-85. *Why:* none is required of this change. SDD § 6 says screens arrive in steps, and § 8 divides a slice's *Reached when* across its seeds. The Principal PM cut `first-board`'s surface, board and suite shares into the three unpicked seeds the Out of Scope names. The NFDR ties a new surface check to the slice or change that first builds what it checks (§ 9, "layer 6 is written … with the change that first builds what it checks"; QC-65 and QC-84 "once … has landed"). This change builds none of it, and the request rules the look's change out. What QC-7, QC-11, QC-39 and QC-46 check of the carried code still binds: their carried tests are in the suite CP-28 runs.
- **Gap 9 — how a decision pointer is written (b):** CP-11 has a bare `ADR-<n>` mean tracker18's record, and a carried tracker17 record written `tracker17's ADR-<n>`. *Why:* tracker18's ADR-0001 § *Names* fixes that form for tracker18's documents. Existence alone would let tracker17's bare "ADR-0006" and "ADR-0007" pass while pointing at tracker18's display-choice and copy records (Verified Claims). The form names a record tracker18's `docs/adr/` states as binding it, which is what item 2 asks.
- **Gap 10 — review notes and task identifiers (b):** CP-10's last line covers `RN-` and tracker17's `T<n>` task identifiers, which item 2's list does not name. *Why:* item 2 opens with "Every pointer … names tracker18's own documents and files". tracker17's `RN-65` and `T14` lead into tracker17's records. The stricter reading is reversible and costs only docstring words.
- **Gap 11 — the CP series and tracker17's numbers (b):** this spec starts at CP-1, and CP-9 removes every tracker17 `CP-` from the carried files. *Why:* tracker18's record holds no rule of its own (Verified Claims), and the series is the project's. tracker17's numbers run to CP-8xx, so this spec's CP-1 to CP-31 collide with tracker17 numbers. A tracker17 citation left in place would then read as a rule of this spec. CP-9 lets a carried file cite this spec only where the site realizes or checks that rule.
- **Gap 12 — paths the running tracker writes are not pointers (b):** CP-8 leaves `data/` and its files out. *Why:* they describe where the tracker saves, which is behaviour (SDD § 4 RT-12), and they do not exist in a fresh tree. Holding them to "exists" would make a true sentence about saving fail.
- **Gap 13 — the walk's scope and its path-segment test (b):** CP-16 leaves out virtual environments and `__pycache__`, and reads "names `tracker17` as a path segment" as a part exactly `tracker17` after splitting at `/` and `\`. *Why:* a virtual environment holds third-party modules that edit `sys.path`, and they are not tracker18's. Reading them would fail the walk on the tree it must pass. Splitting into parts catches `products/tracker18/../tracker17`-style strings and a bare `"tracker17"` joined into a path. It also lets CP-11's `tracker17's ADR-<n>` stand, which an anywhere-substring rule would refuse.
- **Gap 14 — the midnight test is fixed in tracker18's copy (b):** CP-29 makes the carried test pass on every day, beyond "change them only to fit tracker18". *Why:* it fails on 2026-11-18 at the base, because it reads the machine's date (Verified Claims). Carried as it is, item 9's suite is red on such days. It is a small defect found while walking, so it is fixed on this branch (`<CORE>/doctrine/governance/found_while_walking.md` § *The rule*, clause 1). It is a test-only change, and CP-2 keeps the product code's syntax tree. The fix keeps what the test asserts, and only its dependence on the real date goes.
- **Gap 15 — a test's own port moves to 8018 (b):** CP-7 moves the port wherever a carried test stands for the tracker's own address, the "right port, wrong host" cases included. *Why:* item 3 names the address tests. A `localhost:8017` refusal tests the host name only while 8017 is the tracker's port, so keeping it would quietly change what the test checks.
- **Gap 16 — the starter's files are kept byte for byte (b):** CP-19 reads "keeps the Behave starter" as every starter file unchanged, with QA's files added beside them. *Why:* the station says `.behave/` holds "the Behave starter the launch installs … and beyond them only scenarios the QA step wrote". The starter's browser way in is a helper QA's own steps call, so QA needs no edit to a starter file. The copied pins and Behave tests pass against the starter as it stands (Verified Claims).
- **Gap 17 — the real-address test needs 8018 free (b):** CP-28 states its condition, nothing else listening on `127.0.0.1:8018`. *Why:* `test_the_real_second_start_command_gets_the_refusal_and_not_the_address_line` starts the tracker on its real address. On tracker17 it failed only because a running tracker17 held 8017 (Verified Claims). For tracker18 the same holds for 8018, and the owner's AC-22 check runs tracker18 there only after the seal.
