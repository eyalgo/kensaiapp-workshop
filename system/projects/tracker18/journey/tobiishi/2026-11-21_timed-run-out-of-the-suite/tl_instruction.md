# Tech Lead instruction — timed-run-out-of-the-suite: take the timed-run measurement out of the suite

**Category:** nfdr
**Behaviour:** changing
**Language resolution:** Python — step 1, `project.md` `Languages:` — `python/README.md` opened, its six concern files and `testing_python.md` read; JavaScript — step 1, `project.md` `Languages:` — `javascript/README.md` opened, and the change writes no JavaScript; Shell — step 1, `project.md` `Languages:` — `shell/README.md` opened, and the change writes no shell
**Product root:** `products/tracker18` — every path below is relative to it, unless it says otherwise.
**Scope:** three test files change and no part of the tracker does: four calls in `tests/integration/test_timed_run.py` hand the harness a timer; a new layer-6 walk, `tests/architecture/test_harness_timers.py`, fails on any test that calls the harness with no timer (NFDR QC-48); `STAND_IN_DEADLINE_SECONDS` in `tests/integration/test_fresh_clone.py` rises from 4 to 30 (NFDR RN-28). "The harness" is `tests/timed_run.py`, and it is not edited.

---

## Project layout

```
products/tracker18/
  tests/
    timed_run.py                      (unchanged — the harness; read by the walk, never edited)
    architecture/
      test_harness_timers.py          ← new
    integration/
      test_timed_run.py               ← modified (four calls)
      test_fresh_clone.py             ← modified (one constant, one new test)
```

No directory or `__init__.py` is created: `tests/architecture/` exists and holds its modules flat, and `tests` is a namespace package on the import path. No parts table owns test code (`docs/SDD.md` § 3 places `tests/` in the root unit's frame beside the six parts), so placement follows `change_design.md §2`.

## TL Review Notes

Decisions that diverged from `change_design.md` / `change_spec.md` (each with its reason):

- **Task split:** §3's Sub-job B bundles three responsibilities in one file: the walk's core (what it reads, the harness's function set, what counts as a timer, the verdict), the binding of names to the harness (imports, assignments, fixtures), and the proof on the real tree. Split into Task 2 (core), Task 3 (bindings) and Task 4 (real tree and the walk's own constraints). Each task's tests fail and pass without the next task. Task 3 uses Task 2's entry, and Task 4 uses Tasks 1 and 3.
- **Behaviour added (Task 2):** §3 rule 1 skips the harness file when the folder holds it, and §5 has no test for that. Added `test_the_harness_file_inside_the_folder_is_not_read`. Also added `test_findings_come_in_path_then_line_order` and `test_one_finding_per_call_when_a_module_holds_several`, because §3 rule 6 fixes the order and the one-line-per-call form and no §5 row asserts either.
- **Behaviour added (Task 3):** §3 rule 3 names forms that §5 gives no test: a plain `import tests.timed_run` read as `tests.timed_run.<f>(…)`, `from tests import timed_run [as X]`, `from tests.timed_run import *`, a `yield` fixture, a fixture renamed by `name=`, and fixtures that chain across modules (the fixpoint). Each has a test in Task 3. A syntax the design reads and no test exercises is one nobody notices breaking.
- **Task order and the already-green shape (Task 1):** the design's build sequence puts the four-call edit first, and I keep it, because Task 4's real-tree test passes only after it. The four tests pass at the base on a quiet machine (Verified Claims: 4 passed), so no test of theirs can go red before the edit. Written in the already-green shape, with the `Reason:` line. The property the edit buys, that no call hands in no timer, is asserted by Task 4's real-tree test, and the grep in Task 1's gate checks the four lines in the meantime.
- **Task 4 is already green too:** the real-tree walk and the walk's import-list check pass on arrival, since Tasks 1 and 3 deliver what they assert. Written in the already-green shape. The walk cannot pass vacuously: it fails on a tree where it finds no harness call (Task 2's empty-case tests), and the `harness` fixture's `importlib.import_module` binding is what makes it find the tree's 151 harness-call lines.
- **Task 5 is test-first:** the new 10-second stand-in test fails at the base, where the deadline is 4 and the run reports "printed no first line", and passes once the constant is 30. So the test is the red and the constant is the green, in that order.
- **Task 6 added (review-verified):** the spec's "what stays as it is" rules (CP-520, CP-521, CP-522: the harness file, the card, the other wait bounds, nothing outside the three files) hold only while this change is built. They are carried as deliverables verified by review, each with a command checked against the branch's merge base, and never as suite tests.
- **Hint for Task 1 moved:** §4's hint for the four calls sits in the task's `**What to build:**`, not in `#### Implement`, because the already-green marker is exact and takes a `Reason:` line and no `# Hint:` block. Its content is unchanged.
- **Hint carried and split:** §4's rows for B are carried into the tasks whose code they shape: the harness read and the `*` / `**` counting into Task 2, the binding fixpoint into Task 3. §4's pointer-sweep row for the new module is in Task 2, because the module is created there and the suite must stay green from that commit.
- **Gate command checked, no divergence:** the card's `Test command:` collects 3,575 tests from the worktree root, and `ruff format --check` and `ruff check` pass on the branch's tree. It measures what the spec's claims measured. The new module is inside both ruff gates (line length 100, double quotes).

