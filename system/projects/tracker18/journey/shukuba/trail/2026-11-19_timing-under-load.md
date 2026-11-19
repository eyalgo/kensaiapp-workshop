# 宿場 Shukuba — the two timing tests hold under a loaded machine

*Item 2 on the active 根回し Nemawashi `tracker18 · nemawashi · 2026-11-18_steady-the-timed-run-tests`. Slug: `timing-under-load`.*

## What it is

`test_timed_run_exercises_and_reports_task_volume` and `test_timed_run_reports_name_save_and_landing_at_exact_volume`, in `products/tracker18/tests/integration/test_timed_run.py`, failed when the machine was heavily loaded and passed when it was not, so any whole-suite bar could fail for a reason that is not its own. This station was opened to make them hold under load. Since the closed station `measurement-seams` handed the harness its measurements, they no longer fail under load, so the station is reached by showing the suite holds under load as it stands, with no change. It builds on `main`'s handed-in measurements, which the closed station `measurement-seams` landed.

## Reached when

All of these hold, run from the product root `products/tracker18`:

1. With busy processes started so that `os.getloadavg()[0]` reads above 12 (read and printed just before the run), `uv run --locked pytest tests/` exits 0. This is repeated for three runs in a row, each with its own load reading above 12 printed before it. The busy processes are stopped afterwards.
2. `uv run --locked pytest tests/ --collect-only -q` still lists both cases, so the suite holds them rather than skipping them.
3. `python3 tests/timed_run.py` exits 0, and `tests/timed_run.py` and `tests/integration/test_timed_run.py` are unchanged since `dab409a`.

*Amended 2026-11-19 by the PM's refine of `tracker18 · tobiishi · 2026-11-19_timing-under-load`: the load failure no longer happens, so the bar asks only that the suite holds under load as it stands. The old items 1, 3 and 5 asked for a change's design, a gate move and a base that fails under load; the unit's halt report measured the base passing six loaded runs out of six, so no change is owed and those items could not be met.*

## Guardrail

- The one-second limit and what the timed run measures stay as they are. The fix is in how the tests meet load, not in what they require of the harness.
- The tests keep rejecting what they reject today. A case is not made steady by loosening an assertion it makes.
- tracker17's copy of the same tests stays untouched.
- **Not here:** the harness's measurement seams, which `tracker18 · shukuba · 2026-11-18_measurement-seams` closed; the slabs' speed bar, `tracker18 · nemawashi · 2026-11-17_draw-the-board-as-slabs-on-the-stage`, which only needs `python3 tests/timed_run.py` to keep exiting 0.
