# Code integrity report

Integrity: pass
Environment: owners-mac — no CI

**Change:** `tracker18 · tobiishi · 2026-11-23_webkit-leg`. The end-to-end harness's third leg now drives headless WebKit through Playwright instead of Safari.
**Mode:** workflow. The code and the report share one worktree, because the product sits inside the instance.

The review found one bug and fixed it. The no-fetch walk (NFDR QC-76) missed a call of Playwright's
command line when a module imports it as `from playwright import __main__`. A test now catches that
form, and the walk resolves the call. Every case outside the one real deferral passes. That case is
the WebKit smoke test, which needs a WebKit build this machine does not hold.

---

## Deferrals

The newest closing marker carries one line, quoted as it stands:

`Deferred: task 11 — the end-to-end run shows three PASSED smoke lines only with the WebKit build installed on the machine, and this machine holds none (the owner runs uv run playwright install webkit once) — system/projects/tracker18/journey/tobiishi/2026-11-23_webkit-leg/tl_instruction.md § Task 11`

| Check | Result |
|---|---|
| 1. The task exists | holds: `### Task 11: The change's closing checks (no file changes)` is in `tl_instruction.md` |
| 2. No delivered task is deferred | holds: no commit on the branch has a Task 11 subject, and Task 11 writes no file. Its review commands (below) ran and gave the results they state, so nothing delivered sits behind the deferral |
| 3. The case is in the tree | holds: `tests/e2e/test_smoke.py` is unchanged from the base (`git diff --quiet` against the merge base exits 0). `test_the_first_page_opens[webkit]` is collected, not skipped, and not marked xfail. It errors at setup with `WebKitNotInstalled` |
| 4. The record exists | holds: `tl_instruction.md` is on the branch, with § Task 11 |

The deferral is real. The marker's `Failing:` line names
`products/tracker18/tests/e2e/test_smoke.py::test_the_first_page_opens[webkit]`. This review placed
that case under Task 11 itself (see *Calls made*, 3). It was the only failing case in the closing
run, so it is not a finding.

## What was reviewed

The branch's product diff against the merge base `cf01bd3b`, under `products/tracker18/`:

- `pyproject.toml`, `uv.lock`;
- the harness: `tests/e2e/webkit.py` (new), `pages.py`, `legs.py`, `conftest.py`, `drivers.py`, `failures.py` and `releases.py`;
- the walks: `tests/architecture/test_pins.py`, `test_selenium_imports.py`, `test_e2e_no_fetch.py` and `test_e2e_no_skip.py`;
- the unit tests: `tests/unit/test_e2e_webkit.py` (new), `test_e2e_legs.py`, `test_e2e_failures.py` and `test_e2e_releases.py`;
- the integration tests: `tests/integration/test_e2e_webkit_absent.py` (new), `test_e2e_collection.py` and `test_e2e_release_lines.py`;
- the ADR-0009 consequences bullet, read for its claim only.

## The intent it was checked against

`tl_instruction.md`, Tasks 1 to 11, with each task's behaviours to verify and its held-by-review
items. Behind it, `change_spec.md` CP-748 to CP-784, with its Examples and Locked Answers, and
`change_design.md` §§ 2 to 5 and its Architect Review Notes. `change_text.md` is the source of the
published words. Nothing was read off the implementation as intent.

## Tests added or fixed

| Test | Commit | Why |
|---|---|---|
| `tests/architecture/test_e2e_no_fetch.py::test_a_planted_call_of_playwrights_main_reached_through_its_package_fails` | red `e9d5692b`, then green | CP-774's third member is "a call of the function in Playwright's `playwright.__main__` module ... whatever arguments it is given". `from playwright import __main__` and `from playwright import __main__ as entry`, each followed by a call of `main`, are such calls. **Red against the code:** the walk returned no finding for them |
| `tests/unit/test_e2e_webkit.py::test_a_page_that_does_not_open_after_the_launch_closes_the_browser_and_stops_the_library` | red commit, green on arrival | Design F: `start` "leaves no library process running after either raise", and the hint says "Once the library is running, any failure stops it before the raise". No case covered a failure after the launch. The fakes gained a `new_page_error` so the case can be planted |
| `tests/unit/test_e2e_webkit.py::test_close_closes_the_browser_and_stops_the_library`, strengthened | red commit, green on arrival | Design § 4, F, *Close*: "Close the browser, then stop the library". The case now checks that order, not only that both calls were made |
| `tests/unit/test_e2e_legs.py::test_a_body_that_ends_normally_closes_the_webkit_session_once` | red commit, green on arrival | Plan Task 9: "the session's `close` is called once however the body ends". Only a failing body had a case |

The green commit also rewords the new no-fetch case's docstring. The red commit cited `CP-774`, and
the docstring sweep (`tests/architecture/test_trace.py`) refuses a change-spec number in a product
file, so the docstring now cites NFDR QC-76. The assertion is unchanged.

