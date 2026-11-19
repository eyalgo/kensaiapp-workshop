# Change request — 2026-11-19_timing-under-load

---

**Request:** Make the two timing tests hold when the machine is heavily loaded. `test_timed_run_exercises_and_reports_task_volume` and `test_timed_run_reports_name_save_and_landing_at_exact_volume`, in `products/tracker18/tests/integration/test_timed_run.py`, fail with a high load average and pass again when the machine is quiet, so any run of the whole suite can fail for a reason that is not its own. Fix that one cause for both cases. The Tech Lead chooses how: move the two cases out of the layers-1-to-4 run into a gate of their own, or keep them in the suite and make them steady. The choice and its reason are written in the change's design, and where the cases move, the design also writes the command of the gate they moved to. When it is done, run from `products/tracker18` with busy processes started so that `os.getloadavg()[0]` reads above 12 (printed just before each run), `uv run --locked pytest tests/` exits 0 three runs in a row, each with its own reading above 12, and the busy processes are stopped afterwards. Where the cases left the suite, `uv run --locked pytest tests/ --collect-only -q` no longer lists them and their gate exits 0 under the same load. The same cases run from the commit before the change under the same load fail at least once in three runs, which shows the bar fails today. The one-second limit and what the timed run measures must not change: no edit to either constant or to a measurement `main` takes in `tests/timed_run.py`, and `python3 tests/timed_run.py` keeps exiting 0. The tests must keep rejecting what they reject today, so no assertion is loosened to make a case steady. tracker17's copy of the same tests must stay untouched. The harness's measurement seams are already landed and are not touched here.

**Sizing:** one capability, one merge: the two timing cases meeting a loaded machine, which fail for one cause and are served by one fix. The acceptance boundary is the station's reached-when, items 1 to 5; its source is the station `2026-11-19_timing-under-load` and the seed's second item. Both cases and the proof under load stay together. Neither case is red when the change opens in a steady run: they fail only under load, so no known red is left for a later change.

**Category:** nfdr
**Behaviour:** changing
**Classified because:** the station changes the product's test tooling, which is `nfdr` work, and what the suite's whole-run command reports under load changes from failing to passing, which is a new observable for an enforcement command and so `changing`.

---
