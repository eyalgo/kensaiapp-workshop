# Change Spec — the timed-run harness takes its measurements handed in

**Date:** 2026-11-18
**Category:** nfdr
**Behaviour:** changing
**Request:** Make the timed-run harness take its measurements handed in. Today `main` in `products/tracker18/tests/timed_run.py` calls module-level measurement functions (the task filter, the task sort, the project summary and the others), and four tests in `products/tracker18/tests/integration/test_timed_run.py` reject a measurement by swapping one out with `monkeypatch.setattr(harness, …)`. Give `main` a parameter for each measurement it takes, defaulting to the real one so running `python3 tests/timed_run.py` is unchanged, and rewrite those four tests to pass a hand-written fake for the parameter instead. When it is done, `grep -nE "monkeypatch.setattr\(harness" tests/integration/test_timed_run.py` run from the product root prints nothing, the tests still reject the same measurements they reject today, `python3 tests/timed_run.py` exits 0, and `uv run --locked pytest tests/` exits 0. The one-second limit and what the timed run measures must not change, tracker17's copy of the same tests must stay untouched, and the two timing tests that fail under heavy load are not touched here (the next station owns them). If one of them fails with the load average above 12, a repeat at lower load decides it.
**Language resolution:** Python — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/python/README.md` opened; JavaScript — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/javascript/README.md` opened

---

## Change Summary

`main` in the timed-run harness gains one optional input per timed action it runs, so a test hands
it a stand-in for a measurement instead of swapping the harness's module name. The four tests that
reject a measurement today move to that input, and keep rejecting exactly what they reject now.

Every path below is relative to the product root, the directory `project.md` `Product path:` names.

---

## Rules

### The harness's entry

- **CP-439:** `main` in `tests/timed_run.py` accepts, for each timed action its run times, an
  optional input that stands in for that action's measurement. The domain is every action whose rows
  the run prints at the base, in the order it prints them: the project creates; the task add; the
  task edit; the label add; the label remove; the name save; the comment add; the assignee add; the
  assignee remove; the status move; the status filter; the priority sort; the project Summary; the
  task deletion; the project rename; the project deletion. A test can hand in any one of them by
  name, alone, leaving every other action's measurement the real one. How each input is named and
  shaped is development-design's.
- **CP-440:** An input left out runs the real measurement for that action. `main()` with no
  arguments, `main(directory)` and `main(directory, timer)`, as the existing tests call it today,
  behave exactly as at the base.
- **CP-441:** A measurement handed in runs in place of the real one at the same point in the run,
  after that action's fixture line is printed, where it has one. It receives what the real one
  receives for that action. For the project creates that is their site, the creates to time and the
  run's timer. For every other action it is the action's own site, its own saved data and the run's
  timer, and for the Summary also the run's source of today's date. Its results are judged by the same verdict against the same
  one-second limit, so a refused or failed result prints the action's row carrying
  `refused or failed` after its time and makes `main` return 1.

### The timed run as the operator runs it

- **CP-442:** `python3 tests/timed_run.py`, run from the product root, prints the same lines in the
  same order as at the base (106 lines at the base, each fixture line followed by its action's rows)
  and exits 0 when every action passes, 1 when any is over the limit, refused or failed. This is
  NFDR QC-48's check (carried from tracker17's NFDR QC-48: every listed action timed at SRS NFR-1's
  volume, and the run fails when a timed action is refused or fails), and it must pass on the
  finished change.
- **CP-443:** The limit stays 1 second (`LIMIT_SECONDS = 1.0`, `tests/timed_run.py:107`), and the
  run times the same actions on the same fixtures at the same volume: 1,000 tasks with 20 comments
  each.

### The four rejecting tests

- **CP-444:** `grep -nE "monkeypatch.setattr\(harness" tests/integration/test_timed_run.py`, run from
  the product root, prints nothing and exits 1. At the base it prints four sites (lines 3360, 3743,
  4692 and 5420), so this grep fails today.
- **CP-445:** The four tests that use those sites today —
  `test_timed_filter_failures_reach_main_verdict` (3 cases: refused apply, inexact landing, changed
  bytes), `test_timed_sort_failures_reach_main_verdict` (the same 3),
  `test_timed_run_includes_summary_failure_in_exit_status` (4: refused, failed, corrupt, mutating) and
  `test_a_failed_rename_or_other_action_makes_the_run_exit_nonzero` (3: rename, delete, project
  delete) — each hand `main` a hand-written stand-in through CP-439's input for exactly the one
  measurement that case rejects. They keep their 13 cases, their ids, and every assertion they make
  today: the run returns 1, the rejected action's row is the one that reads `refused or failed`, and
  the same slices of the output carry no `refused` or `over` line. Only the way the stand-in reaches
  the harness changes.
- **CP-446:** No sentence in those four tests says `main` offers no way to hand in a measurement.
  Today the docstring of `test_a_failed_rename_or_other_action_makes_the_run_exit_nonzero` says
  "`main` offers no seam for its measurements" (`tests/integration/test_timed_run.py`, the test at
  line 5398), which this change makes false.

### Checks the records require of the change

