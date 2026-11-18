# 宿場 Shukuba — the two timing tests hold under a loaded machine

*Item 2 on the active 根回し Nemawashi `tracker18 · nemawashi · 2026-11-18_steady-the-timed-run-tests`. Slug: `timing-under-load`.*

## What it is

`test_timed_run_exercises_and_reports_task_volume` and `test_timed_run_reports_name_save_and_landing_at_exact_volume`, in `products/tracker18/tests/integration/test_timed_run.py`, fail when the machine is heavily loaded and pass when it is not, so any whole-suite bar can fail for a reason that is not its own. This station makes them hold under load. The Tech Lead chooses how: move the two cases out of the layers-1-to-4 run into a gate of their own, or keep them in the suite and make them steady. The choice and its reason are written in the change's design. It is one station because the two cases fail for one cause and one fix serves both. It builds on `main`'s handed-in measurements, which the closed station `measurement-seams` landed.

## Reached when

All of these hold, run from the product root `products/tracker18`:

1. The change's `change_design.md` states which of the two readings was taken (a gate of its own, or stay in the suite) and why.
2. With busy processes started so that `os.getloadavg()[0]` reads above 12 (read and printed just before the run), `uv run --locked pytest tests/` exits 0. This is repeated for three runs in a row, each with its own load reading above 12 printed before it. The busy processes are stopped afterwards.
3. Where the two cases left the layers-1-to-4 run, `uv run --locked pytest tests/ --collect-only -q` no longer lists them, and the gate they moved to runs them: its command is written in the change's design and exits 0 under the same load.
4. The one-second limit and what the timed run measures are unchanged: `git diff` of the change against its base shows no edit to either constant or to a measurement `main` takes in `tests/timed_run.py`, and `python3 tests/timed_run.py` exits 0.
5. The same cases, run from the commit before the change under the same load, fail at least once in three runs. This is the check that the bar fails today, so it is not met by a machine that never gets loaded.

## Guardrail

- The one-second limit and what the timed run measures stay as they are. The fix is in how the tests meet load, not in what they require of the harness.
- The tests keep rejecting what they reject today. A case is not made steady by loosening an assertion it makes.
- tracker17's copy of the same tests stays untouched.
- **Not here:** the harness's measurement seams, which `tracker18 · shukuba · 2026-11-18_measurement-seams` closed; the slabs' speed bar, `tracker18 · nemawashi · 2026-11-17_draw-the-board-as-slabs-on-the-stage`, which only needs `python3 tests/timed_run.py` to keep exiting 0.
