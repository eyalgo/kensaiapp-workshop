# Code integrity report

Integrity: pass
Environment: owners-mac — no CI

**Change:** `2026-11-19_pin-selenium-and-fetch-drivers`, project tracker18, lane full.
**Reviewed by:** the Senior Engineer, `development-code-integrity`, workflow mode, 2026-11-19.

## The verdict, in short

The change does what its intent says, with one gap closed. The check that keeps every test from
running the driver-fetch script missed a run written under a renamed import, such as
`from subprocess import run` followed by `run([...])`. Three planted cases showed it and were
committed failing. The check now reads each call through the module's own imports, and the whole
card's suite passes.

## The deferrals

None. The newest closing marker (`developer: 2026-11-19_pin-selenium-and-fetch-drivers —
implementation complete`, `bfad62e3`) carries no `Deferred:` line and no `Failing:` line, so there
was nothing to check.

## What was reviewed

Every file the change's code commits touched, under `products/tracker18/`:

- `pyproject.toml` and `uv.lock`: `selenium==4.53.0` in the `dev` group, re-locked.
- `tests/architecture/test_pins.py`: the renamed dev-group test and the new declared-nowhere-else
  test.
- `tests/architecture/test_driver_fetch.py`: the two layer-6 walks.
- `tests/e2e/fetch_drivers.py`: the driver-fetch script.

## The intent it was checked against

- `tl_instruction.md`: Task 1 (the pin and its rule), Task 2 (the two walks) and Task 3 (the driver
  fetch, checked by review), with each task's `#### Behaviours to verify`, hints and review list.
- `change_spec.md`: CP-470 to CP-486 and the Examples table.
- `change_design.md`: § 3 sub-jobs A to D, § 4's hints, § 5's test rows and how each Example is shown.
- `docs/fdr.md` was not needed. The spec and the plan settle every behaviour this change touches.

## Placement

The parts table is `docs/SDD.md` § 3. It lists six parts (`domain`, `application`, `persistence`,
`web`, `surface`, `main`), and none of them owns test tooling. Each piece of new logic was walked:

- the dev-group comparison `declared_outside_the_dev_group`, in `tests/architecture/test_pins.py`:
  no owning part. It is test tooling, beside the neighbour it reads (`declared_dependencies`).
- the walk helpers in `tests/architecture/test_driver_fetch.py`, including `imported_names` and
  `resolved`, which this review added: no owning part. They are test tooling, in the layer-6 module
  that uses them.
- the port, the run and `main` in `tests/e2e/fetch_drivers.py`: no owning part. The script is test
  tooling at the path SDD § 4 RT-4 and ADR-0005 give it, and `change_design.md` § 2 keeps it one file.

Nothing was misplaced, nothing was moved, and there is no placement commit.

## The language resolution

- **Python**: chain step 1, `project.md` `Languages:`. Opened
  `<CORE>/doctrine/engineering/languages/python/README.md` and read the concern files the review
  turns on: `conventions.md`, `errors_logging.md` and `layout.md` § *Two trees*, with
  `testing_python.md` § *Layer 6* for Testing. Read `arch_defaults.md` (with
  `arch_defaults_python.md` § *Exception hierarchy*) and `testing_doctrine.md` beside them.
- **JavaScript**: chain step 1, `project.md` `Languages:`. The packet resolves. No JavaScript file is
  in the change, so none of its concern files bears on the review.

Held against that bar:

- **Collaborators are handed in.** `run(*, manager, stdout, stderr)` takes all three keyword-only,
  with no default. `main()` is the one place the real `DriverManager` is built. The port is a plain
  class, and its body is the one place Selenium's manager is reached, which `conventions.md`
  § *Constructs* allows a one-file tool. No module builds its own collaborator.
- **No unit test touches a real resource.** The change adds no layer-1 test. The walks are layer 6.
  They read the product's own tree, and planted trees in `tmp_path`, as `testing_python.md`
  § *Layer 6* says to ("Enumerate from disk, never from a list").
