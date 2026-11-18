# Tech Lead instruction — 2026-11-18_carry-tracker17-code: carry tracker17's tracker into tracker18, running on 8018

**Category:** feature
**Behaviour:** changing
**Language resolution:** Python — step 1, `project.md` `Languages:` — packet README.md opened, and its concern files read; JavaScript — step 1, `project.md` `Languages:` — packet README.md opened; it binds no file here, because the change writes no `.js`, `.mjs` or `.cjs` file and `web/surface/` stays as at the base
**Product root:** `products/tracker18` — every path below is relative to it, unless it begins `products/`.
**Scope:** Copy tracker17's four Python parts, `errors.py`, `main.py` and its unit, integration and architecture tests into tracker18, fit them to port 8018, the name `tracker18` and tracker18's own documents, make the lock and the 3.11 floor, and fix the midnight test.

---

## Project layout

```
products/tracker18/
  .gitignore                       ← modified (adds data/)
  README.md                        ← modified (words from change_text.md)
  pyproject.toml                   ← modified
  uv.lock                          ← new
  errors.py                        ← modified (replaced by tracker17's)
  main.py                          ← modified (replaced by tracker17's, port 8018)
  domain/                          ← new (15 .py files, tracker17's paths)
  application/                     ← new (3 .py files)
  persistence/                     ← new (3 .py files)
  web/
    __init__.py, pages.py, routes.py, ...   ← new (4 .py files, tracker17's paths)
    style.css                      ← new (byte copy)
    surface/                       ← untouched
  tests/                           (no __init__.py anywhere — `tests` is a namespace package)
    conftest.py                    ← modified (shim removed)
    fakes.py                       ← new
    timed_run.py                   ← new
    unit/test_the_harness_runs.py  ← removed
    unit/*.py                      ← new (17 modules)
    integration/*.py               ← new (56 modules, timed-run test included)
    architecture/*.py              ← new (8 carried + test_copy_stands_alone.py)
  .behave/                         ← untouched
```

`tests/architecture/.gitkeep` and `tests/e2e/.gitkeep` are left as they are. Parts table `docs/SDD.md` § 3: every carried module lands where the table's `Lives in` puts it (the product root unit). The only new logic is test code, owned by no part, and sits under `tests/` (design § 2, *Placement*).

## TL Review Notes

Decisions that diverged from `change_design.md` / `change_spec.md` (each with its reason):

- **Reordered:** the manifest and lock (sub-job G) with the conftest edit (J) come first, as Task 1. The card's `Test command:` runs `uv run --locked`, and the base holds no `uv.lock` beside this product's manifest, so no later task's gate can run until the lock exists. Design § 3 lets G start in parallel, so the order is within its edges.
- **Atomic task:** G and J's conftest edit are one task (Task 1), as design § 3's atomic-landing edge requires. That task carries no `fakes.py`: it imports `application` and `domain`, which Tasks 3 and 4 make, so `fakes.py` is carried in Task 10 with the unit tests that use it.
- **Placement of one removal moved:** design J removes the frame's `tests/unit/test_the_harness_runs.py` with the test support. Removing it in Task 1 leaves a suite that collects nothing, and pytest exits 5 on that, so no gate could pass. It is removed in Task 10, the first task that brings real tests. The trace test's check that every test module names a requirement runs only from Task 16, so the placeholder is gone before it matters.
- **Task split:** design sub-job K (all the unit and integration tests) is Tasks 10 and 11, one per test layer. Sub-job L is Tasks 12 and 13: carrying the timed run, then handing it its clock and day. Sub-job M is Tasks 14 to 16: the carried modules, the rewired trace test, and the QC-72 walk. Each pair is separate work with its own subject.
- **Shape — review-verified for the parts:** Tasks 2 to 7 are written in the review-verified shape. Design § 5 R-1 says no suite file can hold the syntax-tree comparison (it must name tracker17's copy, which CP-16's walk refuses), and the tests that exercise these modules arrive in Tasks 10 and 11. Their criteria are the comparison's results, so the gate stays falsifiable.
- **Shape — already green:** Tasks 10, 11, 12 and 14 copy tests whose subject an earlier task has landed, so no test of them can go red. Each says so with a `Reason:`, and none is ordered to manufacture a red.
- **Behaviour locked (M's leftovers):** design M depends on every docstring being re-pointed, but the sweep that finds a missed one is Task 15's. Where that sweep, or Task 16's walk, reports a file an earlier task owned, the same task corrects that file's docstring, comment or string. Nothing in the file but a docstring, a comment or an offending string changes, so CP-2 holds. The alternative, a red that only a later task can fix, would hold the chain.
- **Behaviour locked (the port in the README tests):** the README's two sections (Task 9) and the tests that read them (Task 11) agree on the start commands only through CP-25 and CP-26's text. Task 11 pins every address to `http://127.0.0.1:8018`, as design § 5 says.
- **Hints carried:** every design § 4 hint is carried into the task for its sub-job. Hints for B to F are the one comparison command, written once in Task 2 and cited by Tasks 3 to 7. Dropped: none.
- **Layer and fakes:** design § 5 states both for every test row; they are carried. Where § 5 says `none`, the behaviour says `none`.
- **Gate:** every gate runs with nothing listening on `127.0.0.1:8018` (CP-28). A running tracker18 makes the real-address test in Task 11 fail on the machine, not on the code.

## Gate environment inputs

```json
{
  "languages": {"declared": ["python", "javascript"], "invoked": null},
  "ci": {"finding": "none",
         "inventory": "git ls-files, filtered for CI configuration names (.github/workflows, .gitlab-ci, .circleci, azure-pipelines, Jenkinsfile, .travis, .buildkite, .drone, bitbucket-pipelines, .woodpecker) — returned only .github/ISSUE_TEMPLATE/*, which configure issue forms, and no workflow, pipeline or runner file"},
  "decisions": {"override": null, "amd64": null},
  "candidates": [],
  "guest": null
}
```

---

### Task 1: The manifest, the lock and the import path (`pyproject.toml`, `uv.lock`, `tests/conftest.py`)

**Dependencies:** None

**What to build:** Make the manifest fit CP-21 and CP-17's import seam, make the lock, and carry tracker17's `tests/conftest.py` without its `sys.path` line. In `pyproject.toml`: `requires-python = ">=3.11"`, ruff `target-version = "py311"`, mypy `python_version = "3.11"`, the `dev` group exactly `mypy==2.4.0`, `pytest==9.1.1` and `ruff==0.16.10` (no Playwright, no Selenium), and `pythonpath = ["."]` beside `testpaths` under `[tool.pytest.ini_options]`. Update the file's comments so they no longer say "floors, not pins" (tracker17's comment about exact pins is the model). Then run `uv lock` from the product root and commit both files together. Carry tracker17's `tests/conftest.py` with the `sys.path.insert` line (and the now-unused `sys` import and path constant, if nothing else uses them) removed, its docstring sentence on the shim saying that pytest takes the import path from `pyproject.toml`, and its other pointers re-pointed to tracker18's documents (CP-8 to CP-11). `tests/` holds no `__init__.py`.

