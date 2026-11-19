# Tech Lead instruction — pin-selenium-and-fetch-drivers: pin Selenium in the test dependencies and fetch the browser drivers once

**Category:** nfdr
**Behaviour:** changing
**Language resolution:** Python — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/python/README.md` opened, every concern file it routes read; JavaScript — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/javascript/README.md` opened, no concern file read because no JavaScript file is in the blast radius
**Product root:** `products/tracker18` — every path below is relative to it.
**Scope:** `selenium==4.53.0` joins the `dev` group and `uv.lock` moves with it. The dev-group pins test is widened to four tools. A new script, `tests/e2e/fetch_drivers.py`, fetches the Chrome, Edge and Firefox drivers. Two layer-6 walks keep tests from importing the script and keep every other module from importing Selenium.

---

## Project layout

```
products/tracker18/
  pyproject.toml                          ← modified (selenium==4.53.0 in the dev group)
  uv.lock                                 ← modified (re-locked by `uv lock`, never by hand)
  tests/
    architecture/
      test_pins.py                        ← modified (one test renamed and widened, one test new)
      test_driver_fetch.py                ← new (two layer-6 walks)
    e2e/
      .gitkeep                            (unchanged, stays)
      fetch_drivers.py                    ← new (one script, no importable surface)
```

No parts table applies to test tooling. `docs/SDD.md` § 3 places the tracker's six parts and none owns test tooling, so placement follows `change_design.md §2`. `domain/`, `application/`, `persistence/`, `web/`, `main.py`, `errors.py` and `tests/conftest.py` are untouched. `tests/e2e/` gets no `__init__.py`, and `fetch_drivers.py` needs no shebang and no executable bit.

## TL Review Notes

Decisions that diverged from `change_design.md` / `change_spec.md` (each with its reason):