- **Errors.** `DriverFetchError` is named. `run` turns it into one stderr line and a status. The
  `except` clauses catch only `WebDriverException`, `ValueError` and `SyntaxError`, with no bare
  `except` and no `except Exception`. Selenium 4.53.0's wrapper turns an `OSError` or a JSON decode
  error from the binary into `WebDriverException` (`selenium_manager.py` `_run`, `except Exception as
  err: raise WebDriverException(...)`), so the narrow catch is complete.
- **Single named base.** `DriverFetchError` derives from `Exception`. `arch_defaults.md` § *Exception
  shape* binds a product only through its NFDR, and tracker18's `docs/nfdr.md` has no such entry.
  The script also cannot reach the product's `errors.py`, because nothing of the tracker is on its
  import path. So this is no finding.

## The tests added or fixed

All are in the red commit `ccaa4682`. No existing test was edited.

`tests/architecture/test_driver_fetch.py`, the import walk (CP-483; the hint's list of calls that
import, load or run code):

- `subprocess-under-another-name`: `import subprocess as sp`, then `sp.run([...])` on the script.
  **Failed before the fix.**
- `subprocess-function-imported-by-name`: `from subprocess import run`, then `run([...])`.
  **Failed before the fix.**
- `os-system-imported-by-name`: `from os import system`, then `system("python …")`. **Failed before
  the fix.**
- `dunder-import`, `file-loader` (`SourceFileLoader`), `runpy-run-module` and `os-exec`: the hint
  names these four calls and none had a planted case. They passed before the fix. They are there so
  a later edit cannot drop one unseen.
- `test_a_call_of_a_name_that_is_no_loader_is_no_use`: a `run` imported from elsewhere and a
  `system` the module defines itself are no loaders, whatever string they are handed. This keeps the
  fix from flagging a test that only cites the script's command line, which § 4 of the design
  protects for the README station.

`tests/architecture/test_pins.py`, the declared-nowhere-else check (CP-470):

- `test_a_dependency_declared_beside_the_dev_group_is_named`, with three cases: `an-extra`,
  `another-group` and `build-system-requires`. Task 1 says the check reads `[project]` dependencies,
  optional dependencies, any dependency group and `[build-system]` requires. Its one planted case
  proved only the first. These three prove the other places, and would fail if the comparison read
  only `[project]` dependencies.

## The finding

One defect, fixed in the green commit. The import walk's `is_loading_call` matched only the
spelling it was written in. It read `subprocess.run` and `os.system`, but missed the same call made
under a name the module's own import gave it. So a test could run the driver-fetch script through
`from subprocess import run` and pass the walk, which QC-76 ("run by hand and by no test") and
CP-483 forbid. The fix adds `imported_names`, which maps each name an absolute import binds under a
name of its own to the dotted name it stands for. It also adds `resolved`, which reads a call's
first segment through that map before the existing checks. Relative imports are left out because
they cannot name the standard library. Every earlier walk case still passes.

Everything else holds as the intent states it:

- **Task 1.** Both `grep -c` commands print `1`. `uv lock --check` exits 0. The renamed test fixes
  the group at the four tools, and the new test names a planted duplicate.
- **Task 2.** Every behaviour in the plan's list has a planted case, and both real-tree walks pass.
- **Task 3**, checked by review and by running it, as the plan says. Nothing changed.
  - `tests/e2e/` gains only `fetch_drivers.py` (`git diff --name-only`). `pytest tests/e2e/` prints
    "no tests ran" and exits 5. `pytest tests/ --collect-only` lists no item under `tests/e2e/`.
  - Only the script imports `selenium`: the plan's `grep -rln` lists it alone. `grep -ci safari`
    prints `0`. The file holds no `--cache-path`, no `SE_CACHE_PATH`, no `SE_OFFLINE` and no
    `os.environ` write.
  - Lookup and fetch options: the lookup passes `--offline`, `--avoid-browser-download` and
    `--skip-driver-in-path`. The fetch passes the last two only.
  - Running it: three runs on the owner's Mac (Chrome and Safari installed, no Edge or Firefox).
    Each run's caller pointed `SE_CACHE_PATH` at a new empty temporary folder, so the owner's cache
    was not touched.
    1. From the repository root: `Chrome: driver fetched`, `Edge: not installed`,
       `Firefox: not installed`, with stderr empty and exit 0. The cache then held
       `chromedriver/mac-arm64/157.0.8103.78` and nothing for Edge or Firefox.
    2. Straight after, same cache: `Chrome: driver already cached` and the two not-installed
       lines, with stderr empty and exit 0. `git status --porcelain` was the same before and after.
    3. From the product root, with a fresh empty cache and the network blocked through a proxy on a
       closed port: stdout `Edge: not installed`, `Firefox: not installed`. Stderr held one line,
       `Chrome: driver could not be fetched — error sending request for url (…): … Connection refused
       (os error 61)`. Exit 1, no traceback. The cache gained only the manager's metadata file.
  - The developer's own runs, recorded in the marker, show the default cache under the home folder's
    `.cache/selenium`. That cache holds `chromedriver` and `se-metadata.json`.