Every other test the plan names was read against its behaviour and left as written. Each one asserts
what the plan and the spec say. These are the plan's own named cases and the 17 the developer added,
in Tasks 1, 2 and 4 to 9.

## The finding

**One bug, fixed.** `tests/architecture/test_e2e_no_fetch.py` `_target` resolved a dotted call
only through names that an `import` statement binds. A name bound by `from <package> import <module>`
was never followed, so `__main__.main()` after `from playwright import __main__` was not seen as a
call of `playwright.__main__.main`. The fix also follows a name that a `from ... import` binds: the
call `entry.main()` resolves to `playwright.__main__` and `main`, as the dotted form already did. The
build-script finding keeps its own `PROCESS_CALLS` and is untouched. Every planted no-fetch case
passes, and the committed tree passes the walk (35 passed with the docstring sweep).

**Read and held, nothing to change:**

- **Held by review in the plan:**
  - Playwright's `Error` is in the caught pair, as `LIBRARY_ERRORS = (PlaywrightError, OSError)` at `tests/e2e/webkit.py:42`.
  - No Playwright type reaches a signature on the adapter's surface. `WebKitSession`'s methods take and return only `str`, `PageReport` and `None`.
  - The root reads the setting as `bool(os.environ.get(BROWSERS_PATH_SETTING))` at `tests/e2e/conftest.py:94`, so an empty value reads as not set.
  - Each changed line of the shared seam is an annotation that the WebKit session passes through (`legs.py`, `DrivenBrowser` and `_driving`).
- **CP-782's diff reading:** this review owes it. No added test line skips, xfails or branches on a browser's name or on the operating system, under `tests/e2e/` or outside it. The one `if` the diff adds on a browser concept is `WebKitNotInstalled`'s branch on `browsers_path_set`, and that is the message's two forms (CP-766), not a test branch.
- **CP-765:** no docstring under `tests/e2e/` describes a Safari leg as part of the harness. One line names Safari, `webkit.py:8`, and it says that no leg uses Safari.
- **The published words:** both `WebKitNotInstalled` messages equal `change_text.md`'s two forms, compared character by character in this run (`True` for each).
- **The 2 skipped cases** in `pytest tests/` predate the change. No added line holds a skip.

