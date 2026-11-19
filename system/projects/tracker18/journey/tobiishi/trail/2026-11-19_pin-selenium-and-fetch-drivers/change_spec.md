# Change Spec — pin Selenium in the test dependencies and fetch the browser drivers once

**Date:** 2026-11-19
**Category:** nfdr
**Behaviour:** changing
**Request:** Put the browser-driving library into the product's test dependencies and add the one step that needs a network, so the four-browser harness that follows has a library and drivers to stand on. (The request's full text, verbatim, is the **Request** field of `change_request.md` in this folder: the exact `selenium` pin with `uv.lock` moved, the new `tests/e2e/fetch_drivers.py`, how it is shown, and what must not be weakened.)
**Language resolution:** Python — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/python/README.md` opened; JavaScript — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/javascript/README.md` opened

---

## Change Summary

The suite's `dev` group gains `selenium` at an exact pin, and `uv.lock` locks it with what it pulls in.
A new script, `tests/e2e/fetch_drivers.py`, fetches the driver for each of Chrome, Edge and Firefox
that is installed into the driver manager's cache. It prints one fixed line per browser and fetches
nothing else. These are the dependency and the once-per-machine network step that SDD § 4 RT-4 and
ADR-0005 set out for the end-to-end layer.

Every path below is relative to the product root, which `project.md` `Product path:` names.
"`uv run`" means `uv run --locked` with the product's own project. A command typed from the
repository root adds `--project` plus that path, as the request's commands do.

---

## Rules

### The pin

- **CP-470:** `pyproject.toml`'s `[dependency-groups]` `dev` list holds exactly four entries, `mypy`,
  `pytest`, `ruff` and `selenium`, each pinned with `==` to one version. `selenium` is declared
  nowhere else in the manifest. In particular `[project]` declares no dependency, because only the
  tests have dependencies (SDD § 4 RT-4; NFDR QC-39). `grep -c '^    "selenium==' pyproject.toml`
  prints `1`.
- **CP-471:** `uv.lock` fixes `selenium` at the version `pyproject.toml` pins, together with
  everything it pulls in. `grep -c '^name = "selenium"$' uv.lock` prints `1`. `uv lock --check` exits
  0 from the product root, the second QC-39 row of NFDR § 10, gated at the suite. The QC-39 pins tests
  in `tests/architecture/test_pins.py` pass, `test_uv_lock_fixes_every_declared_dependency_at_its_declared_version`
  and `test_every_declared_dependency_is_pinned_exactly` among them.
