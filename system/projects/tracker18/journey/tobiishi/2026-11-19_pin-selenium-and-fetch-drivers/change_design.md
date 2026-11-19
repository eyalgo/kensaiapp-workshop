# Change Design — pin Selenium in the test dependencies and fetch the browser drivers once

**Date:** 2026-11-19
**Category:** nfdr
**Behaviour:** changing
**Publishes text:** no
<!-- Decided by the CP-438 test: does this change put text in front of a person to read? `yes` names each place, as the person knows it. Otherwise write `no`. The chain reads the first word, which must be exactly `yes` or `no`. -->
**Language resolution:** Python — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/python/README.md` opened; JavaScript — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/javascript/README.md` opened

---

## 1. Change Summary

The suite's `dev` group gains `selenium==4.53.0`, and `uv.lock` is re-locked so it fixes Selenium
and the packages it pulls in. A new script, `tests/e2e/fetch_drivers.py`, asks the driver manager
that Selenium bundles, for each of Chrome, Edge and Firefox in that order, whether the browser is
installed and whether its matching driver is already in the manager's own cache. It fetches only
what is missing, prints one line per browser and exits 0 or 1 as CP-475 to CP-477 say. No test
imports or runs it (QC-76). Two layer-6 checks land with it, in one new module under
`tests/architecture/`. The first fails when a test imports or runs the script. The second fails when
any module other than the script imports Selenium. The pins test that fixes the dev group at three
tools is renamed and fixes it at four. No part of the tracker changes. `domain`, `application`,
`persistence`, `web`, `surface`, `main.py` and `errors.py` are untouched, and so are their import
walks. Every path below is relative to the product root, `products/tracker18/`.

---

## 2. Blast Radius

`docs/SDD.md` § 3's parts table places the tracker's six parts, and none of them owns test tooling.
QC-1 places `tests/` beside the parts in the product-root unit. So every new piece of logic here sits
in the test tree, at the path SDD § 4 RT-4 and ADR-0005 give it, and the Architect Review Notes log
the placement as kind (e).