**Packet departure, handed on:** the stand-ins in `tests/unit/test_e2e_webkit.py` are hand-written
fakes of Playwright's sync API, and no contract suite checks them against the real library
(`testing_doctrine.md` § *A fake is verified against its port's contract*). It is written as an entry
in `deferred_decisions.md`, for the architect, and that file rides with this report.

**Noted, not changed:** `legs.py` imports `tests/e2e/webkit.py` for the `WebKit` annotation and the
leg's name, so `tests/unit/test_e2e_legs.py` loads `playwright` through it. The design lists that
edge (§ 2, *Transitive radius*), and `legs.py` already imported `drivers.py` the same way at the base.
`legs.py` builds nothing: `WebKit` is handed in. The import walk counts only direct imports, and no
Playwright value reaches `legs.py` (CP-754), so nothing here breaks a rule this change holds to.

## Calls made

1. **Which calls of `playwright.__main__`'s function the walk must catch.**
   - *Readings weighed:* the spec (CP-774, member 3) says "a call of the function in Playwright's `playwright.__main__` module ... whatever arguments it is given". The design's hint, carried into Task 7, spells member 3 as three import forms: `from playwright.__main__ import main [as n]`, and `m.main(...)` or `playwright.__main__.main(...)` after `import playwright.__main__ [as m]`. That list leaves out `from playwright import __main__ [as x]`.
   - *Taken:* the spec's wording. The hint is guidance on how to build it, and the spec closes the set at "a call of the function". The fix is four lines in one test module and easy to undo.
   - *Owner:* the Product Owner (`change_spec.md` CP-774), with the Architect (`change_design.md` § 4, G).
   - *If they rule the other way:* the new case and the four-line change to `_target` come out. Nothing else depends on them.
2. **The stand-ins for Playwright have no contract suite.**
   - *Readings weighed:* (a) build a contract suite now; (b) hand it on.
   - *Taken:* (b). A suite needs a test-support module and a layer-2 suite that the design does not list. Its real run would launch a WebKit build this machine does not hold, and no test may install one (CP-768). That is a redesign, which is outside this skill. A checked mock cannot be built here either, because it would import `playwright` into `tests/unit/` (CP-758). So the hand-written stand-in itself is allowed.
   - *Owner:* the Architect, through the `deferred_decisions.md` entry.
   - *If they rule the other way:* a later change adds the module and the suite, and moves the stand-ins out of the test file.
3. **Which task the failing `test_the_first_page_opens[webkit]` belongs to.**
   - *Readings weighed:* Task 9's pass criteria and Task 11's both name the three PASSED smoke lines with the build installed (CP-783).
   - *Taken:* Task 11. The smoke test is in no task's *Behaviours to verify*, its body is unchanged (CP-781), and Task 11 is the task whose deliverable is CP-783's run. The developer's marker defers it there, and the plan's gate note says that from Task 9 the leg "needs the WebKit build already installed on the machine".
   - *Owner:* the Tech Lead (`tl_instruction.md`).
   - *If they rule the other way:* the case becomes Task 9's, and Task 9 has landing commits. The deferral would then fail check 2, and this verdict would be `Integrity: stopped` until the owner installs the build and the end-to-end run passes.

## Placement

**No parts table entry owns this code.** `docs/SDD.md` § 3 names six parts: `domain`,
`application`, `persistence`, `web`, `surface` and `main`. None owns test code, and the change touches
none of them. So each piece of new logic has no owning part, and nothing was moved:

| Logic | Where | Owning part |
|---|---|---|
| `WebKit`, `WebKitSession`, `browser_folder` | `tests/e2e/webkit.py` | no owning part |
| `BrowserSession` | `tests/e2e/pages.py` | no owning part |
| `WebKitNotInstalled` | `tests/e2e/failures.py` | no owning part |
| `release_with_library`, `LEG_ORDER` | `tests/e2e/releases.py` | no owning part |
| `WEBKIT`, `LEGS`, `drive_webkit` | `tests/e2e/legs.py` | no owning part |
| the WebKit wiring | `tests/e2e/conftest.py` | no owning part |
| `dev_group_findings` | `tests/architecture/test_pins.py` | no owning part |
| `library_importers`, `playwright_importers` | `tests/architecture/test_selenium_imports.py` | no owning part |
| the install finding (`_bindings`, `_target`, `_words`, `_runs_playwrights_install`) | `tests/architecture/test_e2e_no_fetch.py` | no owning part |

No placement commit.

## Language resolution

- **Python.** Answered by step 1 of the chain, the project card's `Languages:`. Read: the packet's
  `README.md` and every concern file it routes, which are `toolchain.md`, `layout.md`,
  `quality_gates.md`, `conventions.md`, `errors_logging.md`, `environment.md` and, for testing,
  `testing_python.md`. Read beside them: `arch_defaults.md` and `testing_doctrine.md`. The code was
  held to these:
  - collaborators handed in, keyword-only and with no default, and built only in `conftest.py`;
  - the port is a plain class;
  - `from __future__ import annotations` first;
  - builtin generics;
  - the narrowest catch, `(PlaywrightError, OSError)`;
  - `raise ... from error`;
  - layer-1 tests touch nothing real;
  - doubles are checked mocks (`create_autospec(..., spec_set=True, instance=True)`) where a class exists to build one from.

  The one departure, the unchecked stand-ins, is handed on above. `tests/e2e/webkit.py` carries no
  `__version__`. That bullet is for the house's own tools, no module in the product's test tree
  carries one, and the design records the same choice. Not changed.
- **JavaScript.** Answered by step 1, `Languages:`. The packet's router was opened. No JavaScript
  file changed: `PROBE` is a string in a Python module.
- **Shell.** Answered by step 1, `Languages:`. The packet's router was opened. No shell file changed.

## Test evidence

- **The red, before any code fix.** The three edited test files run alone gave 1 failed, 60 passed. The failure was the new no-fetch case, with `assert []`.
- **After the fix.** `tests/architecture/` with the two unit files gave 377 passed, 1 failed. The failure was the docstring sweep on the red commit's `CP-774` citation. After the reword, the sweep and the no-fetch walk gave 35 passed.
- **The full card, through the gate tool.** This is the one full-card run, and the verdict rests on it. It exited 1.
  - ruff format: 291 files already formatted.
  - ruff check: all checks passed.
  - mypy: no issues found in 28 source files.
  - `pytest products/tracker18/tests/`: 3845 passed, 2 skipped in 23 minutes 27 seconds.
  - `pytest products/tracker18/tests/e2e/`: 2 passed, 1 error. Chrome and Firefox passed. `test_the_first_page_opens[webkit]` errored at setup with `WebKitNotInstalled`, naming `<home>/Library/Caches/ms-playwright` and both install commands. It printed `Chrome release: 158.0.8127.36` and `Firefox release: 160.0.1`.
  - The exit status is the deferred case's alone.
- **Task 11's review checks,** run in this review against the merge base:
  - `uv lock --check` exits 0.
  - `git diff --quiet` exits 0 over `.behave`, over the tracker's six parts, and over `containers.py`, `runtime.py`, `way_across.py` and `images`.
  - `grep -rlE '^\s*(import|from) playwright' tests/e2e` prints `tests/e2e/webkit.py` alone, and the same command for `selenium` prints `tests/e2e/drivers.py` alone.
  - `conftest.py` names `playwright` only in its docstring and in the names it takes from `webkit.py`.
  - The platform grep and `grep -rn safaridriver tests/e2e` print nothing.
- **Not verified:** the WebKit leg against a real WebKit build. Neither the developer's run nor this one had a build to run against. Once the owner has run `uv run playwright install webkit`, the end-to-end run is Task 11's deferred proof, and it is the first place where the probe wrapper, `browser.version` and the stand-ins' shape meet the real library.
