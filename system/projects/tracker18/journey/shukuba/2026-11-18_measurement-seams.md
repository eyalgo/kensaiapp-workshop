# 宿場 Shukuba — the timed-run harness takes its measurements handed in

*Item 1 on the active 根回し Nemawashi `tracker18 · nemawashi · 2026-11-18_steady-the-timed-run-tests`. Slug: `measurement-seams`.*

## What it is

`main` in `products/tracker18/tests/timed_run.py` (L1816) takes its measurements as collaborators handed in, not as module functions the tests swap out. The tests that now reject a measurement through `monkeypatch.setattr(harness, …)` instead pass hand-written fakes to `main`, as the testing packet's rule for a seam says. This reshapes the harness's entry and is one station because the timing fix of item 2 builds on that entry. The one-second limit and what the timed run measures do not change.

## Reached when

All of these hold, run from the product root `products/tracker18`:

1. `grep -nE "monkeypatch.setattr\(harness" tests/integration/test_timed_run.py` prints nothing and exits 1. Run before the work it prints four sites (L3360, L3743, L4692, L5420), so it fails today.
2. `main` in `tests/timed_run.py` has a parameter for each measurement it takes (the task filter, the task sort, the project summary and the others the four sites reject), and the tests that used those sites pass a hand-written fake for that parameter.
3. `python3 tests/timed_run.py` exits 0.
4. `uv run --locked pytest tests/` exits 0. If one of the two known timing tests, `test_timed_run_exercises_and_reports_task_volume` or `test_timed_run_reports_name_save_and_landing_at_exact_volume`, fails with the load average above 12 (read by `os.getloadavg()`), a repeat when the load is lower decides it. Those two are item 2's.

## Guardrail

- The one-second limit and what the timed run measures stay as they are.
- The tests keep rejecting the measurements they reject today. Only the way a fake gets in changes.
- tracker17's copy of the same tests stays untouched.
- **Not here:** the two timing tests failing under load, which `tracker18 · nemawashi · 2026-11-18_steady-the-timed-run-tests` item 2, `timing-under-load`, owns.