| Module | Status | What changes |
|---|---|---|
| `domain/`, `application/`, `persistence/`, `web/` (with `web/surface/`), `main.py`, `errors.py` | Unchanged | — The change adds nothing they import, and nothing imports them. |
| `pyproject.toml` | Modified | `selenium==4.53.0` joins `[dependency-groups]` `dev` as its fourth entry, in the same indented form as the other three. Nothing else in the manifest changes. |
| `uv.lock` | Modified | Re-locked with `uv lock`. It fixes `selenium` 4.53.0 and what it pulls in: 30 packages resolved, up from 13. |
| `tests/e2e/fetch_drivers.py` | New | The driver fetch, with no owning part (Review Notes, kind (e)). It has three pieces. The **driver-manager port** is a plain class whose body is the one place Selenium is reached. It answers two questions per browser: an offline lookup (installed or not, and matching driver cached or not) and an online fetch. The **run** is handed the port and the two output streams. It walks the three browsers in order, writes each line and returns the exit status. **`main()`** is the composition root and builds the real port. |
| `tests/architecture/test_pins.py` | Modified | `test_the_dev_group_names_exactly_mypy_pytest_and_ruff` becomes `test_the_dev_group_names_exactly_mypy_pytest_ruff_and_selenium`, with its tool set and docstring to match (CP-486). One new test holds CP-470's "declared nowhere else". |
| `tests/architecture/test_driver_fetch.py` | New | Two layer-6 walks: no test imports or runs `tests/e2e/fetch_drivers.py` (QC-76's import half, CP-483), and no module but that script imports `selenium` (CP-473; QC-74, QC-19). |
| `tests/conftest.py` | Unchanged | Its collection rule already keeps `pytest tests/` out of `tests/e2e/`. pytest's default file pattern does not collect a file named `fetch_drivers.py`, so `pytest tests/e2e/` still reports "no tests ran", exit 5 (CP-484). |
| `tests/e2e/.gitkeep` | Unchanged | Left in place (Review Notes). |

**Transitive radius.** No public surface of a tracker part changes, so no import walk of QC-13 to
QC-19 sees a new edge. Every whole-tree walk over the product reads the new modules: QC-72's
copy-stands-alone walk, QC-28's no-patch walk over `tests/`, QC-64's fakes walk over `tests/`, and
QC-11's docstring-and-comment sweep. Each must stay green over them, and §4 names what each one
asks of the new code. The new modules import nothing from the tracker, so QC-19 is not reached.
QC-19's walk skips `tests/`.

---

## 3. Sub-jobs

Every affected module is test tooling in the one product-root unit, so the cut is by file. Each
file changes for its own reason, and two real edges run between them: the dev-group test and the
manifest have no green point apart, and the script needs Selenium in the locked environment before
it can run.

### Sub-job A — the manifest and the lock (`pyproject.toml`, `uv.lock`)
**Scope:** add `selenium==4.53.0` to the `dev` group and re-lock, from the product root.
**Exposes:** the locked environment `uv run --locked` builds holds `selenium` 4.53.0. The two
request greps print `1`. `uv lock --check` exits 0. The existing QC-39 tests
`test_every_declared_dependency_is_pinned_exactly` and
`test_uv_lock_fixes_every_declared_dependency_at_its_declared_version` pass unchanged.
**Depends on:** none

### Sub-job B — the dev-group rule (`tests/architecture/test_pins.py`)
**Scope:** rename and widen the dev-group test to the four tools (CP-486), and add the test that
the dev group is the manifest's only declaration (CP-470).
**Exposes:** nothing consumed elsewhere.
**Depends on:** Sub-job A (the four-tool assertion reads the manifest A writes)

### Sub-job C — the driver fetch (`tests/e2e/fetch_drivers.py`)
**Scope:** the script, as §2's row describes it.
**Exposes:** one command and nothing importable. No test or module may import it (CP-483), so its
contract is what it prints and how it exits, as CP-474 to CP-482 fix them. Its inside shape follows
the Python packet (`conventions.md` § *Constructs*, a one-file tool):
- **The port**, a plain class and not a `typing.Protocol`. One method is the **offline lookup** for
  a browser. It answers one of three closed values: *not installed*, *cached* (installed, and the
  cache holds its matching driver), or *not cached* (installed, with no matching driver cached). The
  other method is the **online fetch** for a browser. It returns when the manager reports a driver
  for that browser, and otherwise raises the script's own named error, carrying a one-line reason.
  Neither method is called `save` or `now`, the two contract method names QC-64's walk reads off
  `application/contracts.py`.
- **The run**, handed the port and a stdout and a stderr stream, keyword-only. It takes the three
  browsers in the fixed order Chrome, Edge, Firefox, each a pair of the word the line prints and the
  manager's browser name (`chrome`, `edge`, `firefox`). For each it makes the lookup and fetches
  only on *not cached*. It writes exactly one line, per CP-475, and goes on to the next browser
  after a failure. It returns `1` when any line was a `could not be fetched` line, and `0` otherwise.
- **`main(argv: list[str] | None = None) -> int`**, wired as `sys.exit(main())`. It is the only
  place the real port is built, and it hands in `sys.stdout` and `sys.stderr`.
**Depends on:** Sub-job A (the script imports `selenium`, which only A's lock puts in the environment)

### Sub-job D — the two walks (`tests/architecture/test_driver_fetch.py`)
**Scope:** the import walk of CP-483 and the Selenium-import walk of CP-473, each proved able to
fail on planted trees.
**Exposes:** nothing.
**Depends on:** none. Both walks pass on the base tree and on the tree C leaves. The Selenium walk's
allowed module is a path string, so the file need not exist for the walk to run.

**Build sequence:**
```
Parallel start: Sub-job A + Sub-job B (atomic), Sub-job D
After A: Sub-job C
```

**Atomic-landing edge:** `A + B` — no green point between them. A alone fails the existing
three-tool dev-group test, and B alone asserts a fourth tool the manifest does not yet hold.

---

## 4. Code Strategy

| Sub-job / change | Hint |
|---|---|
| A — pin and re-lock | Run `uv lock` from the product root after the manifest edit, never by hand-editing `uv.lock`. Version `4.53.0` is fixed by this design under CP-472 and QC-40 (Review Notes). |
| B — the dev-group rule | The new "declared nowhere else" test compares `declared_dependencies()` over the whole manifest with the `dev` group's own entries. Write the comparison as a function of a parsed manifest, so a planted manifest proves it can fail. The test reads names through `normalized`, as its neighbour does. |
| C — the lookup: installed and cached, decided by the manager | Each lookup is one call to Selenium's bundled manager with three of its own options. **`--offline`** keeps the lookup from fetching anything. It is a per-call option of the manager, not the `SE_OFFLINE` variable and not the process environment, which CP-480 keeps the script from setting. **`--avoid-browser-download`** keeps the manager from downloading a browser (CP-479). Asked online about a browser that is missing, the manager otherwise downloads one, or a "latest" driver for it. **`--skip-driver-in-path`** makes the answer about the cache and not a driver on `PATH`. Pass no `--cache-path`, because the cache is the manager's own (CP-480). Read the lookup's answer from the manager's own JSON report: its `result`, with the browser and driver paths it discovered, and its `logs`. Do not read it from the wording of an exception. `SeleniumManager.binary_paths` raises on any non-zero exit and keeps the report only as text. Where the report of a failed lookup is needed, the port's body runs the bundled binary itself with the arguments the wrapper adds (`--language-binding python --output json`). That body is the one place the script starts a process. Which report fields mark *not installed* and *not cached* in 4.53.0 is read off that release, never assumed. The owner's machine shows the reading in the by-hand run of §5: Chrome installed, Edge and Firefox not, and the cache gaining nothing for Edge or Firefox. |
| C — the fetch | The fetch is the same call without `--offline`, keeping `--avoid-browser-download` and `--skip-driver-in-path`. It is made only after a lookup answered *not cached*. So a browser that is not installed is never fetched for, and a browser updated past its cached driver gets `driver fetched` (CP-478). The lookup, not a cache listing taken before and after, decides *cached* against *fetched*. A listing would need the script to know where the cache is, which CP-480 leaves to the manager. |
| C — stderr stays empty, no traceback | The wrapper sends each `WARN` entry of the manager's report to the `logging` logger of `selenium.webdriver.common.selenium_manager`. With no handler configured, Python's last-resort handler prints those records to stderr, which breaks CP-476's empty stderr on a missing browser. `main()` keeps that logger's records off the streams. The port turns what the wrapper or the binary raises (`selenium.common.WebDriverException`, and `OSError` or a JSON decode error where it runs the binary itself) into the script's named error, catching nothing broader (`errors_logging.md` § *Catching*). The reason on the `could not be fetched` line is one line: the manager's own message, never the wrapper's multi-line command text. |
| C — what the script may reach | Run as `uv run python tests/e2e/fetch_drivers.py`, the script's own folder is first on the import path, and neither the product root nor the working directory is on it. So it imports the standard library and `selenium` only, nothing from the tracker or from `tests/`, and it edits no `sys.path` (QC-72's walk fails on one). It reads no path relative to the working directory, so the two invocation forms of CP-474 match. It needs no shebang and no executable bit, because nothing runs the path directly. It uses nothing newer than Python 3.11 (QC-60): no `Path.walk`, which is 3.12. |
| C — the trace sweep | QC-11's sweep reads every docstring and comment under the product root, this script's included. A docstring or comment here may name records, such as `QC-76`, `ADR-0005` or SDD `RT-4`. It may not name this change's rule IDs (`CP-470`…), and it may not name a path that does not exist. The sweep flags both. The same holds for D. |
| D — the import walk (CP-483) | Enumerate from disk every module under `tests/` and under `.behave/`, skipping `__pycache__` at any depth, `.behave/.venv/`, and `tests/e2e/fetch_drivers.py` itself, which is no importer of itself. Fail when the walk reads no module. There are two kinds of finding, each naming the file and the line. **An import statement** with a `fetch_drivers` segment: absolute, relative (`from . import fetch_drivers`) or a from-import alias. **A call that imports, loads or runs code** whose argument subtree holds a string naming `fetch_drivers` by module name or by file name: `importlib.import_module`, `__import__`, `importlib.util.spec_from_file_location`, a file loader, `runpy.run_path` or `run_module`, a `subprocess` call, `os.system`, `os.exec*`. A string anywhere else is no import. One example is an expected README line that a later station will add. Flagging it would fail the walk for a citation. |
| D — the Selenium-import walk (CP-473) | Enumerate from disk every module under the product root: `tests/` and `.behave/` are read, and `.venv/` at the root, `.behave/.venv/` and `__pycache__` at any depth are skipped. The skip matters: once `uv sync` runs, the root `.venv/` holds Selenium's own modules, which import `selenium`. Fail on an `import` or `from … import` whose top-level name is `selenium`, in any module but `tests/e2e/fetch_drivers.py`. Fail when the walk reads no module. The allowed set is this one path. QC-74 names the end-to-end harness as Selenium's other home, and the change that builds the harness widens the set. |

---

## 5. Test Additions

No test may import or run the script (QC-76, CP-483). So every test row below is layer 6, and what
the script prints and does is shown by the commands of the request's *How it is shown* and by
review. The last table maps every Example to one of those.

| Sub-job | Test file | Layer | Fakes handed in | What to add / modify |
|---|---|---|---|---|
| B | `tests/architecture/test_pins.py` | 6 — Architecture | none | **Modify** `test_the_dev_group_names_exactly_mypy_pytest_and_ruff` → `test_the_dev_group_names_exactly_mypy_pytest_ruff_and_selenium`. `DEV_GROUP_TOOLS` becomes `["mypy", "pytest", "ruff", "selenium"]`. It still asserts every entry is an `==` pin and reads names, not versions. Its docstring says the group holds those four and nothing else, so a Playwright pin or any fifth entry fails it (CP-486). |
| B | `tests/architecture/test_pins.py` | 6 — Architecture | none | **New** `test_only_the_dev_group_declares_a_dependency`: every requirement the manifest declares, in `[project]` dependencies, optional dependencies, any dependency group or `[build-system]` requires, is an entry of the `dev` group. On the product's manifest the finding list is empty. On a planted parsed manifest declaring `selenium==4.53.0` under `[project]` dependencies as well, it names that entry (CP-470, "declared nowhere else"). |
| D | `tests/architecture/test_driver_fetch.py` | 6 — Architecture | none — planted trees in the test's `tmp_path` | **New** `test_no_test_imports_or_runs_the_driver_fetch`: the real tree gives no finding. Planted trees each give one finding naming the planting module, for `import fetch_drivers`, `import tests.e2e.fetch_drivers`, `from tests.e2e import fetch_drivers`, `from . import fetch_drivers` in a module under `tests/e2e/`, `importlib.import_module("tests.e2e.fetch_drivers")`, `importlib.util.spec_from_file_location` on its path, `runpy.run_path` on its path, and `subprocess.run` of it. One planted case sits under `.behave/features/steps/`. A string naming the file outside any import, load or run call gives no finding. The script's own file is not read as an importer. A root holding no module fails the walk (CP-483). |
| D | `tests/architecture/test_driver_fetch.py` | 6 — Architecture | none — planted trees in the test's `tmp_path` | **New** `test_only_the_driver_fetch_imports_selenium`: the real tree gives no finding. Planted `import selenium` under `domain/`, `from selenium.webdriver import Chrome` in a module under `tests/unit/`, and `import selenium` under `.behave/features/steps/` are each found and named. `import selenium` in `tests/e2e/fetch_drivers.py` is not found. Modules under `.venv/`, `.behave/.venv/` and `__pycache__/` are not read. A root holding no module fails the walk (CP-473). |

The new module's docstring names the SRS items it checks, NFR-11 and AC-2 (QC-76's trace), as QC-11's
pointer test requires of every test module, and names QC-76, QC-74 and QC-19.