## Calls made

1. **Does the import walk find a loading call made under a name the module's import gave it?**
   - The readings: (a) yes, because a `subprocess` call is that call however its name was imported;
     (b) no, because the walk reads only the dotted spellings the hint wrote out.
   - Taken: (a). QC-76 says the script is run "by no test", and CP-483 says the walk fails on a run
     "by module name or by path". A walk that a one-word import change gets past does not hold
     either. The fix is the smaller one: it keeps the hint's list of calls and the rule that a
     string outside such a call is no use.
   - Whose call: the Architect's (`change_design.md` § 4, row *D — the import walk*) and the Tech
     Lead's (Task 2's hint).
   - If they rule (b): the three failing cases and the two helpers come out, and the walk goes back
     to reading only the written-out spellings.
2. **Does `conventions.md`'s "Every non-test module carries `__version__`" reach this script?**
   - The readings: (a) yes, so `fetch_drivers.py` gains `__version__ = "1.0.0"`; (b) no.
   - Taken: (b). The bullet is measured over the house's own tools, and it calls itself
     "`versioning.md`'s marker for a script", which governs the house's model-facing artifacts.
     `layout.md` § *Two trees* separates a managed product from the house's tree. No module of
     tracker18 carries the marker (`grep -rln __version__` over the product, `.venv` and `.behave`
     left out, finds none), and the product's records do not ask for one. This agrees with the
     divergence the developer recorded.
   - Whose call: the owner of the Python packet, for what the bullet reaches, and tracker18's
     Principal Architect, if the product wants the marker.
   - If they rule (a): add one line to the script.
3. **The developer's departure from Task 3's hint, on where the failure reason comes from.**
   - The hint says the port's body runs the bundled binary itself where a failed lookup's report is
     needed. The script calls the wrapper's `SeleniumManager().binary_paths` instead. It reads the
     reason off the report the wrapper puts on the second line of its exception text.
   - The readings: (a) the hint binds the mechanism, so the port must run the binary; (b) the hint
     serves CP-475's line forms and CP-478's "decided by the manager", which the script meets.
   - Taken: (b), and the departure stands. The lookup's answer (not installed, cached or not cached)
     comes from the manager's returned `result`, never from exception wording, which is the part of
     the hint that carries the rule. Only the free-worded reason after ` — ` is read from the
     exception text, and CP-475 fixes no words for it. The three runs above show all four line forms.
   - Whose call: the Architect's (`change_design.md` § 4, row *C — the lookup*).
   - If they rule (a): the port's body runs the binary with `--language-binding python --output
     json`, and the reason is read from its JSON. The printed lines do not change, except perhaps
     the reason's words.

## Test evidence

Each full run of the card's `Test command:` went through the gate tool, on the owner's Mac.

- An earlier run of the test command exited 0 and printed `Environment: owners-mac — no CI`. That
  run was before any edit: 3510 passed, 2 skipped.
- An earlier run of the test command exited 1 and printed `Environment: owners-mac — no CI`. That
  run was on the red commit's tree: 3 failed (the three cases named above), 3518 passed, 2 skipped.
- The run the verdict rests on exited 0 on the green tree: 3521 passed, 2 skipped. Its environment
  line is the one under the verdict.

With the script in the tree, `ruff format --check .` ("202 files already formatted") and
`ruff check .` ("All checks passed!") each exit 0 from the product root (CP-485).
