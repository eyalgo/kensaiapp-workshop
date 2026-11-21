# Code integrity report

Integrity: pass
Environment: owners-mac — no CI

The change takes the timed-run measurement out of tracker18's suite. Its code holds what its intent
says, after one fix to the new timer walk: a fixture that overrides a same-named fixture above it and
asks for that fixture as its own parameter now binds the way pytest binds it, so a call with no timer
made through it fails the walk. Every other behaviour the spec and the plan name already had a test
that matched the intent, or has one now.

## What was reviewed

The change's three test files under `products/tracker18/`, on the branch
`2026-11-21_timed-run-out-of-the-suite` against its merge base with `main`:

- `tests/architecture/test_harness_timers.py` — new: the layer-6 walk `timerless_harness_calls` and
  its tests.
- `tests/integration/test_timed_run.py` — the four calls that now hand `main` the file's
  `_run_readings()` timer.
- `tests/integration/test_fresh_clone.py` — `STAND_IN_DEADLINE_SECONDS` from 4 to 30, and one new
  stand-in test.

No part of the tracker changed. `git diff --name-only` against the merge base lists exactly those
three files under the product.

## The intent it was checked against

1. `tl_instruction.md` — Tasks 1 to 6, each task's *Behaviours to verify*, and Task 6's deliverables
   verified by review.
2. `change_spec.md` — the rules on the four tests, the walk, the fresh-clone deadline and what stays as
   it is, with the Examples table.
3. `change_design.md` — Sub-job B's six walk rules, § 4's hints and § 5's test rows, read for the
   syntax each binding way reads, since the spec leaves that to the design.
4. `docs/fdr.md` exists. Nothing in this change rests on it, and it was not needed.

## Deferrals

None. The newest closing marker, `developer: 2026-11-21_timed-run-out-of-the-suite — implementation
complete` (99b866a8), carries no `Deferred:` line and no `Failing:` line, so none of the four checks
had anything to run on.

## Language resolution

- **Python** — step 1, `project.md` `Languages:`. The Python packet's router was opened, and its
  concern files were read: `toolchain.md`, `layout.md`, `quality_gates.md`, `conventions.md`,
  `errors_logging.md` and `environment.md`, with `testing_python.md` as its Testing destination.
  `arch_defaults.md` and `testing_doctrine.md` were read beside them. What bore on this change:
  - `testing_python.md` § Layer 6: the walk is a pytest module at `tests/architecture/test_<property>.py`.
    It walks the tree from disk, never from a list, and fails naming the site it found. Held.
  - `conventions.md` § Constructs: "A module is given its collaborators; it constructs none." The walk
    is handed the folder and the harness path, with no default, and reaches nothing else. Held. The
    fix adds a parameter to an internal method, and nothing it reaches.
  - `conventions.md` § Surface style and § Typing: lines within 100 columns, double quotes,
    `from __future__ import annotations` first. Held, and `ruff format --check` and `ruff check` pass
    on the module.
  - `testing_doctrine.md` § *A test reads nothing of the machine it runs on*: the planted-folder tests
    write only under their own `tmp_path`. The real-tree test reads the committed `tests/` beside it.
    Held.
  - `arch_defaults.md` § *Dependency Graph Rules* and `testing_doctrine.md` § *A unit test hands its
    unit fakes and touches nothing real*: no code under review builds a collaborator, and no test here
    is a layer-1 test. Nothing to repair.
  - `errors_logging.md`: the walk raises nothing of its own and emits nothing. Nothing bore on it.
- **JavaScript** — step 1, `project.md` `Languages:`. Its router was opened. The change writes no
  JavaScript, so no clause bore on it.
- **Shell** — step 1, `project.md` `Languages:`. Its router was opened. The change writes no shell, so
  no clause bore on it.

## Placement

No owning part. `docs/SDD.md` § 3 places `tests/` in the root unit's frame, beside the six parts, and
no part's `Owns` column covers test code. The walk and the four timer edits are test code, so there is
nothing to place against the table, and nothing was moved. This matches the design's Architect Review
Notes, kind (e), and the developer's placement lines for Tasks 1 to 5.

## Tests added or fixed

All four are in `tests/architecture/test_harness_timers.py`. None of the tests already there was wrong.

- `test_a_fixture_that_overrides_one_above_and_requests_it_binds_like_it` — **added, red.** A
  `conftest.py` fixture `runner` returns the harness module. `sub/conftest.py` overrides it with
  `def runner(runner): return runner`, and a test module at the top overrides it the same way. A
  timerless `runner.main(tmp_path)` through each must fail the walk. It comes from the design's
  Sub-job B rule 3: a fixture is visible "where pytest makes it visible", and fixtures chain. pytest
  hands an overriding fixture the one it overrides when it takes a parameter of its own name.
- `test_a_fixture_that_overrides_one_above_without_requesting_it_hides_it` — **added, green.** The
  same override, written without the parameter and returning something else, hides the harness
  fixture, as pytest's nearest definition does. This keeps the fix from reaching past what pytest
  binds.
- `test_the_trackers_own_main_imported_by_name_is_not_a_harness_call` — **added, green.** The spec's
  "a call of a function of the same name that belongs to another module — the tracker's own `main` in
  `main.py`" had a test only for `main.main()` through `import main`. A walk that failed every bare
  `main(…)` call would still have passed that test. This one, `from main import main` then `main()`,
  holds the bare form.