- **CP-472:** The pinned `selenium` version is one that no known critical advisory is against,
  whenever a version free of such an advisory is published on PyPI, the index the pin installs from
  (NFDR QC-40, carrying tracker17's QC-40 rule for a version choice). `uv audit --locked`, typed from
  the product root, reports no known vulnerability in any package `uv.lock` fixes, `selenium` and
  everything it pulls in included. `development-security` runs it on this change (NFDR QC-40; § 10's
  QC-40 row).
- **CP-473:** Among the product's Python modules, only `tests/e2e/fetch_drivers.py` imports
  `selenium` (NFDR QC-74: replacing Selenium touches the end-to-end harness and `fetch_drivers.py`
  only; QC-19: nothing third-party at run time).

### The driver fetch — what it prints and how it exits

- **CP-474:** `uv run python tests/e2e/fetch_drivers.py`, typed from the product root, and
  `uv run --locked --project products/tracker18 python products/tracker18/tests/e2e/fetch_drivers.py`,
  typed from the repository root, behave the same way: the same lines, the same exit status, and the
  same drivers left in the cache.
- **CP-475:** For each of the three browsers, in the fixed order **Chrome, Edge, Firefox**, the
  script writes exactly one line. Each line is one of these four forms, where `{browser}` is the word
  `Chrome`, `Edge` or `Firefox`:
  - `{browser}: driver fetched` on stdout, when the browser is installed and the run downloaded its
    driver into the cache;
  - `{browser}: driver already cached` on stdout, when the browser is installed and the cache already
    held its matching driver, so the run downloaded nothing for it;
  - `{browser}: not installed` on stdout, when the browser is not installed on the machine;
  - a line that begins `{browser}: driver could not be fetched` on stderr, when the browser is
    installed, the cache held no matching driver, and the download did not succeed. The line may go
    on with ` — ` and a short reason, whose words are not fixed here.
- **CP-476:** stdout holds the stdout lines of CP-475 and nothing else. On a run with no
  `could not be fetched` line, stderr is empty. No line names Safari. Safari's driver ships with
  macOS and nothing fetches it (SDD § 4 RT-4; ADR-0005, *Drivers*).
- **CP-477:** Exit status: `0` when no line is a `could not be fetched` line, whatever the mix of
  fetched, cached and not installed. That includes a machine with none of the three installed. Exit
  status is `1` when one or more lines are `could not be fetched`. A failure for one browser does not
  stop the run: each browser after it still gets its own line. No exit prints a Python traceback.
- **CP-478:** Whether a browser is installed, and which driver matches it, is decided by the driver
  manager Selenium bundles, against the machine's own installed release of that browser (ADR-0005,
  *Drivers* and *Dependence*, "that it finds the installed Chrome, Edge and Firefox, fetches the
  matching driver"). A browser that has updated itself past its cached driver gets
  `{browser}: driver fetched` on the next run, not `already cached` (SDD § 11 R-4; ADR-0005,
  *Consequences*).

### The driver fetch — what it does and does not do

- **CP-479:** The script fetches drivers only. It fetches no browser. A browser that is not installed
  stays not installed after the run, and the cache gains nothing for it. It starts no browser session
  and runs no test.
- **CP-480:** The drivers land in the driver manager's own cache, which is `~/.cache/selenium` when
  the environment the script is started in names no other cache location (SDD § 4 RT-4; ADR-0005,
  *Drivers*). The script itself sets no cache location and sets no `SE_OFFLINE`. The harness sets
  `SE_OFFLINE` for its own process (ADR-0005, *Offline*). Because the cache is the machine's, a second
  copy of the product on the same machine prints `already cached` for every installed browser.
- **CP-481:** The script writes nothing inside the repository. After a run, `git status --porcelain`
  from the repository root prints what it printed before the run.
- **CP-482:** Run a second time straight after a run that exited 0, on the same machine, the script
  exits 0 again. Every installed browser's line is `{browser}: driver already cached`. No line says
  `driver fetched`.
- **CP-483:** No test runs `tests/e2e/fetch_drivers.py` or imports it. A layer-6 test under
  `tests/architecture/` walks the test modules under `tests/` and fails on any import of
  `tests/e2e/fetch_drivers.py`, by module name or by path. It passes on the tree this change leaves
  (NFDR QC-76, the walk's import half: "`tests/e2e/fetch_drivers.py` is the one module that fetches a
  driver, run by hand and by no test"; § 9: a layer-6 walk lands with the change that first builds
  what it checks).

### The suite and the tree

- **CP-484:** `tests/e2e/` gains `fetch_drivers.py` and no test module. `pytest tests/e2e/`, typed
  from the product root, still collects no test. It reports "no tests ran", exit status 5, as it
  does at the base. `pytest tests/` still collects nothing under `tests/e2e/`.
- **CP-485:** `ruff format --check .` and `ruff check .`, typed from the product root through
  `uv run`, each exit 0 on the tree this change leaves, `tests/e2e/fetch_drivers.py` included (NFDR
  QC-62, formatting and lint, "the tree").
- **CP-486:** The product's whole suite, `uv run --locked --project products/tracker18 pytest products/tracker18/tests/`
  (the project card's `Test command:`), exits 0. `tests/architecture/test_pins.py::test_the_dev_group_names_exactly_mypy_pytest_and_ruff`
  changes, because CP-470 adds a fourth tool to the group it fixes. It keeps asserting that the dev
  group holds exactly a named set of tools, each pinned with `==`, and that it reads names, not
  versions. The set it names becomes `mypy`, `pytest`, `ruff` and `selenium`, and it still refuses
  any other entry, a Playwright pin among them. Its name and docstring change to say so. No other
  existing test changes.

---

## Examples

| Scenario | Expected behavior |
|---|---|
| `grep -c '^    "selenium==' pyproject.toml` and `grep -c '^name = "selenium"$' uv.lock`, after the change (CP-470, CP-471) | each prints `1` |
| `selenium` entered as `selenium>=4.53` (CP-470) | `test_every_declared_dependency_is_pinned_exactly` fails, and the change does not land |
| `pyproject.toml`'s pin moved without re-running `uv lock` (CP-471) | `uv lock --check` exits non-zero and `test_uv_lock_fixes_every_declared_dependency_at_its_declared_version` fails |
| `uv audit --locked` on the changed lock (CP-472) | reports no known vulnerability. A version with a known critical advisory is not chosen while a clean one is on PyPI |
| A product module outside `tests/e2e/fetch_drivers.py` adds `import selenium` (CP-473) | breaks CP-473. Under `domain/`, `application/`, `persistence/`, `web/` or `main.py`, QC-19's existing layer-6 test also fails |
| Machine with Chrome installed, Edge and Firefox not, empty driver cache, network on (CP-475–CP-477, CP-479) | stdout: `Chrome: driver fetched`, `Edge: not installed`, `Firefox: not installed`, in that order. Stderr empty, exit 0. The cache holds a Chrome driver and nothing for Edge or Firefox |
| The same command run again straight after (CP-482) | stdout: `Chrome: driver already cached`, `Edge: not installed`, `Firefox: not installed`. Exit 0. No line says `fetched` |
| The same two commands, the first from the product root and the second from the repository root (CP-474) | identical lines and exit status |
| Machine with all three installed, empty cache, network on (CP-475) | three lines, `Chrome: driver fetched`, `Edge: driver fetched`, `Firefox: driver fetched`. Exit 0. One driver each in the cache |
| Machine with none of the three installed (CP-477) | `Chrome: not installed`, `Edge: not installed`, `Firefox: not installed`. Exit 0 |
| Chrome installed, its driver not cached, network off (CP-475, CP-477) | stderr holds one line beginning `Chrome: driver could not be fetched`. Edge and Firefox still get their lines on stdout. Exit 1. No traceback |
| Chrome installed and updated since its driver was cached (CP-478) | `Chrome: driver fetched`, and the cache gains the driver for the new release |
| A Mac with Safari (CP-476) | no line names Safari |
| A second fresh copy of the product on the same machine, after the first copy's fetch (CP-480) | every installed browser's line says `driver already cached` |
| Started with no cache location set in its environment (CP-480) | drivers land under `~/.cache/selenium`. The script's driver-manager call runs without `SE_OFFLINE` set by the script |
| `git status --porcelain` before and after a run (CP-481) | the same output |
| Edge not installed, before and after a run (CP-479) | Edge is still not installed. No browser was downloaded, and no browser window opened |
| A test module adds `import fetch_drivers` or loads `tests/e2e/fetch_drivers.py` by path (CP-483) | the new layer-6 walk fails, naming the importing module |
| `pytest tests/e2e/` and `pytest tests/ --collect-only` from the product root (CP-484) | the first reports no tests ran and exits 5. The second lists no item under `tests/e2e/` |
| `uv run ruff format --check .` and `uv run ruff check .` (CP-485) | each exits 0 |
| The project card's `Test command:` (CP-486) | exits 0. `test_the_dev_group_names_exactly_…` passes with the four tools and fails on any fifth entry |

Every rule has a row: CP-470 to CP-486, each named in the rows above.

---

## Verified Claims

| Claim | Verified by | What came back |
|---|---|---|
| The whole suite passes at the base (CP-486, "still exits 0") | `uv run --locked --project products/tracker18 pytest products/tracker18/tests/`, in the change's product worktree at the base, no edit made | base `62a82ec3`: `3482 passed, 2 skipped`, exit 0 |
| `test_the_dev_group_names_exactly_mypy_pytest_and_ruff` fails once `selenium` joins the group (CP-486, the test named as changing) | Read `tests/architecture/test_pins.py`: `DEV_GROUP_TOOLS = ["mypy", "pytest", "ruff"]` and `assert names == DEV_GROUP_TOOLS`; docstring "no browser-driving library, Playwright or Selenium among them". Then ran `pytest tests/architecture/test_pins.py` on a disposable clone at `62a82ec3`, with `"selenium==4.53.0",` added to `dev` and `uv lock` re-run | at the base, run by id: passed. On the post-change tree: `FAILED …::test_the_dev_group_names_exactly_mypy_pytest_and_ruff`, `1 failed, 25 passed`. The other QC-39 pins tests passed |
| The two grep counts, `uv lock --check` and the audit hold on a tree with `selenium` pinned (CP-470–CP-472) | The same disposable post-change tree: the two `grep -c` commands, `uv lock --check`, and `uv audit --locked` from the product root | `1`, `1`; `uv lock --check` exit 0 (30 packages resolved); audit "Found no known vulnerabilities … in 29 packages". At the base: `uv lock --check` exit 0, audit clean in 13 packages. PyPI's latest `selenium` on 2026-11-19 was 4.53.0, `requires_python >=3.10`. That is a reading, not a choice of version: the version is design's, under CP-472 |
| `pytest tests/e2e/` collects no test today, and a non-test file there changes nothing (CP-484) | Read `tests/conftest.py` `pytest_ignore_collect`. Ran `pytest tests/e2e/` at the base, and on the disposable post-change tree with a stub `tests/e2e/fetch_drivers.py`. On that tree also ran `pytest tests/ --collect-only -q`, counting items under `tests/e2e/` | base `62a82ec3`: exit 5, and `tests/e2e/` holds only `.gitkeep` (`git ls-files`). Post-change tree: exit 5, "no tests ran"; 0 items under `tests/e2e/` |
| `ruff format --check .` and `ruff check .` pass at the base (CP-485) | Both commands through `uv run --locked`, from the product root of the worktree at the base | base `62a82ec3`: "200 files already formatted", exit 0; "All checks passed!", exit 0 |
| The README stays untouched and its test stays green (Out of Scope, README text) | `tests/integration/test_start.py::test_the_readme_holds_only_what_exists_now`, run by id at the base. Read its `ABSENT_FROM_THE_README`, which lists `Selenium`, `Chrome`, `Edge` and `Firefox` (lines 410–419) | base `62a82ec3`: passed |
| No test today imports `fetch_drivers` or names `selenium` in code (CP-473, CP-483) | `grep -rn` over the product's `tests/` and `.behave/features/` for `e2e`, `selenium`, `fetch_drivers`, `SE_OFFLINE` | only prose and strings: the conftest docstring and `END_TO_END_DIRECTORY`, the pins test's docstring, `test_trace.py`'s made-up missing path, `test_start.py`'s README word list. No import |
| No rule pins output rendering a language-level fact | Every line in CP-475 is words the product chooses. Python packet `errors_logging.md` § *The cut* (a failure is a stderr message and a non-zero exit, never a traceback) is an instruction for how to write code and decides no rule. CP-477's "no traceback" is the product's own output contract | packet does not fix it. No rendering row is owed |

---

## Out of Scope

- **The end-to-end harness**, and what ADR-0005's *Offline* and *Every browser, every test* and NFDR
  QC-76's `SE_OFFLINE` walk-half and QC-82 bind: the harness module that creates drivers and sets
  `SE_OFFLINE` for its own process, a leg per browser, a missing browser failing its leg, and one
  release line per browser. The request rules it out: "The harness, the release lines … stay out."
  Today `tests/e2e/` holds only `.gitkeep` (`git ls-files tests/e2e`). Parked as a record gap. QC-76's
  `SE_OFFLINE` half and QC-82's walk bind the harness module, which this change does not add. Each
  lands with the change that first builds the harness (NFDR § 9). QC-76's import half binds
  `fetch_drivers.py` and is in, as CP-483.
- **The README's test section**: SDD § 4 RT-4 and § 6 S-1 *Artifact* give it `uv sync --locked`,
  `uv run python tests/e2e/fetch_drivers.py`, the machine's driver cache, `safaridriver --enable` and
  the Linux list. The request rules it out: "the README text … stay out." Today the README names none
  of them. `tests/integration/test_start.py:410–419` lists `Selenium`, `Chrome`, `Edge` and `Firefox`
  as words absent from it. Parked as a record gap.
- **The project card's `Test command:`.** It stays as it is, `pytest` over `tests/` alone. The
  request rules out "the Test command edit". NFDR § 10's preamble keeps `pytest tests/e2e/` out of it
  until that folder holds a test, which this change adds none of. QC-62's three commands move into it
  only when `product-card` writes them there. That edit is `product-card`'s by § 10, not a gap this
  change leaves.
- **`safaridriver --enable`**, and anything else about Safari's driver. It ships with macOS and is
  turned on once by the operator (ADR-0005, *Drivers*). The script neither runs nor checks it.
- **The script's behaviour with the network off when a driver is already cached.** The rules pin the
  run straight after a fetch (CP-482). Whether the driver manager reaches the network on a later run
  is not pinned.
- **Any `SE_` setting in the operator's environment or in the cache's own `se-config.toml`.** The
  script sets none (CP-480). What a setting the operator made does to a run is the driver manager's
  (ADR-0005, *Dependence*).
- **The release lines, the later seeds' work, and every other slice of SDD § 6.** The request rules
  them out.
- **Windows.** It is not supported (SDD § 4 RT-3).

---

## Locked Answers (the divergence record — self-review 2026-11-19)

- **Gap 1 — the exact output lines (b):** CP-475 fixes the four line forms, the order Chrome, Edge,
  Firefox, the stream each goes to, and three lines on every run. The request says only "one line
  per installed browser saying whether it fetched the driver or found it already cached" and that a
  browser not installed "is named as not installed". The literal words are added so the output is
  testable from what the run prints. The order is the order SDD § 4 RT-4 and ADR-0005 name the
  browsers in. A fixed order and one line per browser let a reader see at a glance which of the
  three a machine lacks.
- **Gap 2 — a failed fetch (b):** CP-475 and CP-477 add the failure line on stderr, exit 1, and a run
  that carries on to the next browser. The request leaves a failed fetch unstated. The pick is
  reversible and safe: a non-zero exit tells the operator setup is not complete, and finishing the
  other browsers keeps their results. An exit of 0 over a failure would hide a missing driver until
  the harness fails a leg for it.
- **Gap 3 — Safari prints no line (b):** CP-476 drops Safari from the output entirely. The request
  says only that Safari "is never named as fetched". A line saying nothing was done is the smaller
  output, and it cannot be misread as a fetch.
- **Gap 4 — no browser download (b):** CP-479 rules out fetching a browser. The request says "fetches
  drivers only" and that a browser not installed "is named as not installed". The rule makes those
  words observable: an operator who does not have Edge still does not have it after the run. ADR-0005
  makes the browsers the operator's own installs.
- **Gap 5 — both commands work the same (b):** CP-474 adds the product-root form beside the request's
  repository-root form. The request's evidence types the long form. SDD § 4 RT-4 and the README the
  next station writes type the short form, `uv run python tests/e2e/fetch_drivers.py`.
- **Gap 6 — the script sets no cache location (b):** CP-480 adds that the script names no cache
  location of its own. The request says the drivers go "into its cache under `~/.cache/selenium`".
  Following the driver manager's own location keeps that true on the operator's machine and keeps
  the cache the machine's, not the copy's (ADR-0005).
- **Gap 7 — the tree is left as found (b):** CP-481 makes "fetches drivers only" checkable from
  outside the run.
- **Gap 8 — QC-40, the version choice and the audit (e):** CP-472 states QC-40's version rule and its
  audit. The request is silent on both. QC-40 binds every change that adds a test dependency, so it
  binds this one. The audit runs at `development-security`, not in the suite.
- **Gap 9 — QC-74 and QC-19, where Selenium may be imported (e):** CP-473 states that only
  `fetch_drivers.py` imports Selenium. The request is silent on it. QC-74 names `fetch_drivers.py` as
  one of the only two places a Selenium swap may touch. QC-19 keeps third-party code out of the
  tracker at run time.
- **Gap 10 — QC-76's import walk (e):** CP-483 adds a layer-6 test the request does not name. QC-76
  makes `fetch_drivers.py` "run by hand and by no test", verified by a walk that fails on an import of
  it from any test. NFDR § 9 puts that walk with the change that first builds what it checks, which is
  this one for `fetch_drivers.py`. The test sits under `tests/architecture/`, so `tests/e2e/` still
  gains nothing a test run collects, as the request requires.
- **Gap 11 — QC-62, formatting and lint (e):** CP-485 runs `ruff format --check .` and `ruff check .`
  over the tree with the new script in it. The request is silent on them, and no gate runs them yet
  (NFDR § 10's preamble). QC-62 holds over "the tree", and the new script is part of it. QC-62's
  `mypy` command names no module under `tests/`, so it adds no rule here.
- **Gap 12 — the pins test changes (f):** CP-486 names `test_the_dev_group_names_exactly_mypy_pytest_and_ruff`
  as changing. The request does not name it. It fixes the dev group at exactly `mypy`, `pytest` and
  `ruff`, and its docstring says "no … Selenium among them". So CP-470, which the request asks for and
  which SDD § 4 RT-4 and QC-39 require ("pytest, ruff, mypy and `selenium`"), cannot pass beside it
  unchanged. It keeps asserting an exact, closed set of exactly pinned tools, read by name.