- **CP-447:** `uv run --locked pytest tests/`, run from the product root, exits 0. Where it fails
  only because `test_timed_run_exercises_and_reports_task_volume` or
  `test_timed_run_reports_name_save_and_landing_at_exact_volume` failed, and `os.getloadavg()`'s
  one-minute figure read above 12 for that run, a repeat at a lower load decides it.
- **CP-448:** No test patches a name inside a product module: the layer-6 walk
  `test_no_test_patches_a_product_module` in `tests/architecture/test_reach.py` passes (NFDR QC-28,
  carried from tracker17's NFDR QC-28).
- **CP-449:** No module under `tests/` other than `tests/fakes.py` defines a class that stands in for
  a contract `application/contracts.py` states, so the stand-ins CP-445 adds define no `save` or `now`
  method; the walk in `tests/architecture/test_contract_fakes.py` passes (NFDR QC-64, carried from
  tracker17's NFDR QC-64).
- **CP-450:** `ruff format --check .` and `ruff check .`, run from the product root, both exit 0
  over the finished tree, the two changed test files included (NFDR QC-62, carried from tracker17's
  NFDR QC-62). QC-62's third command, mypy, is held to `main.py errors.py domain application
  persistence web` and does not reach `tests/`.
- **CP-451:** No file under `products/tracker17/` changes, and no file outside `tests/timed_run.py`
  and `tests/integration/test_timed_run.py` in the tracker18 product changes.

---

## Examples

| Scenario | Expected behavior |
|---|---|
| CP-439: a test hands in only a stand-in for the task filter | The filter block uses the stand-in; the 15 other actions run their real measurements and pass |
| CP-439: a test hands in only a stand-in for the project creates | The creates rows come from the stand-in's results; every later block runs as at the base |
| CP-440: `harness.main(tmp_path)` and `harness.main(tmp_path, _run_readings())` | Same output and status as at the base |
| CP-441: the stand-in for the Summary returns a refused result | The Summary row reads `open a project summary at 1000 tasks: … — refused or failed`; `main` returns 1; the fixture line before it is printed as today |
| CP-441: the stand-in for the sort returns results under 1 second | The sort rows print as passing; the stand-in received the sort fixture's own site and saved data and the run's timer |
| CP-442: `python3 tests/timed_run.py` on an unloaded machine | 106 lines, the same as at the base; exit 0 |
| CP-443: reading `tests/timed_run.py` after the change | `LIMIT_SECONDS = 1.0`; `TASK_VOLUME = 1000`; `COMMENTS_PER_TASK = 20` |
| CP-444: the grep after the change | No output; exit 1 |
| CP-445: the filter test's "changed bytes" case | Hands in a stand-in for the filter only; `main` returns 1; a `refused or failed` line is present; the same output slices hold no `refused` or `over` line as today |
| CP-445: the rename test's "project delete" case | Hands in a stand-in for the project deletion only; `main` returns 1; a line ends ` — refused or failed` |
| CP-446: reading the four tests' docstrings | None says `main` has no seam for its measurements |
| CP-447: the suite at load 8 | Exits 0 |
| CP-447: the suite at load 15, only the task-volume timing test failing | A repeat at a lower load decides it |
| CP-447: the suite at load 15, a filter rejection case failing | A failure of this change; no repeat clause applies |
| CP-448: a stand-in passed to `main` instead of patched | The QC-28 walk passes |
| CP-449: a stand-in written as a class in the test file | It defines no `save` or `now`; the QC-64 walk passes |
| CP-450: Ruff over the finished tree | Both commands exit 0 |
| CP-451: `git diff --stat` of the branch against its base over `products/` | Lists only the two tracker18 test files |

---

## Verified Claims

All run in the change's worktree, at base `fe5c8cf`, before any edit.

| Claim | Verified by | What came back |
|---|---|---|
| CP-444: the grep prints four sites at the base | `grep -nE "monkeypatch.setattr\(harness" tests/integration/test_timed_run.py` from the product root | `fe5c8cf`: exit 0; lines 3360 (`measure_task_filter`), 3743 (`measure_task_sort`), 4692 (`measure_project_summary`), 5420 (`name`, one of `measure_project_rename`, `measure_task_delete`, `measure_project_delete`, from lines 5411–5413) |
| CP-445: the four tests hold 13 cases and pass at the base | `uv run --locked pytest -q -p no:cacheprovider` on the four test ids in `tests/integration/test_timed_run.py` | `fe5c8cf`: 13 passed in 415 s |
| CP-445: what the four tests assert today | Read `tests/integration/test_timed_run.py`, the tests at lines 3346, 3729, 4673 and 5398 | Each asserts `status == 1`, a `refused or failed` line, and (filter, sort, Summary) no `refused`/`over` line in fixed output slices |
| CP-446: the rename test's docstring says `main` offers no seam | Read `tests/integration/test_timed_run.py`, the test at line 5398 | "`main` offers no seam for its measurements, so the harness's measurement is replaced by itself driven through a site that refuses" |
| CP-439: the actions the run times, and their order | Read `main` and its helpers, `tests/timed_run.py:1816–2001` | 16 blocks in the order CP-439 lists; the creates are timed by `timed_creates`, the rest by a `measure_*` function each; the Summary's also receives a date source (`_local_today`) |
| CP-440: how the existing tests call `main` | `grep -nE "harness\.main\(" tests/integration/test_timed_run.py` | 22 calls; each passes a directory, and some a timer, positionally; none passes a measurement |
| CP-440: `main`'s signature at the base | Read `tests/timed_run.py:1816` | `main(directory: Path \| None = None, timer: Callable[[], float] = time.perf_counter) -> int` |
| CP-442: the timed run exits 0 at the base | `python3 tests/timed_run.py` from the product root (Python 3.15.2; load average about 91 at the start) | `fe5c8cf`: exit 0; 106 lines; no line reads `over` or `refused` |
| CP-443: the limit and the volume at the base | Read `tests/timed_run.py:107`, `:116`, `:117` | `LIMIT_SECONDS = 1.0`, `TASK_VOLUME = 1000`, `COMMENTS_PER_TASK = 20` |
| CP-447: the two timing tests the next station owns | `grep -nE "def test_timed_run_exercises_and_reports_task_volume\|def test_timed_run_reports_name_save_and_landing_at_exact_volume"` on the test file | Lines 86 and 799; both call `harness.main(tmp_path)` and use none of the four sites |
| CP-448, CP-449: the QC-28 and QC-64 walks pass at the base | `uv run --locked pytest -q -p no:cacheprovider tests/architecture/test_reach.py tests/architecture/test_contract_fakes.py` | `fe5c8cf`: 24 passed |
| CP-448: the QC-28 walk's reach | Read `tests/architecture/test_reach.py:214–225` | Walks every `.py` under `tests/` for patches of a product module; the harness under `tests/` is not one, so the four sites pass it today |
| CP-450: Ruff passes at the base | `uv run --locked ruff format --check .` and `uv run --locked ruff check .` from the product root | `fe5c8cf`: "188 files already formatted", exit 0; "All checks passed!" |
| CP-450: mypy does not reach `tests/` | Read `docs/nfdr.md`, the QC-62 types row (line 660) | `mypy main.py errors.py domain application persistence web` |
| CP-451: tracker17's copy exists, separate from tracker18's | `ls products/tracker17/tests/timed_run.py products/tracker17/tests/integration/test_timed_run.py` | Both present |

---

## Out of Scope

- The two timing tests that fail under heavy load, `test_timed_run_exercises_and_reports_task_volume`
  and `test_timed_run_reports_name_save_and_landing_at_exact_volume`: neither changes here. The
  station `timing-under-load` owns them.
- The one-second limit, the fixtures, the volume, and which actions the run times.
- tracker17's copy of the harness and its tests (`products/tracker17/tests/`).
- Widening the QC-28 walk so it also catches a patch of the harness module. The request does not ask
  for it and no record requires it; after this change the grep in CP-444 is the guard.
- The other tests in `tests/integration/test_timed_run.py`, which call `main` with a directory and a
  timer only and keep doing so.
- The tracker18 product itself (`application/`, `domain/`, `persistence/`, `web/`, `main.py`) and
  its pages.

---

## Locked Answers (the divergence record — self-review 2026-11-18)

- **Gap 1 — which measurements get an input (b):** every action the run times, the project creates
  included, not only the six the four tests reject. The request says "a parameter for each
  measurement it takes" and the station names the six as examples. A parameter for every one meets
  both readings, and it is reversible: no existing call changes, because every input is optional.
  It also leaves no measurement that a later test could reach only by swapping a module name.
- **Gap 2 — the existing call forms stay valid (b):** `main()`, `main(directory)` and
  `main(directory, timer)` keep working as at the base. The request says the default leaves the
  timed run unchanged; 22 existing calls in the test file use these two positional inputs, and
  keeping them leaves every test the request does not name unchanged.
- **Gap 3 — what a stand-in receives and where its results go (b):** it receives what the real
  measurement receives for that action, and its results meet the same verdict. The request's
  "the tests still reject the same measurements they reject today" can only hold if a stand-in that
  drives the real measurement through a refusing site sees the same site and data as the real one,
  and its refusal still reaches the exit status.
- **Gap 4 — the docstring that says `main` has no seam (b):** CP-446 removes that claim. The change
  makes it false, and the test is one the request asks to rewrite.
- **Gap 5 — the records' checks stated as rules (e):** QC-28, QC-62 and QC-64 bind every change to
  `tests/`, and this change edits two files there. The request names only the suite and the timed
  run. The QC-28 and QC-64 walks run inside `pytest tests/` and are named so that a stand-in that
  passes the suite also keeps those two checks' meaning. QC-62's Ruff commands are not part of
  `pytest tests/`, so without CP-450 the request's bar would not cover them. QC-48 is stated as
  CP-442 with its citation; the request already asks for its command to exit 0.
- **Gap 6 — the repeat clause, made checkable (b):** CP-447 reads "the load average above 12" as
  `os.getloadavg()`'s one-minute figure, as the station states, and lets a repeat decide only when
  the failure is one of the two named tests. A failure anywhere else is this change's to fix.