- `test_the_walk_imports_nothing_that_reads_a_clock_or_starts_a_process` — **its helper strengthened,
  green.** The plan's Task 4 says the module's import list names none of `time`, `datetime`,
  `subprocess`, `multiprocessing`, `threading`, `socket` or `tests.timed_run`. The helper read a
  `from` import only by its module, so `from tests import timed_run` in the walk would have passed.
  It now also reads `from <module> import <name>` as `<module>.<name>`.

## The finding

One gap, fixed:

- **A fixture that overrides one above it and requests it was read as binding nothing.** The walk
  resolved a fixture's parameter by looking for the nearest fixture of that name, starting with the
  module that holds the requesting function. A fixture `runner(runner)` therefore found itself, still
  unbound, and stopped there. A timerless harness call through it passed the walk. The fix: when a
  fixture takes a parameter of its own name, the search for that parameter skips the module that
  defines the fixture and starts at the conftest above. `_Walk._fixture_binding` now takes the
  requesting function, and `_Walk._name_binding` passes it. Nothing else in the walk changed.

The rest of the intent held on review and on the suite:

- **Task 1** — the four calls are `status = harness.main(tmp_path, _run_readings())`, the diff of
  `tests/integration/test_timed_run.py` is those four lines and nothing else, and
  `grep -n 'harness\.main(tmp_path)'` on the file prints nothing and exits 1.
- **Tasks 2 to 4** — every `#### Behaviours to verify` line has a test that asserts it, and each walk
  rule was read against the design's six rules. The real-tree test is not vacuous. In a throwaway clone
  of the branch, with the call at line 90 of `tests/integration/test_timed_run.py` put back to
  `harness.main(tmp_path)`, the walk returned `['integration/test_timed_run.py:90: main called with no
  timer']`. The clone was removed afterwards.
- **Task 5** — `STAND_IN_DEADLINE_SECONDS = 30`. The deadline test's assertion keeps its form. The new
  test asserts no "printed no first line" finding, a finding naming the page, and nothing left behind.
  At 4 seconds it would fail on its first assertion. Neither test compares an elapsed time with a bar
  on the tracker's speed.
- **Task 6** — checked against the merge base. The harness's diff is empty, and so is the card's. The
  changed paths under the product are exactly the three files. None of `STOP_BOUND_SECONDS`,
  `PAGE_RETRY_SECONDS`, `REQUEST_TIMEOUT_SECONDS`, `README_DEADLINE_SECONDS`, `timeout=2` or
  `deadline_seconds = 0.5` is on a changed line. The by-hand `python3 tests/timed_run.py` run belongs to
  `development-implementation` on the owner's machine, where the marker records exit 0. This run did not
  repeat it, because the spec says a run elsewhere or under another load neither meets nor breaks it.

## Calls made

1. **Does a fixture that overrides one above it, and takes it as its own parameter, bind what the one
   it overrides binds?**
   - *Readings weighed:* (a) the parameter names the fixture itself, so it binds nothing until the
     fixture does, which is what the code did; (b) the parameter is the overridden fixture, as pytest
     resolves it, so it binds what that one binds.
   - *Taken:* (b). The design's Sub-job B rule 3 says the fixture is visible "where pytest makes it
     visible" and that fixtures chain. Its review notes say the walk "errs toward failing a call, never
     toward letting one through". Reading (a) lets a timerless call through a standard pytest idiom.
   - *Whose document:* the Architect's, `change_design.md` Sub-job B rule 3.
   - *If ruled the other way:* remove the two override tests and the `requested_by` parameter of
     `_Walk._fixture_binding`. The walk would again pass a timerless call made through such a fixture.
2. **Does "the import list names none of … `tests.timed_run`" cover `from tests import timed_run`?**
   - *Readings weighed:* (a) only an import whose module is written `tests.timed_run`; (b) any import
     that brings the harness module in by name.
   - *Taken:* (b). Both forms import the harness, and the plan's sentence is about what the walk
     imports, not how the import is spelled. The design's rule 3 itself treats `from tests import
     timed_run` as an import of the harness.
   - *Whose document:* the Tech Lead's, `tl_instruction.md` Task 4.
   - *If ruled the other way:* `_imported_names` goes back to adding only the `from` import's module.
     No other test changes.

## Test evidence

- An earlier run of the test command exited 1 and printed `Environment: owners-mac — no CI`.
  It was the red state, before the fix: 1 failed, 3614 passed, 2 skipped in 1339.80 s. The one failure
  was `test_a_fixture_that_overrides_one_above_and_requests_it_binds_like_it`. Ruff format, ruff check
  and mypy passed.
- The narrow run after the fix: `pytest products/tracker18/tests/architecture/`, 254 passed, with
  `test_trace.py` reading the module's docstrings and comments, the fix's new docstring included.
- The run the verdict rests on: the card's test command through the gate tool, after the fix. It
  exited 0, with the environment line above. Ruff format ("242 files already formatted"), ruff check
  ("All checks passed!") and mypy ("Success: no issues found in 28 source files") passed, and pytest
  reported 3615 passed, 2 skipped in 881.16 s.

## Carried, not this change's to fix

The plan and the design record two corrections owed to `docs/nfdr.md` § 5, QC-48, *verified by*: the
sentence that says the walk will be written with this change, and "because each defaults to
`time.perf_counter`", which holds for five of the eighteen functions. They belong to the NFDR's own
seat, and this run left them as they stand.