#### Deliverables verified by review (no test asserts these — the gate is the diff)

- `pyproject.toml` floor and targets — reads `requires-python = ">=3.11"`, ruff `py311`, mypy `3.11` (CP-21)
- `pyproject.toml` `dev` group — exactly the three pinned entries above and no fourth (CP-21)
- `pyproject.toml` — holds `pythonpath = ["."]` under `[tool.pytest.ini_options]`
- `uv.lock` — committed beside it; `uv lock --check` run from the product root exits 0 (CP-22)
- `tests/conftest.py` — holds no `sys.path` use of any kind (`git grep -n "sys.path" -- tests/conftest.py` prints nothing), and every pointer in its docstring and comments names a file that exists
- the frame's `tests/unit/test_the_harness_runs.py` — still present, and still passes from both starting places through the new import path

#### Implement

Verified by review — no test.

#### Verification gate

Run, from the worktree root: `uv run --locked --project products/tracker18 pytest products/tracker18/tests/`. Pass: exit 0 (the frame's one test passes), and the same run from `products/tracker18` as `uv run --locked pytest tests/` exits 0. `uv lock --check` from the product root exits 0.

---

### Task 2: `errors.py` (`errors.py`)

**Dependencies:** None

**What to build:** Replace the frame's `errors.py` with tracker17's, with the docstring re-pointed at tracker18's documents. The base class stays `AppError`.

**The identity comparison (R-1), used by Tasks 2 to 7.** It is run outside the product tree. Make a scratch directory with `mktemp -d`, write the script below into it, and run it from the worktree root; remove the scratch directory afterwards with `rm -rf` in a command of its own. It passes with exactly CP-2's two exceptions: it prints `DIFF` only for `main.py` and `web/pages.py`, and `SAME` for every other file it names.

```
SCRATCH="$(mktemp -d)"
```

```
cat > "$SCRATCH/identity.py" <<'PY'
import ast
import sys
from pathlib import Path

old_root, new_root = Path(sys.argv[1]), Path(sys.argv[2])


def bare(path):
    tree = ast.parse(path.read_text(encoding="utf-8"))
    for node in ast.walk(tree):
        if isinstance(node, (ast.Module, ast.ClassDef, ast.FunctionDef, ast.AsyncFunctionDef)):
            first = node.body[0] if node.body else None
            if (
                isinstance(first, ast.Expr)
                and isinstance(first.value, ast.Constant)
                and isinstance(first.value.value, str)
            ):
                node.body = node.body[1:]
    return ast.dump(tree, include_attributes=False)


def py_files(root, arg):
    base = root / arg
    return sorted(base.rglob("*.py")) if base.is_dir() else [base]


status = 0
for arg in sys.argv[3:]:
    old = {p.relative_to(old_root) for p in py_files(old_root, arg)}
    new = {p.relative_to(new_root) for p in py_files(new_root, arg)}
    for rel in sorted(old ^ new):
        print("ONLY-ONE-SIDE", rel)
        status = 1
    for rel in sorted(old & new):
        print("SAME" if bare(old_root / rel) == bare(new_root / rel) else "DIFF", rel)
sys.exit(status)
PY
```

```
python3 -I "$SCRATCH/identity.py" products/tracker17 products/tracker18 errors.py
```

```
rm -rf "$SCRATCH"
```

#### Deliverables verified by review (no test asserts these — the gate is the diff)

- `errors.py` — prints `SAME errors.py` from the comparison above (CP-1, CP-2)
- `errors.py` docstring — names no tracker17 `CP-` number and no path or identifier that tracker18's records do not state (CP-8 to CP-11)

#### Implement

Verified by review — no test.

#### Verification gate

Run `uv run --locked --project products/tracker18 pytest products/tracker18/tests/` from the worktree root. Pass: exit 0, and every criterion above is met.

---

### Task 3: `domain/` (`domain/`)

**Dependencies:** Task 2 (every part imports `errors.py`)

**What to build:** Copy tracker17's 15 `domain/` modules at the same paths, byte for byte, then edit only docstrings and comments, re-pointing every pointer at tracker18's own records (CP-8 to CP-11). The eleven TS-3 entry modules (`projects`, `tasks`, `workflow`, `priorities`, `assignees`, `labels`, `due_dates`, `comments`, `filtering`, `sorting`, `summary`) name tracker18's SRS requirements and its own `application/`, `web/` and `tests/` files, and no `tests/e2e/` module (CP-13). Docstrings that cited tracker17's bare `ADR-0007` (`domain/text.py`) become `tracker17's ADR-0007` (CP-11).

# Hint: Copy the files, then edit only docstrings and comments. To check CP-2, compare `ast.dump` of tracker17's file and the copy after removing each docstring node — the comparison in Task 2, run outside the product tree. Do not commit a check that names tracker17's copy. The sweep Task 15 adds lists every stale pointer; until it exists, search the copied files for `CP-`, `tests/e2e`, `D-`, `P<n>`, `T<n>` and bare `ADR-` by hand.

#### Deliverables verified by review (no test asserts these — the gate is the diff)

- `domain/` — the comparison prints `SAME` for each of the 15 files and no `ONLY-ONE-SIDE` line: `python3 -I "$SCRATCH/identity.py" products/tracker17 products/tracker18 domain` (CP-1, CP-2)
- every docstring and comment — holds no tracker17 `CP-` number (CP-9); no path that is missing from tracker18's tree or lies in tracker17's copy (CP-8); no identifier that tracker18's SRS, NFDR, SDD, FDR or UXD does not state (CP-10); no bare `ADR-<n>` for a tracker17 decision (CP-11)
- the eleven entry modules — each names a requirement tracker18's SRS states or carries, an `application/` module, a `web/` module and a `tests/` module, all of which exist once the later tasks land (CP-13)

#### Implement

Verified by review — no test.

#### Verification gate

Run `uv run --locked --project products/tracker18 pytest products/tracker18/tests/` from the worktree root. Pass: exit 0, no new failures, and every criterion above is met.

---

### Task 4: `application/` (`application/`)

**Dependencies:** Task 3

**What to build:** Copy tracker17's 3 `application/` modules, `application/contracts.py` (the saving contract) included, and re-point their docstrings and comments. Same syntax tree (CP-2).

# Hint: As Task 3.

#### Deliverables verified by review (no test asserts these — the gate is the diff)

- `application/` — the comparison (Task 2's command with `application` as the last argument) prints `SAME` for each file and no `ONLY-ONE-SIDE` line (CP-1, CP-2)
- every docstring and comment — meets the same four pointer checks as Task 3 (CP-8 to CP-11)

#### Implement

Verified by review — no test.

#### Verification gate

Run the card's test command from the worktree root. Pass: exit 0, no new failures, and every criterion above is met.

---

### Task 5: `persistence/` (`persistence/`)

**Dependencies:** Task 3

**What to build:** Copy tracker17's 3 `persistence/` modules and re-point them. `persistence/location_use.py`'s bare "ADR-0009" becomes "tracker17's ADR-0009" (CP-11). Same syntax tree (CP-2).

# Hint: As Task 3.

#### Deliverables verified by review (no test asserts these — the gate is the diff)

- `persistence/` — the comparison prints `SAME` for each file and no `ONLY-ONE-SIDE` line (CP-1, CP-2)
- `persistence/location_use.py` — reads `tracker17's ADR-0009`, and every other pointer meets Task 3's four checks (CP-8 to CP-11)

#### Implement

Verified by review — no test.

#### Verification gate

Run the card's test command from the worktree root. Pass: exit 0, no new failures, and every criterion above is met.

---

### Task 6: `web/` (`web/`)

**Dependencies:** Task 4

**What to build:** Copy tracker17's 4 `web/` modules and `web/style.css`. In `web/pages.py`, change the eleven constants that read `tracker17` to read `tracker18`: `PRODUCT_NAME` and the ten title constants, at tracker17's lines 68, 631, 1845, 2066, 2099, 2127, 2633, 2648, 2654, 2689 and 2960. Nothing else in a constant changes. Re-point docstrings and comments, `web/routes.py`'s two bare "ADR-0006" among them (CP-11). `web/surface/` is not touched.

# Hint: As Task 3. Copy `style.css` with a byte copy (`cp`), never through a text round trip.

#### Deliverables verified by review (no test asserts these — the gate is the diff)

- `web/` — the comparison (`web` as the last argument) prints `SAME` for `web/__init__.py`-and-the-rest except `DIFF web/pages.py`, and no `ONLY-ONE-SIDE` line; the one difference is exactly the eleven constants, each differing from tracker17's only by `tracker17` → `tracker18` (CP-1, CP-2)
- `web/style.css` — `cmp products/tracker17/web/style.css products/tracker18/web/style.css` prints nothing (CP-3)
- `web/pages.py` and `web/routes.py` — no pointer fails Task 3's four checks, and `web/routes.py` holds no bare `ADR-0006` for a tracker17 decision (CP-8 to CP-11)
- `web/surface/` — `git diff "$(git merge-base main HEAD)" -- products/tracker18/web/surface` prints nothing

#### Implement

Verified by review — no test.

#### Verification gate

Run the card's test command from the worktree root. Pass: exit 0, no new failures, and every criterion above is met.

---

### Task 7: `main.py` (`main.py`)

**Dependencies:** Tasks 4, 5, 6

**What to build:** Copy tracker17's `main.py`, set `ADDRESS = ("127.0.0.1", 8018)` and nothing else in code, and re-point its docstring (CP-2's first exception).

# Hint: As Task 3, with the one `ADDRESS` value changed.

#### Deliverables verified by review (no test asserts these — the gate is the diff)

- `main.py` — the comparison prints `DIFF main.py` whose only difference is the port in `ADDRESS` (compare the two trees' `ast.dump` of that one assignment by hand) (CP-2)
- `main.py` docstring — meets Task 3's four pointer checks (CP-8 to CP-11)
- `python3 main.py` run from the product root with 8018 free — prints the start line CP-4 states and keeps serving until stopped with Ctrl-C

#### Implement

Verified by review — no test.

#### Verification gate

Run the card's test command from the worktree root. Pass: exit 0, no new failures, and every criterion above is met. With the tracker now complete, the change's QA scenarios under `.behave/` pass from `.behave/` with `uv run --locked behave` (run through the gate tool at the close, not here).

---

### Task 8: `.gitignore` (`.gitignore`)

**Dependencies:** None

**What to build:** Add a `data/` line to the product's `.gitignore`.

#### Deliverables verified by review (no test asserts these — the gate is the diff)

- `.gitignore` — `git check-ignore -q data/probe` run from the product root exits 0 (CP-23). The carried test of it arrives in Task 11

#### Implement

Verified by review — no test.

#### Verification gate

Run the card's test command from the worktree root. Pass: exit 0, no new failures, and the command above exits 0.

---

### Task 9: `README.md` (`README.md`)

**Dependencies:** None

**What to build:** Update the README as the Content Editor's `change_text.md` in this change folder gives it, verbatim: remove the sentences "tracker18 is defined and not built yet", "None of the tracker's code has been written yet" and "The setup instructions are not here yet", the `web/surface/` sentence and the Selenium sentence, and add the two sections `Starting the tracker again` and `Setting saved data aside`. Place the words as written; a string that cannot be placed as written goes in Developer Review Notes, never reworded.

#### Deliverables verified by review (no test asserts these — the gate is the diff)

- `README.md` — holds none of CP-24's three sentences (CP-24)
- `README.md` heading `Starting the tracker again` — its first fenced command block is exactly `cd products/tracker18` then `python3 main.py`; every address it shows is `http://127.0.0.1:8018`, every path under `products/tracker18/` (CP-25)
- `README.md` heading `Setting saved data aside` — its first fenced block, run through `/bin/sh` at the top of a copy with a scratch home, moves `products/tracker18/data` under `~/tracker18-set-aside/<date-time>/` and deletes nothing (CP-26)
- `README.md` — no sentence about `web/surface/`, Selenium, the browsers the tests drive, the end-to-end tests, themes or the pause (CP-27)
- every string — is the text in `change_text.md`, character for character

#### Implement

Verified by review — no test.

#### Verification gate

Run the card's test command from the worktree root. Pass: exit 0, no new failures, and every criterion above is met. The carried README tests arrive in Task 11.

---

### Task 10: The carried unit tests and their fakes (`tests/fakes.py`, `tests/unit/`)

**Dependencies:** Tasks 1 to 7 (the carried subjects and the import path), Task 3 and Task 4 for `tests/fakes.py`'s imports

**What to build:** Carry tracker17's `tests/fakes.py` and its 17 `tests/unit/` modules, fit to tracker18 (CP-7: port `8018` where a test stands for the tracker's own address, `tracker18` where it stands for the name; a port that stands for something else, such as `127.0.0.1:9999` or a test's free port, stays), re-point test docstrings (CP-9 to CP-11, CP-15: each names at least one requirement or acceptance criterion tracker18's SRS states or carries). Remove the frame's `tests/unit/test_the_harness_runs.py`: every carried test now imports its subject. Each test keeps asserting what it asserted in tracker17's copy.

# Hint: Find the sites with a search for `8017` and `tracker17` across the copied files. A port that stands for the tracker's own address becomes `8018`.

#### Behaviours to verify (the carried tests; this task adds none)

- `tests/unit/test_address.py` — layer 1 Unit — fakes: none (as carried) — asserts the port is `8018`, and that `8018` is written once in `main.py`
- `tests/unit/test_start_message.py` — layer 1 Unit — fakes: none (as carried) — asserts tracker18's start line (CP-4)
- `tests/unit/test_unreadable_message.py` — layer 1 Unit — fakes: none (as carried) — asserts tracker18's unreadable-data line
- every other carried `tests/unit/` module — layer 1 Unit — fakes: as carried (`tests/fakes.py`: `FakeClock`, `FakeSaver` and the rest, handed through the constructors they were handed through in tracker17) — passes unchanged in what it asserts

#### Implement

Tests cannot go red.

Reason: the subjects these tests import were carried by Tasks 2 to 7, and the import path by Task 1, before this task; every carried test therefore passes as soon as it is in place.

#### Verification gate

Run the card's test command from the worktree root. Pass: exit 0; `tests/unit/test_the_harness_runs.py` is gone; no test module under `tests/unit/` is skipped that tracker17's copy ran, other than the carried skips.

---

### Task 11: The carried integration tests (`tests/integration/`, all but the timed-run test)

**Dependencies:** Tasks 1 to 10, Task 8 (`test_data_is_ignored_by_version_control`), Task 9 (the README tests)

**What to build:** Carry tracker17's `tests/integration/` modules except `test_timed_run.py`, fit to tracker18 (CP-7), re-point their docstrings (CP-9 to CP-11, CP-15), and change `test_start.py`'s set-aside folder name to `tracker18-set-aside`. In `test_start.py`, make the README tests read tracker18's README: both headings, the commands `cd products/tracker18` and `python3 main.py` (CP-25, CP-26), and the carried `test_data_is_ignored_by_version_control` (CP-23). Add a README check that the file holds none of CP-24's three sentences, names none of Chrome, Edge, Firefox, Safari or Chromium, no Selenium, no Playwright and no `web/surface/`, and that every address it shows is `http://127.0.0.1:8018` (CP-25, CP-27). The word "browser" stays allowed. Each carried test keeps asserting what it asserted.

# Hint: Find the sites with a search for `8017` and `tracker17`: 29 lines hold `8017` across 17 modules (the timed run included, Task 12). A port that stands for the tracker's own address, a "right port, wrong host" `localhost:8017` included, becomes `8018`. A port that stands for something else stays.

#### Behaviours to verify (the carried tests plus one added; nothing is dropped)

- page modules (`test_pages.py`, `test_unreadable_pages.py` and the others) — layer 4 UI (in-process, with layer 3) — fakes: as carried (`FakeSaver`, `FakeClock`, handed to the tracker) — every title ends ` - tracker18`; the header check and the name check read `tracker18` (CP-6, CP-7)
- route modules (`test_routes.py` and every one holding `8017`) — layer 3 Application — fakes: as carried — the tracker's own `Host` is `127.0.0.1:8018`, and the wrong-host case refuses `localhost:8018`, still for the host name (CP-7)
- `test_single_tracker.py`, `test_start.py`, `test_unreadable_path.py`, `test_saved_data.py` — layer 2 Integration — fakes: none — real files in the test's temporary folder and a real process; the start line, the refusal on `127.0.0.1:8018`, `data` inside tracker18's product root (CP-4, CP-5, CP-28)
- `test_the_readme_holds_only_what_exists_now` — layer 2 Integration — fakes: none — reads the README from the product root: none of CP-24's three sentences, no browser product name, no Selenium, no Playwright, no `web/surface/`, and every address shown is `http://127.0.0.1:8018` (CP-24, CP-25, CP-27)
- `test_data_is_ignored_by_version_control` — layer 2 Integration — fakes: none — `git check-ignore -q data/probe` exits 0 (CP-23)

#### Implement

Tests cannot go red.

Reason: every subject these tests read or run — the carried parts (Tasks 2 to 7), the `.gitignore` line (Task 8) and the README (Task 9) — landed in an earlier task, so the carried tests, and the one README test this task adds, pass as soon as they are in place. Before the gate, check by hand that the added README test fails when one of CP-24's sentences is put back and again taken out; the developer does not commit that probe.

#### Verification gate

Run the card's test command from the worktree root with nothing listening on `127.0.0.1:8018`. Pass: exit 0, and each carried module's tests still run (no module silently dropped from tracker17's list, other than `test_timed_run.py`).

---

### Task 12: The timed run, carried and fitted (`tests/timed_run.py`, `tests/integration/test_timed_run.py`)

**Dependencies:** Tasks 2 to 7, Task 1 (the import path `tests.timed_run` needs), Task 10 (`FakeClock`)

**What to build:** Carry tracker17's `tests/timed_run.py` and its test. In the script, `HOST` is `127.0.0.1:8018` and the landing titles end ` - tracker18` (CP-7, CP-18); put a re-run guard where the `sys.path.insert` line stood, above the product imports (CP-17). In the test, the module-loading fixture imports `tests.timed_run` by that name, with no `importlib` file load (CP-17). Do not add `tests/__init__.py`.

# Hint: A script run by its path has an empty `__package__`. In that case it runs `sys.executable -m tests.timed_run` with the product root as the working directory, through `subprocess.run` with `check=False` written out (Ruff 0.16.10's default rules flag a `subprocess.run` with no explicit `check`, PLW1510, and do not flag the product imports after that `if`), and exits with that run's return code. The call sits in the script's entry, the one place it starts anything, so it is wiring, not a unit reaching a collaborator. Do not add `tests/__init__.py`: it would change how pytest names every test module.

#### Behaviours to verify (carried; this task adds none)

- `tests/integration/test_timed_run.py` — layer 3 Application (as carried) — fakes: as carried — every carried test passes with the fixture importing `tests.timed_run`, other than the two midnight cases, which Task 13 rewrites and which may still fail on a day whose due-on count matches (they pass or fail as at tracker17's base; do not edit them here)
- `python3 tests/timed_run.py` from the product root — outside the layers — fakes: none — exits 0, at 1,000 tasks of 20 comments, addressed to `127.0.0.1:8018` (CP-18); the same command from another directory exits 0 too

#### Implement

Tests cannot go red.

Reason: the script and its subject are carried here with the test, and the subjects it drives landed in Tasks 2 to 7; a carried test passes as soon as it is in place. The two midnight cases may fail on some days at this point, as they do at tracker17's base; Task 13 fixes that, and this task's gate names them.

#### Verification gate

Run the card's test command from the worktree root. Pass: no failure other than `test_timed_summary_accepts_a_run_that_crosses_midnight[bare]` and `[linked]`, and those only when the real day's due-on count already equals the one the test writes; `python3 tests/timed_run.py` from the product root exits 0.

---

### Task 13: The timed run's clock and day (`tests/timed_run.py`, `tests/integration/test_timed_run.py`)

**Dependencies:** Task 12

**What to build:** Hand the harness its clock and its day in place of building or reading them, and rewrite the midnight test on them (CP-29). Modified signatures: `_open_volume(saved_data, state, clock)`; every `open_*_volume(saved_data, clock)`; `measure_project_summary(*, site, saved_data, timer, today)`; and each `_run_*` block that opens a volume takes the clock `main` builds, `_run_summary` also taking the day reader. `main(directory, timer)` keeps its signature and is the one place the harness builds `SystemClock()` and picks the real day reader `_local_today`. No parameter has a default. Callers in the test pass a clock.

# Hint: The clock reaches `_open_volume` and the day reaches `measure_project_summary` as parameters, no default on either; `main` builds `SystemClock()` once and passes it, with `_local_today`, to its `_run_*` blocks. In the test, hand the site `tests.fakes.FakeClock` at one fixed aware-UTC instant. Take the expected day as that instant's `.astimezone().date()`, which is how `application/tracker.py` derives it, so no machine timezone changes the answer. Hand `measure_project_summary` a scripted day reader in place of `monkeypatch.setattr(harness, "_local_today", …)`. Before the edits, assert that the fixed day, and the day on either side of it, each make every edit the test applies change the page.

#### Behaviours to verify (developer edits `tests/integration/test_timed_run.py`)

- `test_timed_summary_accepts_a_run_that_crosses_midnight[bare]` and `[linked]` — layer 3 Application — fakes: `FakeClock` at one fixed instant handed to the site's tracker; a scripted day reader handed to `measure_project_summary`'s `today` parameter — either of the two days that bracket the request passes with that day's overdue and due-on rows, and a row fitting neither fails (CP-29); passes on any machine date
- `test_the_fixed_day_and_either_side_each_change_the_page` — layer 3 Application — fakes: as above — every edit the midnight test applies changes the page on the fixed day, the day before and the day after, so the precondition holds by construction
- every other Summary test in that file — layer 3 Application — fakes: the same `FakeClock` and a scripted day reader — keeps every assertion, reading the fixed day where it read `_local_today()`
- `test_every_open_volume_helper_takes_its_clock` — layer 3 Application — fakes: `FakeClock` — each `open_*_volume` opens a volume whose site's tracker uses the clock it was handed
- the other timed tests — layer 3 Application — fakes: the real `SystemClock`, as today — pass each call the clock its site gets
- `python3 tests/timed_run.py` from the product root — outside the layers — fakes: none — still exits 0 (CP-18)

Red is probabilistic: the carried midnight cases — they fail only on a day whose due-on count already equals the one the test writes, so on another day they pass before the change.

#### Implement

Infer from failing tests.

# Hint: As above — the seams are two parameters, built once in `main`. The four `monkeypatch.setattr(harness, …, rejected)` sites of the carried test stay as carried; they are handed on in `deferred_decisions.md`.

#### Verification gate

Run the card's test command from the worktree root. Pass: exit 0 on any real date, and `python3 tests/timed_run.py` from the product root exits 0. The two midnight cases pass bare and linked.

---

### Task 14: The carried architecture modules (`tests/architecture/`, all but `test_trace.py`; `test_pins.py` extended)

**Dependencies:** Tasks 2 to 7, Task 1, Task 10

**What to build:** Carry tracker17's `tests/architecture/` modules `test_behave_imports.py`, `test_contract_fakes.py`, `test_imports.py`, `test_pins.py`, `test_reach.py`, `test_shapes.py` and `test_source_walk.py`, fit to tracker18 (CP-7, CP-9 to CP-11, CP-15). In `test_pins.py`, add the dev-group check: the group names exactly `mypy`, `pytest` and `ruff`, each pinned with `==`, and no browser-driving library (CP-21); it checks by name, not version, so a later pin move does not have to edit it.

#### Behaviours to verify (the carried tests plus one added)

- `test_pins.py` as carried (QC-39, QC-59) — layer 6 Architecture — fakes: none — reads the product's own manifest and lock
- `test_the_dev_group_names_exactly_mypy_pytest_and_ruff` — layer 6 Architecture — fakes: none — each of the three is pinned with `==`; no other entry, no Playwright, no Selenium (CP-21)
- the other six carried modules — layer 6 Architecture — fakes: none — their walks pass on tracker18's tree, and each walk still fails on a directory holding no module (QC-13 to QC-19, as carried)

#### Implement

Tests cannot go red.

Reason: the manifest (Task 1) and the parts (Tasks 2 to 7) already satisfy these checks, so the carried tests and the added dev-group test pass as soon as they are in place.

#### Verification gate

Run the card's test command from the worktree root. Pass: exit 0 for these modules (`test_trace.py` is Task 15's and is not in the tree yet); `uv lock --check` from the product root exits 0.

---

### Task 15: The trace test reads tracker18's own documents (`tests/architecture/test_trace.py`)

**Dependencies:** Tasks 3 to 7 (the entry docstrings and every product docstring the sweep reads), Tasks 10 to 13 (every test module it reads), Task 1

**What to build:** Carry tracker17's `test_trace.py` and rewire it (CP-8 to CP-15): read the table under SDD § 4 TS-3 from tracker18's `docs/SDD.md` by its `Entry point` column; check the listed eleven landed entry points both ways; check each entry's docstring; check every test module names a requirement; and add a pointer sweep over every docstring and comment under the product root. The retired assertions are those design § 5 *What this change stops proving* lists, and nothing else is dropped.

# Hint: **TS-3:** find the table by a header row with an `Entry point` cell, take that column for every row up to the table's end, and fail when no row is read (CP-12). Keep a listed set of the eleven landed entry points and check it both ways: each listed one must exist and name its parts, and every row whose entry file exists must be listed (CP-13). **SRS § 3.1:** a requirement is known when it has an entry line `- **ID:**`, or falls in a single ID or an `X-a to X-b` range in the § 3.1 table's carried or restated column, never its `Not carried` column (CP-14). **Paths:** resolve each named path from the product root, or from the instance root when it begins `products/`, `system/` or `core/`, and fail when the resolved path lies inside tracker17's copy, whatever its spelling (CP-14). Leave out a path under `data/` (CP-8). **The pointer sweep:** read every docstring through `ast` and every `#` comment through `tokenize`, in every `.py` file under the product root except `.behave/`, a `.venv` and `__pycache__`. Apply the path check and the requirement check, and look up each identifier of a kind CP-10 lists in the record CP-10 names for it. Refuse tracker17's change-unit forms `D-<n>`, `P<n>` and `T<n>`; refuse a bare `ADR-<n>` with no file in `docs/adr/`, and a `tracker17's ADR-<n>` outside CP-11's nine. Keep self-tests on strings and `tmp_path` trees. The test reads the instance root, so a test that must spell the old product's name builds it from parts (Task 16).

#### Behaviours to verify (developer rewrites `tests/architecture/test_trace.py`)

- `test_the_entry_point_reader_reads_fifteen_rows_and_eleven_are_landed` — layer 6 Architecture — fakes: none — reads the real `docs/SDD.md`
- `test_a_renamed_entry_point_header_reads_no_row_and_fails` — layer 6 Architecture — fakes: none — a string with the header renamed
- `test_deleting_a_landed_entry_point_fails` — layer 6 Architecture — fakes: none — a `tmp_path` tree without `domain/labels.py`
- `test_a_landed_row_missing_from_the_listed_eleven_fails` — layer 6 Architecture — fakes: none — `domain/display.py` present unlisted
- `test_each_entry_names_a_requirement_an_application_a_web_and_a_tests_path` — layer 6 Architecture — fakes: none — real tree
- `test_a_carried_requirement_passes_and_a_missing_one_fails` — layer 6 Architecture — fakes: none — `FR-10` and `AC-15` pass, `FR-40` passes, `FR-41` fails
- `test_a_path_into_tracker17s_copy_fails_though_the_file_exists` — layer 6 Architecture — fakes: none — `../tracker17/domain/projects.py`-style path fails
- `test_every_test_module_names_a_requirement_or_acceptance_criterion` — layer 6 Architecture — fakes: none — real tree; a module with no docstring fails
- `test_the_sweep_refuses_a_missing_e2e_path_and_allows_a_data_path` — layer 6 Architecture — fakes: none — a `tests/e2e/test_people.py` path fails, a `data/tracker.json` comment passes
- `test_the_sweep_checks_identifiers_against_tracker18s_records` — layer 6 Architecture — fakes: none — `SD-2` and `SM-3` pass on the real SDD; `D-6` fails
- `test_the_sweep_checks_decision_pointers` — layer 6 Architecture — fakes: none — a bare `ADR-0008` fails and `tracker17's ADR-0003` fails
- `test_every_docstring_and_comment_of_the_real_tree_passes_the_sweep` — layer 6 Architecture — fakes: none — real tree

#### Held by review

- No tracker17 `CP-` number survives (CP-9), an identifier that exists in a tracker18 record means there what the pointer means, such as SDD `S-8` (CP-10), and a bare `ADR-0006` or `ADR-0007` claims the decision tracker18's record makes (CP-11) — covered by no test: whether a number means what the pointer means cannot be decided by a command (design § 5 R-2). Held by reading every changed docstring at code integrity.

#### Implement

Infer from failing tests.

# Hint: As above. Where the real-tree sweep reports a stale pointer in a file an earlier task owned, correct that docstring or comment in this task and touch nothing else in the file (CP-2).

#### Verification gate

Run the card's test command from the worktree root. Pass: exit 0, including the real-tree sweep and the TS-3 reader.

---

### Task 16: Nothing is imported from tracker17's copy (`tests/architecture/test_copy_stands_alone.py`)

**Dependencies:** Tasks 1 and 12 (both shims gone), Tasks 10, 11, 13, 14, 15 (every module the walk reads)

**What to build:** A new test module that walks every Python module under the product root, `tests/` and `.behave/` included, leaving out only files inside a `.venv` folder at the product root, inside `.behave/.venv` and inside any `__pycache__` folder. Its docstring names SRS NFR-9. It fails on each of: an assignment to `sys.path`, to a slice or item of it, and any call of a `sys.path` method; a module loaded from a file path through `importlib` (a call whose dotted name ends `spec_from_file_location`, or names one of `importlib.machinery`'s file loaders); a string literal with a part exactly the old product's name when split at `/` and `\`. It names the file and line, and it fails when it reads no module (CP-16, CP-17).

# Hint: `ast` over every `.py` file under the product root, CP-16's leave-outs only. Catch `sys.path` as an assignment, augmented-assignment, item or slice target, and as the base of a method call. Catch a call whose dotted name ends `spec_from_file_location`, or names one of `importlib.machinery`'s file loaders. Catch a string constant with a part exactly the old product's name after splitting at `/` and `\`. A test that must spell the old product's name builds it from parts, so no single literal is that segment and the walk passes on its own source. The new module's name avoids the old product's name, so no docstring citing it reads as a path into tracker17's copy.

#### Behaviours to verify (developer adds `tests/architecture/test_copy_stands_alone.py`)

- `test_the_walk_passes_on_the_real_tree_itself_included` — layer 6 Architecture — fakes: none — reads the product's source, `tests/` and `.behave/` (CP-17)
- `test_a_sys_path_insert_in_a_conftest_fails_naming_file_and_line` — layer 6 Architecture — fakes: none — a `tmp_path` tree
- `test_loading_a_module_by_file_path_fails` — layer 6 Architecture — fakes: none — `spec_from_file_location` in a `tmp_path` module
- `test_a_string_naming_the_old_product_as_a_path_segment_fails_under_behave` — layer 6 Architecture — fakes: none — `"products/tracker17/main.py"` under `.behave/`, and `"../tracker17/main.py"`, and a bare name
- `test_a_sys_path_edit_under_the_behave_virtualenv_is_not_read` — layer 6 Architecture — fakes: none — `.behave/.venv/` module
- `test_a_decision_pointer_in_a_string_is_not_a_path_segment` — layer 6 Architecture — fakes: none — `"tracker17's ADR-0014"` passes
- `test_the_walk_fails_when_it_reads_no_module` — layer 6 Architecture — fakes: none — an empty root

#### Implement

Infer from failing tests.

# Hint: As above. Where the real-tree walk reports a site in a file an earlier task owned (a leftover tracker17 string in a carried test, say), fix that site in this task and touch nothing else in the file.

#### Verification gate

Run, from the product root, with nothing listening on `127.0.0.1:8018`: `uv run --locked pytest tests/`, `uv run --locked ruff format --check .`, `uv run --locked ruff check .`, `uv run --locked mypy main.py errors.py domain application persistence web`, `python3 -m compileall -q .`, `uv lock --check`, `python3 tests/timed_run.py`; and from the worktree root the card's test command. Pass: each exits 0 (CP-28, CP-30). `git diff --name-status "$(git merge-base main HEAD)" -- products/tracker18/.behave` lists only added files, all from QA's commits, and none of tracker17's three (`summary_due_on_date.feature`, `steps/summary_steps.py`, `tracker_program.py`) (CP-19, R-3).