## Corrections owed while there

- Owed outside this change's reach: `docs/nfdr.md` § 5, QC-48, *verified by* — "The walk is written with the change that takes the measurement out of `tests/integration/test_timed_run.py`, whose four tests at lines 90, 221, 502 and 803 run it today." goes false when this change lands → it should say that the walk is `tests/architecture/test_harness_timers.py` and that no test the suite runs calls the harness with no timer.
- Owed outside this change's reach: `docs/nfdr.md` § 5, QC-48, *verified by* — "because each defaults to `time.perf_counter`" is false at the base, and this change does not make it so. Five of the harness's eighteen `main`, `measure_` and `timed_` functions default `timer` (`main`, `measure_task_volume`, `measure_task_edit`, `measure_label_add`, `measure_label_remove`), and the other thirteen take it as a keyword with no default → "because five of them default it to `time.perf_counter` and the rest require it".

## Gate environment inputs

```json
{
  "languages": {"declared": ["python", "javascript", "shell"], "invoked": null},
  "ci": {
    "finding": "none",
    "inventory": "git ls-files, filtered for a hosted CI folder or file (.github, .gitlab-ci, .circleci, Jenkinsfile, azure-pipelines, .travis, bitbucket-pipelines, buildkite, .drone, appveyor, cloudbuild) or a ci or workflow yaml, returned 0 lines on the change's branch"
  },
  "decisions": {"override": null, "amd64": null},
  "candidates": [],
  "guest": null
}
```

---

### Task 1: The four timerless calls hand the harness a timer (`tests/integration/test_timed_run.py`)

**Dependencies:** None

**What to build:** in each of `test_timed_run_exercises_and_reports_task_volume`, `test_timed_run_reports_edit_and_landing_at_exact_volume`, `test_timed_run_reports_label_add_and_remove_at_volume` and `test_timed_run_reports_name_save_and_landing_at_exact_volume`, the call `status = harness.main(tmp_path)` (lines 90, 221, 502 and 803 on the base) hands `main` the file's own whole-run readings timer, `_run_readings()`, as its second argument. Nothing else in the file changes: no assertion, no helper, no other test. `_run_readings()` holds exactly the readings one full passing run takes, each under the bar, and `Ticks` raises `StopIteration` when it runs out, so a timer with fewer readings breaks the run for a reason that is not the test's. The spec's constructed tree used this timer and passed. The helper is defined below the four tests, which is fine, because the name is read when the test runs.

#### Behaviours to verify (the four existing tests, unchanged in every assertion)

