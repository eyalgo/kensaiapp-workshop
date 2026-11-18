# Tech Lead instruction — measurement-seams: the timed-run harness takes its measurements handed in

**Category:** nfdr
**Behaviour:** changing
**Language resolution:** Python — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/python/README.md` opened, with every concern file it routes and `testing_python.md`; JavaScript — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/javascript/README.md` opened; no JavaScript file is in this change
**Product root:** `products/tracker18` — every path below is relative to it.
**Scope:** `main` in `tests/timed_run.py` takes one keyword-only measurement input per timed action, defaulting to the real one; the four rejecting tests hand their stand-in through it; two new tests prove the input contract.

---

## Project layout

```
products/tracker18/
  tests/
    timed_run.py                      ← modified (main + eight block runners + one alias)
    integration/
      test_timed_run.py               ← modified (four tests, one docstring, two new tests)
```

No parts table entry places `tests/` — placement follows change_design.md §2. No file is created. No other file changes (CP-451).

## TL Review Notes

Decisions that diverged from `change_design.md` / `change_spec.md` (each with its reason):

- **Atomic-landing pair kept as one task:** §3's Sub-job A (the harness) and Sub-job B (the tests) have no green point between them, so they are Task 1, not two. Task 1 is test-first: the tests edited and added are the red, the harness is the green.
- **Task added for the checks outside the suite:** §5's "Checks outside the suite" (CP-443, CP-444, CP-446, CP-451 and the CP-442 and CP-450 commands) are not asserted by any test, and CP-451 is true only while this change is built. They are Task 2, in the review-verified shape, so each carries its criterion. CP-451 is checked against the branch's merge base, never a pinned SHA. Without it these rules would travel as assumptions.
- **Behaviour locked:** the no-directory branch of `main` (§3, "no second call to `main`") is covered by no test, by the design's own reasoning (a test would write into the machine's temporary folder). It is listed under Task 1's `Held by review`, so it is read in the diff.
- **Hint carried, unchanged in substance:** §4's four hints for Sub-job A are folded into one `# Hint:` block, each point kept. The §4 row for Sub-job B's two new tests is carried as a hint too.
- **Gate command:** `project.md`'s `Test command:` was not run in full (the spec measured 13 cases at 415 s and says the suite takes minutes). Each task's gate names the targeted test file first, then the card's command. Both are the spec's own commands (CP-447).

No record is contradicted by the design, and no gap between spec and design was found: every rule CP-439 to CP-451 reaches Task 1 or Task 2.

## Corrections owed while there

- Owed outside this change's reach: none. `change_design.md` § *Records this change makes false* is `None`, and the walk turned up no stale sentence beyond the docstring CP-446 already routes into Task 1.

## Gate environment inputs

```json
{
  "languages": {"declared": ["python", "javascript"], "invoked": null},
  "ci": {"finding": "none", "inventory": "git ls-files filtered for .github/workflows, .gitlab-ci, .circleci, azure-pipelines, Jenkinsfile, .travis, bitrise, buildkite and .drone returned no file; .github holds only issue templates"},
  "decisions": {"override": null, "amd64": null},
  "candidates": [
    {"language": "python", "image": "docker.io/library/python",
     "image_source": {"root": "core",
                      "file": "doctrine/engineering/languages/python/environment.md",
                      "anchor": "Start a container from the official Python image, `docker.io/library/python`, tagged with CI's"}},
    {"language": "javascript", "image": "docker.io/library/node",
     "image_source": {"root": "core",
                      "file": "doctrine/engineering/languages/javascript/environment.md",
                      "anchor": "Start a container from the official Node image, `docker.io/library/node`, tagged with CI's Node"}}
  ],
  "guest": null
}
```

### Task 1: The harness's measurement inputs, and the tests that hand them in (`tests/timed_run.py`, `tests/integration/test_timed_run.py`)

**Dependencies:** None