**What the change stops proving.** The renamed test's old assertion, that the dev group is exactly
`mypy`, `pytest` and `ruff` with "no … Selenium among them", is retired. Its clause becomes the
four-tool set, and the renamed test proves it. The "no Playwright" half is still proved by the same
equality. No other assertion is retired.

**Every Example, and how it is shown.**

| Example (spec) | Shown by |
|---|---|
| The two greps print `1` (CP-470, CP-471) | the request's two `grep -c` commands. Also the renamed dev-group test and the new declared-nowhere-else test. |
| `selenium>=4.53` entered (CP-470) | the existing `test_every_declared_dependency_is_pinned_exactly`, unchanged. The renamed dev-group test also fails on it, because its entries must each be an `==` pin. |
| Pin moved without `uv lock` (CP-471) | `uv lock --check` (NFDR § 10, gated at the suite) and the existing `test_uv_lock_fixes_every_declared_dependency_at_its_declared_version`. |
| `uv audit --locked` (CP-472) | `development-security`'s audit on this change (NFDR § 10's QC-40 row). This design's QC-40 review read it clean on 2026-11-19 (Review Notes). |
| A product module outside the script imports `selenium` (CP-473) | the new `test_only_the_driver_fetch_imports_selenium`. Under the five tracker parts, QC-19's existing walk also fails. |
| Chrome installed, Edge and Firefox not, empty cache, network on | the by-hand run on the owner's Mac, which has Chrome and Safari and neither Edge nor Firefox, as read in `/Applications` on 2026-11-19. Its stdout, stderr, exit status and the cache's contents after the run are the evidence. |
| The same command again straight after (CP-482) | the second by-hand run, right after the first. |
| Both invocation forms (CP-474) | by hand: one form from the product root, the other from the repository root. |
| All three installed, empty cache | review of the run's loop: the same three-browser walk, with each browser reaching *not cached* and then the fetch. The owner's machine holds one of the three, so no by-hand run shows it. |
| None of the three installed | review: each lookup answers *not installed*, and a run with no failure line returns `0`. |
| Chrome not cached, network off (CP-475, CP-477) | review of the fetch's error path and the loop's carry-on. A by-hand run with the network off and the cache emptied may show it, at the implementer's choice. |
| Chrome updated past its cached driver (CP-478) | review: the lookup decides against the installed release, so it answers *not cached* and the fetch follows. That the manager matches by release is ADR-0005's *Dependence*. |
| A Mac with Safari (CP-476) | the by-hand run's stdout, on the owner's Mac. |
| A second fresh copy on the same machine (CP-480) | by hand: the command run in a second clone after the first copy's fetch. |
| No cache location set (CP-480) | the by-hand run: the drivers land under the home folder's `.cache/selenium`. Review confirms no `--cache-path`, no `SE_CACHE_PATH` and no `SE_OFFLINE` set by the script. |
| `git status --porcelain` before and after (CP-481) | the by-hand run: the same output before and after. |
| Edge not installed, before and after (CP-479) | the by-hand run: Edge still absent, no window opened, and nothing for Edge in the cache. |
| A test imports or loads the script (CP-483) | the new `test_no_test_imports_or_runs_the_driver_fetch`. |
| `pytest tests/e2e/` and `pytest tests/ --collect-only` (CP-484) | the two commands from the product root: exit 5 with "no tests ran", and no item under `tests/e2e/`. |
| `ruff format --check .` and `ruff check .` (CP-485) | the two commands through `uv run`. No gate runs them yet (NFDR § 10's preamble). |
| The card's `Test command:` (CP-486) | the whole suite through the gate. The renamed test passes with four tools and fails on a fifth. |

Rule-implied edges, each covered. CP-477's mixed run, with one failure and the browsers after it
still printing, is the network-off row. CP-476's empty stderr on a run with no failure is covered
by the Chrome-only by-hand row, whose stderr is the evidence, and by §4's logger hint. CP-480's "the
script sets no `SE_OFFLINE`" is covered by the no-cache-location row's review.

---

## Testing the change from outside the code

- None of this change's behaviour is reached through the way in the NFDR records, `browser`
  (`docs/nfdr.md` § 9, `**Behave way in:** browser`). The pin, the lock and the audit are lines in
  the manifest and a command at the security step. The two walks are facts about which module imports
  which. The driver fetch is a command run by hand, whose lines, exit status and cache no page of the
  tracker shows. The browser way in opens the tracker's pages, and the change touches none of them.
  QA's no-reach record for this change says the same. This design adds no scenario and picks no
  other way in. §5 says how each behaviour is shown instead.

---

## Records this change makes false

None — read `docs/adr/` (the index, and ADR-0005 in full), `docs/nfdr.md` §§ 1 to 10, `docs/SDD.md`
§ 3 and § 4 RT-3 to RT-5, and `docs/fdr.md` where it names the drivers and the setup (R-136 and
R-140 among them). Each states the pinned Selenium and `tests/e2e/fetch_drivers.py` as the target this change
builds toward, and nothing in them goes false. The README's test section and the end-to-end harness,
which the records also state, stay unbuilt. Both are handed on as record gaps in
`deferred_decisions.md` by `development-specs`.

---

## Architect Review Notes

- **Placement, no owning part (e):** `tests/e2e/fetch_drivers.py` and the two walks are placed in
  the test tree because SDD § 3's six parts own the tracker and none owns test tooling. QC-1 puts
  `tests/` beside the parts in the product-root unit. The script's path is the one SDD § 4 RT-4,
  ADR-0005 and NFDR QC-74 and QC-76 name. The walks sit under `tests/architecture/`, as NFDR § 9
  says a layer-6 test does.
- **The script is one file with its port inside, and no test of it (d), (b):** a split was
  considered and not taken. It would put the line-and-exit logic in a second module that a unit test
  could import, leaving `fetch_drivers.py` as the Selenium adapter and composition root. It lost on
  three grounds. CP-484 and the request say `tests/e2e/` gains "the one script". QC-76 makes the
  script "run by hand and by no test". And a module importable both from the script, which runs
  with only its own folder on the import path, and from the suite would need a second module in
  `tests/e2e/` or an import-path edit, which QC-72 forbids. So CP-474 to CP-482 are shown by hand
  and by review (§5), as QA's record leaves to this design ("any test that shows them will need those
  inputs controlled, which is the design's to decide"). The port shape is kept anyway, because the
  Python packet binds the code whether or not a test drives it (`conventions.md` § *Constructs*).
- **How *cached* against *fetched* is realized (b):** the spec fixes the four line forms. The
  design decides them by construction, with an offline lookup through the manager's own `--offline`
  option, then an online fetch only on *not cached*. CP-482's "every line cached on the second run"
  and CP-478's "updated browser is fetched" then follow from the manager's own matching, not from a
  coincidence of timing. The rejected way was comparing a listing of the cache taken before and after
  a fetch, because it needs the cache's location, which CP-480 leaves to the manager. The per-call
  `--offline` option is neither `SE_OFFLINE` nor the process environment, so CP-480's "sets no
  `SE_OFFLINE`" holds as the request means it: the harness's offline switch stays the harness's.
- **Not installed means not fetched for (b):** CP-479 says the cache gains nothing for a browser
  that is not installed. Asked online, the manager fetches a "latest" driver for a missing browser,
  so the design puts the installed question first, offline and with `--avoid-browser-download`.
  Which report fields carry the answer in 4.53.0 is not settled here, because this run did not
  execute the downloaded manager. §4 binds the implementation to the manager's JSON report, and the
  by-hand run on the owner's machine is where the reading is shown.
- **The import walk reads `.behave/` too (b):** CP-483 says the walk reads the test modules under
  `tests/`. QC-76, which it realizes, says "from any test", and the Behave steps under
  `.behave/features/` are the product's layer-7 tests. Reading them adds no product behaviour and
  closes the one place a test could import the script unseen.
- **The import walk flags loads and runs, not every mention (b):** a string naming the script
  counts only inside a call that imports, loads or runs code. The SDD's README test section will put
  `uv run python tests/e2e/fetch_drivers.py` into the README. A later test of the README's lines
  would then hold that string, and flagging it would fail the next station's change for a citation.
- **The Selenium walk allows one path (b):** CP-473 says only the script imports Selenium, and the
  walk's allowed set is that one path. QC-74 names the end-to-end harness as Selenium's other home.
  The change that builds the harness widens the set, and that edit is that change's.
- **CP-470's "declared nowhere else" gets a test (b):** without one, `selenium` added to
  `[project]` dependencies as well passes every check: it is pinned, locked and in the dev group.
  CP-486's "no other existing test changes" is kept, because the new check is a new function in
  `test_pins.py` and no existing test is edited for it.
- **`tests/e2e/.gitkeep` stays (b):** the spec does not mention it, and removing a tracked file is
  no part of the request. It is redundant once the folder holds a file, and harmless.
- **`Publishes text: no` (b):** the script prints lines a person reads. `docs/CONTENT.md` § *Scope*
  says its language "governs no output of a script a developer runs to check or measure the
  tracker", and the driver fetch is setup for checking it. The spec already fixes the words
  (CP-475), so the content step has no string of its own to write.
- **The JavaScript packet (d):** its router was opened. Its concern files were not read, because no
  JavaScript file is in the blast radius and the design fixes no JavaScript surface. Every
  concern file of the Python packet was read.
- **Review at `development-design` — QC-40, the version choice and every review (verdict: holds;
  the package-feed moment still owed).** The version is `selenium==4.53.0`. On 2026-11-19 PyPI
  listed it as the latest release, not yanked, `requires_python >=3.10`. In a disposable clone at
  the branch tip, with the pin added and `uv lock` re-run, `uv lock --check` exited 0 (30 packages
  resolved) and `uv audit --locked` from the product root reported "no known vulnerabilities and no
  adverse project statuses in 29 packages". `uv audit --locked --project .behave` reported the same
  in 16 packages. So no critical advisory is against the version chosen or the packages it pulls in.
  The browser build `.behave/`'s pin installs, Chromium 158.0.8127.18, sits under the owner's dated
  exception RN-20, in force until the pin moves and no later than 2027-01-15. This review did not
  re-read the vendor's posts. The package feed: the repository that holds tracker17 answered the
  Dependabot alerts endpoint with "Dependabot alerts are disabled for this repository" (HTTP 403).
  The dependency graph was not read. So the feed is down, the moment stays owed, and by tracker17's
  QC-40 no discrepancy is raised. No end-to-end run has printed a release line yet (QC-82), so there
  is none to read against the vendors' current releases.
- **Review at `development-design` — QC-74, the driver is replaceable (verdict: holds):** the change
  touches `tests/e2e/` and builds no harness. Selenium is reached from `tests/e2e/fetch_drivers.py`
  alone, and the new layer-6 walk now holds that. No test names a Selenium type.
- **Review at `development-design` — QC-12, nothing unpaid-for (verdict: holds):** each new module
  is paid for by a record. The script by SDD § 4 RT-4 and ADR-0005. The import walk by QC-76's
  *verified by*. The Selenium walk and the declared-nowhere-else test by the spec's CP-473 and
  CP-470, which carry QC-74, QC-19 and SDD RT-4.
- **Review at `development-design` — QC-60, Python 3.11 (verdict: holds):** Selenium 4.53.0
  requires Python 3.10 or later, and §4 keeps the new code to 3.11's library.
- **Review at `development-design` — QC-41, no secret (verdict: holds):** the fetch asks for no
  account, key or credential, and the script reads none.
- **Not reached:** QC-27, QC-23, QC-67, QC-70, QC-73 and QC-84 review a change to `web/`, its page
  builders or `web/surface/`, which this change does not touch. QC-25 and QC-26 review a change to
  `persistence` or the saving contract. QC-46 reviews a new saved field. QC-39's
  `uv lock --check --project .behave` reviews a change to `.behave/`'s manifest or lock. None is
  touched.