- `test_timed_run_exercises_and_reports_task_volume` — layer 3 — fakes: the timer `_run_readings()`, handed to `main` — exit status `0`, 1,001 tasks saved with 1,000 of 20 comments, both report lines present, no `over` and no `refused` in the report.
- `test_timed_run_reports_edit_and_landing_at_exact_volume` — layer 3 — fakes: the timer `_run_readings()`, handed to `main` — every assertion it makes on the base, word for word.
- `test_timed_run_reports_label_add_and_remove_at_volume` — layer 3 — fakes: the timer `_run_readings()`, handed to `main` — both label fixtures at 1,000 tasks of 20 comments, both length lines, and no `over` or `refused` in the report.
- `test_timed_run_reports_name_save_and_landing_at_exact_volume` — layer 3 — fakes: the timer `_run_readings()`, handed to `main` — every assertion it makes on the base, word for word.

#### Implement

Tests cannot go red.

Reason: the four tests pass at the base on a quiet machine (4 passed in the spec's Verified Claims), so no test of theirs fails before the edit. The edit changes only where the readings come from, which the walk in Task 4 asserts for the whole suite. The grep in the gate below checks it for these four lines until then.

#### Verification gate

Run the `Test command:` from `project.md`; the narrow run during the task is, from the change worktree's root, `uv run --locked --project products/tracker18 pytest products/tracker18/tests/integration/test_timed_run.py`.

Pass criteria: the four tests pass and every other test in the file is unchanged and passes; from `products/tracker18`, `grep -n 'harness\.main(tmp_path)' tests/integration/test_timed_run.py` prints nothing and exits 1; `git diff` of the file shows only the four call lines changed; no new failures elsewhere.

---

### Task 2: The walk's core (`tests/architecture/test_harness_timers.py`)

**Dependencies:** None

**What to build:** the new layer-6 module, created here, with its opening docstring and the module-level entry `timerless_harness_calls(folder: Path, harness: Path) -> list[str]`. Given a folder and the harness file, it reads every `*.py` file under the folder at any depth, except the file that is the harness (compared by resolved path), parses each with `ast`, and returns one finding line per harness call that hands in no timer, in the form `<path under the folder, POSIX form>:<line>: <f> called with no timer`, in path then line order. The harness's function set is read from the harness file's own syntax tree: every top-level `def` named `main` or beginning `measure_` or `timed_`, each with the positional index of its `timer` parameter, or none when `timer` is keyword-only. A call is a harness call, in this task, when it is made through a module name bound by `import tests.timed_run` (plain, or `as X`). Task 3 adds the other ways a name is bound. A call hands in a timer by a keyword named `timer`, by an argument in the place of the function's `timer` index (each item of a `*` list or tuple display taking one place), or by the constant key `"timer"` in a `**` dict display. A `*` or `**` argument that is not a display shows no timer. When the folder holds no module, the entry returns one line saying it read no module. When its modules hold no harness call, it returns one line saying so. The opening docstring names SRS NFR-1 and AC-15 as what it checks and NFDR QC-48 as its clause. The walk imports only `ast`, `pathlib` and `pytest` at most, reads files only, starts nothing and reads no clock.

#### Behaviours to verify (developer adds tests to `tests/architecture/test_harness_timers.py`)

- `test_a_main_call_with_no_timer_fails_naming_its_module_and_line` — layer 6 — fakes: none (a folder under the test's `tmp_path`, the product's real harness path) — a module `test_planted.py` whose line 1 is `import tests.timed_run as harness` and whose line 2 is `harness.main(tmp_path)` gives a finding that names `test_planted.py` and line 2.
- `test_a_module_in_a_subfolder_is_named_by_its_path_under_the_folder` — layer 6 — fakes: none — the same call in `sub/test_planted.py` is named `sub/test_planted.py`.
- `test_a_measure_call_with_no_timer_fails` — layer 6 — fakes: none — `harness.measure_task_volume(site, saved_data)` is a finding.
- `test_a_timed_call_with_no_timer_fails` — layer 6 — fakes: none — `harness.timed_creates(site=s, to_time=[])` is a finding.
- `test_every_form_that_hands_in_a_timer_passes` — layer 6 — fakes: none — one folder holding `harness.main(tmp_path, ticks)`, `harness.measure_task_edit(site, data, ticks)`, `harness.measure_comment_add(site=s, saved_data=d, timer=ticks)`, `harness.main(tmp_path, **{"timer": ticks})`, `harness.main(tmp_path, *[ticks])` and `harness.main(tmp_path, ticks, **handed_in)` gives no finding.
- `test_a_mapping_unpacked_by_name_shows_no_timer` — layer 6 — fakes: none — `harness.main(tmp_path, **handed_in)` is a finding.
- `test_a_star_argument_that_is_not_a_display_makes_later_places_unknown` — layer 6 — fakes: none — `harness.main(*args, ticks)` is a finding.
- `test_an_empty_star_display_hands_in_no_timer` — layer 6 — fakes: none — `harness.main(tmp_path, *[])` is a finding.
- `test_a_keyword_only_timer_has_no_place` — layer 6 — fakes: none — `harness.measure_comment_add(s, d, ticks)` is a finding, because that function's timer is keyword-only.
- `test_the_function_set_is_the_harnesss_own` — layer 6 — fakes: a planted harness file under `tmp_path`, handed in as the harness path — a planted harness that defines `measure_new_action(*, site, saved_data, timer)`, and a module calling `h.measure_new_action(site=s, saved_data=d)`, is a finding, with no edit of the walk.
- `test_the_harness_file_inside_the_folder_is_not_read` — layer 6 — fakes: a planted harness file inside the folder it is handed — a timerless call written inside that file gives no finding, and a timer-handing call in a sibling module passes.
- `test_findings_come_in_path_then_line_order` — layer 6 — fakes: none — two modules, each holding two timerless calls, give four lines in path then line order.
- `test_an_empty_folder_fails` — layer 6 — fakes: none — the entry returns the "read no module" line.
- `test_a_folder_whose_modules_hold_no_harness_call_fails` — layer 6 — fakes: none — the entry returns the "no harness call" line.

#### Implement

Infer from failing tests.

# Hint: read the harness with `ast`, never by importing it. Importing would run the harness module's top level and is not needed for a signature. The `timer` index is its position in `posonlyargs + args`. A `timer` in `kwonlyargs` has no positional place. Count places by walking `call.args` in order with a running place counter: a `Starred` whose value is an `ast.List` or `ast.Tuple` adds its items one by one, and a nested `Starred` display is handled the same way, recursively. Any other `Starred` stops the counter, and the counter runs only to the first unknown place. `call.keywords` with `arg is None` are the `**` arguments, and only an `ast.Dict` whose keys include `ast.Constant("timer")` counts. The walk is handed both paths and reaches nothing else, with nothing hidden behind a default.

# Hint: `tests/architecture/test_trace.py` reads every docstring and comment of the new module on each run. In them, no `CP-` number and no bare `T` or `P` plus digit token may appear, and every path written must resolve from the product root, so write `tests/timed_run.py` and `tests/conftest.py`, never `timed_run.py`, `conftest.py` or a planted file's name. The planted modules' text lives in string literals, which the sweep does not read. A planted text must not be a function's first statement, because the sweep would read it as a docstring. Open the module with `from __future__ import annotations` after the docstring, as the product's other architecture modules do.

#### Verification gate

Run the `Test command:` from `project.md`; the narrow runs during the task are, from the change worktree's root, `uv run --locked --project products/tracker18 pytest products/tracker18/tests/architecture/test_harness_timers.py` and the same with `products/tracker18/tests/architecture/test_trace.py` in its place.

Pass criteria: this task's tests pass; `test_trace.py` passes with the new module in the tree (its docstring names SRS NFR-1, AC-15 and NFDR QC-48); `ruff format --check` and `ruff check` pass on it; no new failures elsewhere.

---

### Task 3: How a name comes to be bound to the harness (`tests/architecture/test_harness_timers.py`)

**Dependencies:** Task 2

**What to build:** the walk reads the three ways a walked module can bind a name to the harness module or to one of its functions, and reads a call made through such a name as a harness call. **Import:** `import tests.timed_run as X`; a plain `import tests.timed_run`, which makes `tests.timed_run.<f>(…)` a harness call; `from tests import timed_run [as X]`; `from tests.timed_run import <f> [as X]`; `from tests.timed_run import *`, which binds every function of the set under its own name; a relative import such as `from ..timed_run import main` in `<folder>/integration/x.py`, resolved by reading the walked folder as the package `tests`; and a call of `importlib.import_module` with the constant string `"tests.timed_run"` (spelled with `importlib` under any name an `import` gives it, or as `import_module` under any name a `from importlib import` gives it), which binds the target it is assigned to or the fixture that returns it. **Assignment:** `Y = <e>` or `Y: <type> = <e>`, where `<e>` is a bound name, `<module name>.<f>` for `<f>` in the set, or the `import_module` call. **Fixture:** a function decorated `@pytest.fixture` or `@pytest.fixture(…)`, or by `fixture` imported from `pytest` under any name, whose `return` or `yield` value is a bound expression; its fixture name is the function's name, or the constant `name=` its decorator gives; a parameter of that name, on any function, binds that name inside that function; a fixture is visible in its own module and, when defined in a `conftest.py`, in every module in that file's folder and below. `getattr(<module name>, "<f>")` with a constant string is a harness call too. A name built at run time, such as an f-string handed to `getattr`, and a same-named function of another module (the tracker's own `main.main()`) are outside the walk's domain and never fail it.

#### Behaviours to verify (developer adds tests to `tests/architecture/test_harness_timers.py`)

- `test_an_import_of_the_harness_under_another_name_is_read` — layer 6 — fakes: none (a planted folder) — `import tests.timed_run as h` then `h.main(tmp_path)` is a finding.
- `test_a_plain_import_of_the_harness_is_read_by_its_full_name` — layer 6 — fakes: none — `import tests.timed_run` then `tests.timed_run.main(tmp_path)` is a finding.
- `test_a_from_import_of_the_harness_module_is_read` — layer 6 — fakes: none — `from tests import timed_run [as X]` then a timerless call through it is a finding.
- `test_an_import_of_one_function_is_read_through_the_name_it_gives` — layer 6 — fakes: none — `from tests.timed_run import measure_task_volume` then `measure_task_volume(site, saved_data)` is a finding.
- `test_a_renamed_function_import_is_read_through_the_new_name` — layer 6 — fakes: none — `from tests.timed_run import main as go` then `go(tmp_path)` is a finding.
- `test_a_star_import_binds_every_function_of_the_set` — layer 6 — fakes: none — `from tests.timed_run import *` then `main(tmp_path)` is a finding.
- `test_a_relative_import_is_read_with_the_folder_as_the_tests_package` — layer 6 — fakes: none — `from ..timed_run import main` in a subfolder module, then `main(tmp_path)`, is a finding.
- `test_an_assignment_from_a_bound_name_is_read` — layer 6 — fakes: none — `run = h.main` then `run(tmp_path)` is a finding.
- `test_a_fixture_that_returns_the_harness_module_is_read` — layer 6 — fakes: none — a fixture written as the tree writes it, `importlib.import_module("tests.timed_run")`, defined in the planted folder and taken as the parameter `runner`, then `runner.measure_task_volume(site, saved_data)`, is a finding.
- `test_a_yield_fixture_binds_like_a_return_fixture` — layer 6 — fakes: none — the same fixture written with `yield` is read.
- `test_a_fixture_renamed_by_its_decorator_binds_under_that_name` — layer 6 — fakes: none — `@pytest.fixture(name="runner")` on a function of another name binds `runner`.
- `test_fixtures_chain_across_modules` — layer 6 — fakes: none — a `conftest.py` fixture returning another fixture's value, used by a module read earlier, still binds (the fixpoint runs across modules).
- `test_a_conftest_fixture_is_visible_to_a_module_in_a_subfolder` — layer 6 — fakes: none — a `conftest.py` fixture is read in `sub/test_x.py`.
- `test_a_getattr_with_a_constant_name_is_a_harness_call` — layer 6 — fakes: none — `getattr(h, "main")(tmp_path)` is a finding.
- `test_a_function_name_built_at_run_time_is_outside_the_domain` — layer 6 — fakes: none — `getattr(harness, f"measure_label_{action}")(site, saved_data)`, beside a timer-handing call, gives no finding.
- `test_the_trackers_own_main_is_not_a_harness_call` — layer 6 — fakes: none — `main.main()` through `import main`, beside `harness.main(tmp_path, ticks)`, gives no finding.
- `test_a_fixture_defined_in_another_module_is_not_visible_here` — layer 6 — fakes: none — a parameter named like a fixture defined in another, non-`conftest.py` module is not bound, so `harness.main()` through it gives no finding.

#### Implement

Infer from failing tests.

# Hint: keep a per-module map from name to what it binds to, either the module or one function. Grow it from imports, then assignments, then fixtures, and repeat over all walked modules until one pass adds nothing, because a fixture in a `conftest.py` can feed a module read earlier. Fixture parameters bind per function: collect them from the function's `args`, `posonlyargs` and `kwonlyargs`, and look a call's names up in its enclosing function's parameter bindings before the module's own. The walk is name-based and ignores flow order, so a name bound to the harness anywhere in a module stays bound everywhere in it, which errs toward failing a call and never toward letting one through.

#### Verification gate

Run the `Test command:` from `project.md`; the narrow run during the task is, from the change worktree's root, `uv run --locked --project products/tracker18 pytest products/tracker18/tests/architecture/test_harness_timers.py`.

Pass criteria: Task 2's tests and this task's tests pass; `ruff format --check` and `ruff check` pass; no new failures elsewhere.

---

### Task 4: The walk on the product's tree, and what it does not do (`tests/architecture/test_harness_timers.py`)

**Dependencies:** Task 1, Task 3

**What to build:** the tests that hold the walk to the product's own `tests/` and to its read-only promise. The real-tree test hands the walk the product's `tests/` and `tests/timed_run.py`, both found from the module's own location, as the product's other architecture modules find theirs. The import-list test reads the new module's own syntax tree.

#### Behaviours to verify (developer adds tests to `tests/architecture/test_harness_timers.py`)

- `test_no_test_in_the_suite_calls_the_harness_with_no_timer` — layer 6 — fakes: none (the product's own `tests/` and `tests/timed_run.py`) — `timerless_harness_calls(tests, harness) == []`. The empty list also shows the walk found harness calls on the tree, since finding none is itself a finding, so the `harness` fixture's `importlib.import_module` binding in `tests/integration/test_timed_run.py` is read, and so are the line-5412 and line-5968 forms that hand the timer through `**` unpacking.
- `test_the_walk_imports_nothing_that_reads_a_clock_or_starts_a_process` — layer 6 — fakes: none — the new module's own import list, read from its syntax tree, names none of `time`, `datetime`, `subprocess`, `multiprocessing`, `threading`, `socket` or `tests.timed_run`.

#### Implement

Tests cannot go red.

Reason: the real-tree test asserts what Task 1 (the four calls hand in a timer) and Task 3 (the `import_module` binding is read) deliver, and the import-list test asserts a property of the module Task 2 created. Neither can be made to fail first without undoing a task above. The walk cannot pass vacuously: Task 2's empty-case tests fail it on a folder where it finds no harness call.

#### Verification gate

Run the `Test command:` from `project.md`; the narrow run during the task is, from the change worktree's root, `uv run --locked --project products/tracker18 pytest products/tracker18/tests/architecture/`.

Pass criteria: the whole `tests/architecture/` folder passes, with the real-tree test among them, in particular `test_trace.py` over the finished module; no new failures elsewhere.

---

### Task 5: The fresh-clone stand-in deadline (`tests/integration/test_fresh_clone.py`)

**Dependencies:** None

**What to build:** `STAND_IN_DEADLINE_SECONDS = 4` (line 456 on the base) becomes `30`, so every reader of the constant reads the new value, and the assertion in `test_a_run_that_prints_nothing_fails_at_its_deadline` (`elapsed < STAND_IN_DEADLINE_SECONDS + STOP_BOUND_SECONDS + 5`, line 545 on the base) keeps its form and now bounds the run at 45 seconds, under the 60 seconds its stand-in sleeps. One new test is placed beside that one. `STOP_BOUND_SECONDS`, `PAGE_RETRY_SECONDS`, `REQUEST_TIMEOUT_SECONDS`, `README_DEADLINE_SECONDS`, the `timeout=2` at line 119 and the `deadline_seconds = 0.5` at line 637 are not touched.

#### Behaviours to verify (developer adds the new test to `tests/integration/test_fresh_clone.py`)

- `test_a_first_line_printed_after_ten_seconds_is_inside_the_deadline` — layer 2 — fakes: a stand-in tracker in the test's own `tmp_path`, as the file's other stand-in tests (run through `_stand_in_run`; it sleeps 10 seconds, prints its first line, then sleeps 60) — no finding says "printed no first line", a finding names the page (the stand-in serves none), and nothing of the run is left behind. It asserts which findings the run gives and compares no elapsed time with a bar.
- `test_a_run_that_prints_nothing_fails_at_its_deadline` (existing, unchanged) — layer 2 — fakes: as above — still finds "printed no first line" and ends under 45 seconds, so the run ended at its deadline and not at the stand-in's 60-second end.

#### Implement

Infer from failing tests.

#### Verification gate

Run the `Test command:` from `project.md`; the narrow run during the task is, from the change worktree's root, `uv run --locked --project products/tracker18 pytest products/tracker18/tests/integration/test_fresh_clone.py`.

Pass criteria: the new test and the existing deadline test pass; every other test in the file passes unchanged; no new failures elsewhere.

---

### Task 6: What the change leaves as it was (`tests/timed_run.py`, `project.md`, every other bound)

**Dependencies:** None

**What to build:** nothing is written. This task states the deliverables that hold only while this change is built and are checked on the branch, by the developer and by code integrity, each against the merge base and never a pinned SHA. Every command runs in the instance worktree, which holds the in-repo product.

#### Deliverables verified by review (no test asserts these — the gate is the diff)

- The harness is not edited — `git diff "$(git merge-base main HEAD)" -- products/tracker18/tests/timed_run.py` prints nothing. The command also sees an edit not yet committed.
- The harness's by-hand run still passes — `python3 tests/timed_run.py`, run from `products/tracker18` at `development-implementation` on the owner's machine, exits 0. A run elsewhere, or under another load, neither meets nor breaks this.
- The card is not edited — `git diff "$(git merge-base main HEAD)" -- system/projects/tracker18/project.md` prints nothing, and the card's `Test command:` exits 0 at the suite gate.
- The change touches three test files and one new one — `git diff --name-only "$(git merge-base main HEAD)" -- products/tracker18` lists exactly `tests/architecture/test_harness_timers.py`, `tests/integration/test_fresh_clone.py` and `tests/integration/test_timed_run.py`, each under `products/tracker18/`.
- `test_fresh_clone.py` changes the one constant and adds the one test, and no other bound — `git diff "$(git merge-base main HEAD)" -- products/tracker18/tests/integration/test_fresh_clone.py` shows the line `STAND_IN_DEADLINE_SECONDS = 30` and the added test, and `STOP_BOUND_SECONDS = 10`, `PAGE_RETRY_SECONDS = 0.1`, `REQUEST_TIMEOUT_SECONDS = 2`, `README_DEADLINE_SECONDS = 600`, `timeout=2` and `deadline_seconds = 0.5` appear in it only as context lines.
- `test_timed_run.py` changes only the four call lines — `git diff "$(git merge-base main HEAD)" -- products/tracker18/tests/integration/test_timed_run.py` shows four changed lines, each `status = harness.main(tmp_path, _run_readings())`, and nothing else.
- No test this change adds or changes compares a duration with a bar — read in the diff: the four edited tests, the walk's tests and the one stand-in test hold none. The one comparison the change touches, in the deadline test, bounds how long a test waits and keeps its form.

#### Implement

Verified by review — no test.

#### Verification gate

Run the `Test command:` from `project.md`.

Pass criteria: every criterion above is met on reading the diff, and the by-hand run exits 0 on the owner's machine; the full suite has no new failures.