**What to build:** `main` in `tests/timed_run.py` takes 16 keyword-only inputs, one per timed action in CP-439's order (`project_creates`, `task_add`, `task_edit`, `label_add`, `label_remove`, `name_save`, `comment_add`, `assignee_add`, `assignee_remove`, `status_move`, `status_filter`, `priority_sort`, `project_summary`, `task_delete`, `project_rename`, `project_delete`), after the existing `directory` and `timer`. Each defaults to the real measurement function, named in the signature. A `Measurement` alias (a callable returning `list[Timed]`, called by keyword only) types them. The eight block runners (`_run_new_actions`, `_run_move`, `_run_filter`, `_run_sort`, `_run_summary`, `_run_delete`, `_run_rename`, `_run_project_delete`) take their measurement, and their other collaborators, keyword-only with no default. `main(None, …)` runs the same body as `main(directory, …)` with no second call to `main`. Every measurement is called by keyword: `site=`, `saved_data=`, `timer=`, plus `to_time=` for the project creates and `today=` for the Summary (the harness's `_local_today`). Each is called once, after its action's fixture line is printed, except the creates, which are called before any line. Its result goes straight to `verdict(results, LIMIT_SECONDS)`. In `tests/integration/test_timed_run.py`, the four rejecting tests hand a hand-written stand-in through the matching input and drop the `monkeypatch` parameter and the `setattr`; the rename test's docstring loses its "no seam" sentence and the reason built on it. Two new tests are added. Nothing else in either file changes: no measurement, fixture, constant, label, report line or `verdict`, and not the two timing tests the next station owns (`test_timed_run_exercises_and_reports_task_volume`, `test_timed_run_reports_name_save_and_landing_at_exact_volume`).

#### Behaviours to verify (developer edits and adds tests in `tests/integration/test_timed_run.py`)

- `test_timed_filter_failures_reach_main_verdict` (modified; the same 3 ids: refused apply, inexact landing, changed bytes) — layer 3 Application — fakes: a timer (`_run_readings()`, a `Ticks`) handed as `main`'s `timer`; a hand-written function stand-in handed as `status_filter=`, driving the real `measure_task_filter` through the case's `Intercept` site — `main` returns 1, the filter's row reads `refused or failed`, and the same output slices carry no `refused` or `over` line, as today.
- `test_timed_sort_failures_reach_main_verdict` (modified; the same 3 ids) — layer 3 Application — fakes: the same timer; a stand-in handed as `priority_sort=`, driving the real `measure_task_sort` — the same four assertions as today.
- `test_timed_run_includes_summary_failure_in_exit_status` (modified; the same 4 ids: refused, failed, corrupt, mutating) — layer 3 Application — fakes: the same timer; a stand-in handed as `project_summary=`, driving the real `measure_project_summary` and passing `today` through — the same assertions as today.
- `test_a_failed_rename_or_other_action_makes_the_run_exit_nonzero` (modified; the same 3 ids: rename, delete, project delete) — layer 3 Application — fakes: the same timer; a stand-in handed as `project_rename=`, `task_delete=` or `project_delete=` per case, driving that real measurement through an `Intercept` site that refuses — `main` returns 1 and a line ends ` — refused or failed`. The docstring carries no sentence that `main` offers no seam (CP-446).
- `test_main_hands_each_measurement_what_the_real_one_receives` (new) — layer 3 Application — fakes: the timer `_run_readings()`; 16 recording stand-ins, one per input, each delegating to the real measurement read off the harness module, recording the keywords it received and the lines printed before it was called — one whole run with all 16 handed in: each is called once, in CP-439's order; the creates receive exactly `site`, `to_time` and `timer`, with `to_time == harness.specs()`; the Summary receives exactly `site`, `saved_data`, `timer` and `today`, with `today is harness._local_today`; every other action receives exactly `site`, `saved_data` and `timer`; each `saved_data` is on that action's own location under the run's directory (§3's table); each `timer` is the very timer handed to `main`; each call except the creates comes right after its action's fixture line is printed, and the creates are called before any line; `main` returns 0; the run prints the same labels, in the same order, as the `whole_run` fixture's run.
- `test_main_prints_a_handed_in_creates_measurements_rows` (new) — layer 3 Application — fakes: the timer `_run_readings(creates=())`; a scripted `project_creates` stand-in that reads no timer and returns its own `Timed` rows, one with `created` false — the run's first lines are exactly the stand-in's rows, each printed by `verdict` (the refused one ending ` — refused or failed`); `main` returns 1; every later line has the label it has in the `whole_run` fixture's run, and none reads `refused` or `over`.
- `main(tmp_path)` and `main(tmp_path, _run_readings())` still give the same output and status (CP-440) — layer 3 Application — fakes: none beyond the timer — carried by the existing `whole_run` fixture's tests, which call `main` with those positional inputs and must stay green and unedited.

#### Held by review

- The no-directory branch of `main` runs one body shared with the directory branch and calls no second `main` — covered by no test, because a test of `main()` writes into the machine's temporary folder rather than the test's own. Held by reading the diff of `main`: the `directory is None` branch opens the temporary directory and runs the same body, with every input reaching it.
- The eight block runners take no default on any parameter, and `main` alone carries the defaults — held by reading the diff.

#### Implement

Infer from failing tests.

