# 宿場 Shukuba — the timed run leaves the suite, and the fresh-clone deadline is raised

*Item 3 on the active 根回し Nemawashi `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`. Slug: `timed-run-out-of-the-suite`.*

## What it is

NFDR v20 (QC-48, RN-28) says no test the suite runs calls the timed-run harness with the machine's clock, and that the fresh-clone test's 4-second deadline is raised now. Neither is true on the tree: four tests in `tests/integration/test_timed_run.py` call `harness.main(tmp_path)` with no timer of their own, and `STAND_IN_DEADLINE_SECONDS` in `tests/integration/test_fresh_clone.py` is 4. Those four tests halted a seal with nothing wrong in its code. This leg hands each of the four a timer of its own, so they check the harness's verdict, report and refusals and no machine speed. It raises the deadline above 4. It adds the layer-6 walk QC-48 names, which fails on any such call. It leaves `python3 tests/timed_run.py` as the owner's by-hand measurement.

## Reached when

All hold, each checkable by a fresh session on the committed tree:

1. In `products/tracker18/tests/integration/test_timed_run.py`, the four calls `harness.main(tmp_path)` that hand in no timer (found before the work with `grep -n 'harness\.main(tmp_path)' products/tracker18/tests/integration/test_timed_run.py`, fixed-string off, case-sensitive; the call sites are lines 90, 221, 502 and 803 on 2026-11-21) each hand in a timer of the test's own, and the grep finds none of them.
2. A layer-6 test under `products/tracker18/tests/architecture/` walks every module under `products/tracker18/tests/` but `tests/timed_run.py` and fails on a call of the harness's `main`, or of one of its `measure_` or `timed_` functions, that hands in no timer of its own (NFDR QC-48's layer-6 clause, read whole). Shown by running it against a temporary copy of a test that makes such a call: it fails there, and it passes on the committed tree. The copy is made in a disposable directory, never in the product's main checkout.
3. `STAND_IN_DEADLINE_SECONDS` in `products/tracker18/tests/integration/test_fresh_clone.py` is above 4 (RN-28, NFDR version 20).
4. `python3 tests/timed_run.py`, run from `products/tracker18`, exits 0.
5. The project card's **Test command** exits 0.

## Guardrail

- The harness `tests/timed_run.py` itself keeps its 1-second bar and its measurements; the by-hand run is not changed, only what the suite does with it.
- No test asserts a speed, and none is added that does. A bound on how long a test waits for something to happen stays as it is, apart from the one deadline named.
- The card's `Test command:` is not edited; the end-to-end run is `browser-harness`'s to put back.
- **Not here:** the browser legs and the images' start, which are `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`, item `browser-harness`; the carried end-to-end tests, item `carried-e2e-through-browsers`; the README text, item `setup-text`.