- **Atomic-landing edge kept as one task:** §3's `A + B` (the manifest and lock, and the dev-group test) is Task 1. Neither half leaves the suite green alone, so they are one task. The red phase is the renamed dev-group test asserting four tools against a manifest that holds three. The manifest and lock edit is the green step.
- **Task 3 has no test of its own, so it takes the review-verified shape:** §5 gives sub-job C no test row, and none can exist, because QC-76 and CP-483 make the script "run by hand and by no test". So its `#### Deliverables verified by review` lists each criterion a reader checks. The by-hand run on a machine with a browser installed is one of them, with its evidence recorded in Developer Review Notes. No behaviour is invented to fill the gate.
- **Hint placement for Task 3:** the review-verified marker is exact, and `#### Implement` carries nothing after it. §4's five hints for sub-job C sit under `**What to build:**` as a `# Hint:` block, carried from the design in the architect's own terms, with nothing added and none dropped.
- **Build order:** the design starts A+B and D in parallel and puts C after A. The plan orders Task 1 (A+B), Task 2 (D), Task 3 (C), so that the two walks are in place before the script they guard lands, and Task 3's closing suite run reads them over the real tree. Task 2 says `Dependencies: None`, because it uses nothing another task makes. The order is no dependency.
- **Behaviour added (edge cases implied by §5's walks):** Task 2 adds `import selenium.webdriver` and `from selenium import webdriver` to the planted Selenium forms. The design lists `import selenium` and `from selenium.webdriver import Chrome`, and a walk that reads only those would miss the other two spellings of the same import.
- **Task 2's red, stated plainly:** the walks' real-tree behaviours already hold on the base tree (§3: "Both walks pass on the base tree"). The walk helpers live in the new test module, so the red the developer commits is that the test names call helpers that do not exist yet. The planted-tree behaviours cannot pass until the walks are written. That is a real red, and the task stays in the test-first lane.
- **Gate command checked:** the project card's `Test command:` is the invocation the spec's claims ran (`change_spec.md` § Verified Claims: `3482 passed, 2 skipped` at the base), so it runs the suite and every gate below uses it unchanged.
- **Packet read, no conflict:** `errors_logging.md` (a module raises a named error, the entry point prints to stderr and returns non-zero, never a traceback), `conventions.md` § Constructs (a plain-class port, collaborators handed in keyword-only, built in one wiring function) and the `main(argv: list[str] | None = None) -> int` / `sys.exit(main())` shape are all what §3's sub-job C already states. `layout.md`'s shebang and executable-bit rules govern the house's own tree and not a managed product, and the design's "no shebang" stands.
- **Language packet for the walks:** no change. Both walks are tests with no collaborator to hand in, so `fakes: none` is as §5 gives it.

## Gate environment inputs

```json
{
  "languages": {"declared": ["python", "javascript"], "invoked": null},
  "ci": {"finding": "none",
         "inventory": "git ls-files, filtered for .github, .gitlab-ci, .circleci, azure-pipelines, Jenkinsfile, .travis, bitbucket-pipelines, .buildkite and .drone, returned nothing in the change worktree; docs/nfdr.md § 8 says the repository tracks no CI configuration"},
  "decisions": {"override": null, "amd64": null},
  "candidates": [],
  "guest": null
}
```

---

### Task 1: The dev-group pin and its rule (`pyproject.toml`, `uv.lock`, `tests/architecture/test_pins.py`)

**Dependencies:** None

**What to build:** `selenium` at the exact pin `4.53.0` becomes the fourth entry of `[dependency-groups]` `dev`, `uv.lock` is re-locked so it fixes `selenium` and everything it pulls in, and `test_pins.py` is brought in line with the group. The manifest and the test change together. The existing test fixing the dev group at three tools renames and widens to four, and a new test holds that the dev group is the manifest's only declaration of a dependency.

#### Behaviours to verify (developer edits `tests/architecture/test_pins.py`)

- `test_the_dev_group_names_exactly_mypy_pytest_ruff_and_selenium` — layer 6 Architecture — fakes: none — the existing `test_the_dev_group_names_exactly_mypy_pytest_and_ruff`, renamed. `DEV_GROUP_TOOLS` becomes `["mypy", "pytest", "ruff", "selenium"]`. Every entry is still an `==` pin, and names are read, not versions. The group holds those four and nothing else, so a fifth entry, a Playwright pin among them, fails it. Its docstring says so, and no longer says "no … Selenium among them" (CP-486).
- `test_only_the_dev_group_declares_a_dependency` — layer 6 Architecture — fakes: none — every requirement the manifest declares, in `[project]` dependencies, optional dependencies, any dependency group or `[build-system]` requires, is an entry of the `dev` group. On the product's own manifest the finding list is empty. Given a planted parsed manifest that also declares `selenium==4.53.0` under `[project]` dependencies, it names that entry (CP-470, "declared nowhere else").

No other existing test changes. `test_every_declared_dependency_is_pinned_exactly` and `test_uv_lock_fixes_every_declared_dependency_at_its_declared_version` pass unchanged once the manifest and lock move.

#### Held by review

- `grep -c '^    "selenium==' pyproject.toml` prints `1`, and `grep -c '^name = "selenium"$' uv.lock` prints `1` (CP-470, CP-471) — covered by the new test and the renamed one only in part: no test reads the lock for the name, so the reader runs both greps from the product root.
- `uv lock --check` exits 0 from the product root (CP-471) — gated at the suite by NFDR § 10, and held by running it.
- The chosen version is one no known critical advisory is against (CP-472, QC-40) — held by `uv audit --locked`, run from the product root by `development-security` on this change. The design's own review read it clean on 2026-11-19 for `4.53.0`.

#### Implement

Infer from failing tests.

# Hint: edit the manifest, then run `uv lock` from the product root, so that `uv.lock` is produced by the tool and never edited by hand. The version is `4.53.0`, fixed by the design under CP-472 and QC-40, and it is not a choice to revisit. For the "declared nowhere else" test, write the comparison as a function of a parsed manifest, so a planted manifest proves it can fail. Read names through `normalized`, as its neighbour does.

#### Verification gate

Run the card's command from the repository root: `uv run --locked --project products/tracker18 pytest products/tracker18/tests/`. Pass criteria: exit 0, with the renamed test and the new test among those that pass. From `products/tracker18`, `uv lock --check` exits 0 and the two `grep -c` commands each print `1`.

---

### Task 2: The two walks (`tests/architecture/test_driver_fetch.py`)

**Dependencies:** None

**What to build:** a new layer-6 module holding the two walks that guard the script. The first walk fails when any test imports or runs `tests/e2e/fetch_drivers.py` (QC-76's import half, CP-483). The second fails when any module other than that script imports `selenium` (CP-473; QC-74, QC-19). Each walk reads the tree from disk and is proved able to fail on planted trees in `tmp_path`. The module's docstring names the SRS items NFR-11 and AC-2, as QC-11's pointer test requires of every test module, and names QC-76, QC-74 and QC-19.

#### Behaviours to verify (developer adds tests to `tests/architecture/test_driver_fetch.py`)

- `test_no_test_imports_or_runs_the_driver_fetch` — layer 6 Architecture — fakes: none, planted trees in the test's `tmp_path` — the real tree gives no finding. Each planted tree gives one finding naming the planting module, for:
  - `import fetch_drivers`;
  - `import tests.e2e.fetch_drivers`;
  - `from tests.e2e import fetch_drivers`;
  - `from . import fetch_drivers`, in a module under `tests/e2e/`;
  - `importlib.import_module("tests.e2e.fetch_drivers")`;
  - `importlib.util.spec_from_file_location` on its path;
  - `runpy.run_path` on its path;
  - `subprocess.run` of it.
  One planted case sits under `.behave/features/steps/`. A string naming the file outside any import, load or run call gives no finding. The script's own file is not read as an importer. A root holding no module fails the walk.
- `test_only_the_driver_fetch_imports_selenium` — layer 6 Architecture — fakes: none, planted trees in the test's `tmp_path` — the real tree gives no finding. Planted `import selenium` under `domain/`, `from selenium.webdriver import Chrome` in a module under `tests/unit/`, `import selenium.webdriver`, `from selenium import webdriver`, and `import selenium` under `.behave/features/steps/` are each found and named. `import selenium` in `tests/e2e/fetch_drivers.py` is not found. Modules under `.venv/`, `.behave/.venv/` and `__pycache__/` are not read. A root holding no module fails the walk.

#### Implement

Infer from failing tests.

# Hint: the import walk enumerates from disk every module under `tests/` and under `.behave/`, skipping `__pycache__` at any depth, `.behave/.venv/`, and `tests/e2e/fetch_drivers.py` itself. It reports two kinds of finding, each naming file and line. The first is an import statement with a `fetch_drivers` segment: absolute, relative, or a from-import alias. The second is a call that imports, loads or runs code whose argument subtree holds a string naming `fetch_drivers` by module name or by file name: `importlib.import_module`, `__import__`, `importlib.util.spec_from_file_location`, a file loader, `runpy.run_path` or `run_module`, a `subprocess` call, `os.system`, `os.exec*`. A string anywhere else is no import: a later README test will hold the script's command line as an expected string, and flagging it would fail that change for a citation. The Selenium walk enumerates from disk every module under the product root, reading `tests/` and `.behave/`, and skipping the root `.venv/` (once `uv sync` runs it holds Selenium's own modules, which import `selenium`), `.behave/.venv/` and `__pycache__` at any depth. It fails on an `import` or `from … import` whose top-level name is `selenium`, in any module but `tests/e2e/fetch_drivers.py`. The allowed set is that one path as a string, so the file need not exist for the walk to run. QC-11's sweep reads every docstring and comment in the new module: it may name records (`QC-76`, `ADR-0005`), and may not name this change's rule IDs (`CP-470` and so on) or a path that does not exist.

#### Verification gate

Run the card's command from the repository root: `uv run --locked --project products/tracker18 pytest products/tracker18/tests/`. Pass criteria: the two new tests pass, and nothing else fails.

---

### Task 3: The driver fetch (`tests/e2e/fetch_drivers.py`)

**Dependencies:** Task 1 (the script imports `selenium`, which only Task 1's lock puts in the environment `uv run --locked` builds)

**What to build:** one script that, for each of Chrome, Edge and Firefox, in that order, asks the driver manager Selenium bundles whether the browser is installed and its matching driver cached, fetches the driver only when it is missing, prints one line per browser, and exits `0`, or `1` when any line is a `could not be fetched` line. It fetches drivers only: no browser is downloaded, no session is started, no test is run, nothing is written inside the repository, and Safari is never named. It has no importable surface, because no test may import it (CP-483). Its contract is what it prints and how it exits, as CP-474 to CP-482 fix them. Its inside shape follows the Python packet:

- a **port**, a plain class and not a `typing.Protocol`. One method is the offline lookup for a browser, answering one of three closed values: *not installed*, *cached* (installed, and the cache holds its matching driver), or *not cached* (installed, with no matching driver cached). The other is the online fetch, which returns when the manager reports a driver for that browser, and otherwise raises the script's own named error carrying a one-line reason. Neither method is called `save` or `now`, the two contract method names QC-64's walk reads off `application/contracts.py`;
- a **run**, handed the port and a stdout and a stderr stream, keyword-only. It takes the three browsers in the fixed order, each a pair of the word the line prints and the manager's browser name (`chrome`, `edge`, `firefox`). For each it makes the lookup and fetches only on *not cached*. It writes exactly one line per CP-475, goes on to the next browser after a failure, and returns `1` when any line was a `could not be fetched` line, and `0` otherwise;
- **`main(argv: list[str] | None = None) -> int`**, wired as `sys.exit(main())`. It is the only place the real port is built, and it hands in `sys.stdout` and `sys.stderr`.

The four line forms, in the order they are decided: `{browser}: driver fetched` and `{browser}: driver already cached` and `{browser}: not installed` on stdout, and a line beginning `{browser}: driver could not be fetched` (optionally followed by ` — ` and a short reason) on stderr. `{browser}` is `Chrome`, `Edge` or `Firefox`. stdout holds the stdout lines and nothing else, and stderr is empty on a run with no failure.

# Hint:
- *The lookup — installed and cached, decided by the manager.* Each lookup is one call to Selenium's bundled manager with three of its own options. `--offline` keeps the lookup from fetching anything. It is a per-call option of the manager, not the `SE_OFFLINE` variable and not the process environment, which CP-480 keeps the script from setting. `--avoid-browser-download` keeps the manager from downloading a browser (CP-479). Asked online about a missing browser, the manager otherwise downloads one, or a "latest" driver for it. `--skip-driver-in-path` makes the answer about the cache and not a driver on `PATH`. Pass no `--cache-path`, because the cache is the manager's own (CP-480). Read the answer from the manager's own JSON report: its `result`, with the browser and driver paths it discovered, and its `logs`. Do not read it from the wording of an exception. `SeleniumManager.binary_paths` raises on any non-zero exit and keeps the report only as text. Where the report of a failed lookup is needed, the port's body runs the bundled binary itself with the arguments the wrapper adds (`--language-binding python --output json`). That body is the one place the script starts a process. Which report fields mark *not installed* and *not cached* in 4.53.0 is read off that release, never assumed. The by-hand run shows the reading: Chrome installed, Edge and Firefox not, and the cache gaining nothing for Edge or Firefox.
- *The fetch.* The same call without `--offline`, keeping `--avoid-browser-download` and `--skip-driver-in-path`. It is made only after a lookup answered *not cached*, so a browser that is not installed is never fetched for, and a browser updated past its cached driver gets `driver fetched` (CP-478). The lookup, not a cache listing taken before and after, decides *cached* against *fetched*: a listing would need the script to know where the cache is, which CP-480 leaves to the manager.
- *Stderr stays empty, no traceback.* The wrapper sends each `WARN` entry of the manager's report to the `logging` logger of `selenium.webdriver.common.selenium_manager`. With no handler configured, Python's last-resort handler prints those records to stderr, which breaks CP-476's empty stderr on a missing browser. `main()` keeps that logger's records off the streams. The port turns what the wrapper or the binary raises (`selenium.common.WebDriverException`, and `OSError` or a JSON decode error where it runs the binary itself) into the script's named error, catching nothing broader (`errors_logging.md` § *Catching*). The reason on the `could not be fetched` line is one line: the manager's own message, never the wrapper's multi-line command text.
- *What the script may reach.* Run as `uv run python tests/e2e/fetch_drivers.py`, the script's own folder is first on the import path, and neither the product root nor the working directory is on it. So it imports the standard library and `selenium` only, nothing from the tracker or from `tests/`, and it edits no `sys.path` (QC-72's walk fails on one). It reads no path relative to the working directory, so the two invocation forms of CP-474 match. It uses nothing newer than Python 3.11 (QC-60): no `Path.walk`, which is 3.12.
- *The trace sweep.* QC-11's sweep reads every docstring and comment under the product root, this script's included. A docstring or comment here may name records, such as `QC-76`, `ADR-0005` or SDD `RT-4`. It may not name this change's rule IDs (`CP-470` and so on), and it may not name a path that does not exist.

#### Deliverables verified by review

- The file exists, and is the only new file under `tests/e2e/`. Criterion: `git diff --name-only "$(git merge-base main HEAD)" -- products/tracker18/tests/e2e` lists `fetch_drivers.py` and nothing else, and `pytest tests/e2e/` from the product root reports "no tests ran" with exit status 5 (CP-484).
- Only this module imports `selenium`, and it imports nothing from the tracker or from `tests/`. Criterion: reading its import list shows the standard library and `selenium` only, with no `sys.path` edit, and `grep -rln '^\(import\|from\) selenium' domain application persistence web main.py errors.py tests .behave/features` run from the product root lists `tests/e2e/fetch_drivers.py` alone (CP-473).
- The output is the four forms of CP-475, in the order Chrome, Edge, Firefox, on the stream each belongs to, with no other line, and Safari is never named. Criterion: reading the run loop and the line formats against CP-475 and CP-476, and `grep -ci safari tests/e2e/fetch_drivers.py` prints `0`.
- The exit status is `0` when no line is a `could not be fetched` line (a machine with none of the three installed included), and `1` otherwise, and a failure for one browser does not stop the next. Criterion: reading the run loop against CP-477. The error path prints one stderr line and no traceback.
- The lookup and the fetch call the manager with the options the hint names, and the script sets no cache location and no `SE_OFFLINE`. Criterion: the lookup call carries `--offline`, `--avoid-browser-download` and `--skip-driver-in-path`. The fetch carries the last two and not `--offline`. The file holds no `--cache-path` argument, no assignment to `SE_CACHE_PATH` or `SE_OFFLINE`, and no write to `os.environ` (CP-479, CP-480).
- Caught exceptions are the narrow ones the hint names, and the logger's records stay off the streams. Criterion: reading `except` clauses shows `WebDriverException`, `OSError` and the JSON decode error, with no bare `except` and no `except Exception`.
- The shape follows the Python packet. Criterion: the port is a plain class with no `typing.Protocol` and neither method named `save` or `now`. The run takes its collaborators keyword-only with no default. `main(argv: list[str] | None = None) -> int` is the one place the real port is built, and the module ends in `sys.exit(main())` under a `__main__` guard.
- A by-hand run, on a machine with a browser installed and a network, shows CP-474, CP-475, CP-476, CP-479, CP-481 and CP-482. Criterion: record in Developer Review Notes, for the run from the product root and again from the repository root: the stdout, the stderr, the exit status, whether `git status --porcelain` from the repository root printed the same before and after, and that the second run printed `driver already cached` for every installed browser and no line saying `driver fetched`. Where the run has no browser or no network, say so plainly in the notes and leave this line unrun for the owner's by-hand run. Never mark it passed.

#### Implement

Verified by review — no test.

#### Verification gate

Run the card's command from the repository root: `uv run --locked --project products/tracker18 pytest products/tracker18/tests/`. Pass criteria: exit 0 with no new failures, so the two walks of Task 2, the existing QC-11, QC-19, QC-28, QC-64 and QC-72 walks read the new module and pass over it. From `products/tracker18`, `uv run ruff format --check .` and `uv run ruff check .` each exit 0 with the script in the tree (CP-485), and `uv run pytest tests/e2e/` reports "no tests ran" with exit status 5 (CP-484).