```
# Hint:
# - Each input's default is the real module-level function, named in the signature. It is not
#   None resolved in the body: a lookup at call time would keep the module-name swap alive.
#   All the real functions are defined above `main`. Choose local names in the body that differ
#   from the input names (`creates`, the local holding the creates' rows today, is the case
#   to check).
# - Call every measurement by keyword. The four real measurements that take positional arguments
#   today (measure_task_volume, measure_task_edit, measure_label_add, measure_label_remove)
#   already accept the same names as keywords, so they need no edit. The label loop pairs
#   LABEL_ADD with the label_add input and LABEL_REMOVE with label_remove, in place of the module
#   names.
# - The eight runners take their collaborators keyword-only (directory, timer, clock, the
#   measurement or measurements they run, and `today` for the Summary), and none has a default.
#   _run_new_actions takes its three measurements and pairs each with its fixture opener and
#   report as it does now.
# - For the no-directory branch, open the temporary directory and run the one body the directory
#   branch runs, so no forwarding list can fall out of step.
# - In the new tests, a recording stand-in delegates to the real measurement, read off the
#   harness module, with the keywords it received, so it consumes the timer's readings as the real
#   one does and `_run_readings()` stays aligned. A scripted creates stand-in that reads no timer
#   needs `_run_readings(creates=())`. A stand-in can learn which lines were printed before it was
#   called from `capsys.readouterr()`, provided the test keeps every chunk it reads so the whole
#   output can still be compared at the end.
```

#### Verification gate

Run `uv run --locked --project products/tracker18 pytest products/tracker18/tests/integration/test_timed_run.py`, then the card's command, `uv run --locked --project products/tracker18 pytest products/tracker18/tests/`.

Pass criteria: the four modified tests keep their 13 ids and pass; the two new tests pass; no new failures elsewhere, including `tests/architecture/test_reach.py` (`test_no_test_patches_a_product_module`) and `tests/architecture/test_contract_fakes.py`. A failure of only `test_timed_run_exercises_and_reports_task_volume` or `test_timed_run_reports_name_save_and_landing_at_exact_volume`, with `os.getloadavg()[0]` above 12 for that run, is decided by a repeat at lower load; any other failure is this change's (CP-447).

### Task 2: The checks that hold outside the suite (`tests/timed_run.py`, `tests/integration/test_timed_run.py`)

**Dependencies:** Task 1

**What to build:** nothing new to write. This task is the review of Task 1's finished tree against the spec rules no test asserts.

#### Deliverables verified by review (no test asserts these — the gate is the diff and the commands)

- `tests/integration/test_timed_run.py` carries no harness patch — `grep -nE "monkeypatch.setattr\(harness" tests/integration/test_timed_run.py`, run from the product root, prints nothing and exits 1 (CP-444).
- `tests/integration/test_timed_run.py` says nowhere that `main` has no seam — `grep -n "no seam" tests/integration/test_timed_run.py` prints nothing (CP-446).
- The four tests keep their 13 ids — `uv run --locked pytest --collect-only -q` on the four test functions lists the same 13 ids as at the base (CP-445).
- `tests/timed_run.py`'s constant block is unchanged — `git diff "$(git merge-base main HEAD)" -- products/tracker18/tests/timed_run.py` shows `LIMIT_SECONDS = 1.0`, `TASK_VOLUME = 1000` and `COMMENTS_PER_TASK = 20` untouched (CP-443).
- No measurement function, fixture, label, report line or `verdict` changed — the same diff shows edits only in `main`, the eight block runners and the `Measurement` alias (CP-443, the design's Sub-job A scope).
- Only two files changed under `products/` — `git diff --stat "$(git merge-base main HEAD)" HEAD -- products/` lists only `products/tracker18/tests/timed_run.py` and `products/tracker18/tests/integration/test_timed_run.py`, and nothing under `products/tracker17/` (CP-451).
- The operator's run is unchanged — `python3 tests/timed_run.py`, from the product root, prints 106 lines with the base's labels in the base's order and exits 0 on an unloaded machine (CP-442). Under heavy load an over-limit row is a load failure, not this change's; a repeat at lower load decides it.
- The finished tree is clean under Ruff — `uv run --locked ruff format --check .` and `uv run --locked ruff check .`, from the product root, both exit 0 (CP-450).

#### Implement

Verified by review — no test.

#### Verification gate

Run each command the deliverables above name, then the card's command, `uv run --locked --project products/tracker18 pytest products/tracker18/tests/`.

Pass criteria: every criterion above is met on reading the diff and the commands' output; the full suite has no new failures.
