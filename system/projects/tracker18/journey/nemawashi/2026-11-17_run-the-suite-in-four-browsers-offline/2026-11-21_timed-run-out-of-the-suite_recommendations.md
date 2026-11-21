# 宿場 Shukuba refine — recommendations to the Principal PM — `2026-11-21_timed-run-out-of-the-suite`

*From the review of unit `2026-11-21_timed-run-out-of-the-suite`, 2026-11-21. The report beside this file
carries what the run did; this file carries what it could not do and no companion can carry.*

## To the Principal PM

### 1. Bring `main` back to green: the README's Shell line fails two of the product's own tests

- **Kind:** a seed to cut
- **Why:** The project card's gate fails on `main`. The product-card run that added Shell to the card
  also gave the README the line "…the two browser images the end-to-end tests run Chrome and Firefox
  in". Two FR-4 tests in `tests/integration/test_start.py` refuse "Chrome" and "end-to-end" in the
  README, because no end-to-end test exists yet. Every seal on this route runs that gate, so the timed-run
  unit cannot seal, and neither can any later unit, until `main` passes. The halted unit is finished
  and stays open to be resumed. It is not dropped, and while it is open no other change unit can open,
  so a seed walked through the pipeline would wait behind it. The fix is one line. Either the README's
  Shell line names neither a browser nor the end-to-end tests until `setup-text` writes them, or the
  two tests move forward as `setup-text` already plans. The first is the smaller change, made by
  re-running the run that wrote the line or by a direct fix on `main`. Which one to take is your call.
  Re-running `product-card` alone would rewrite the same line, unless its run also reads the README's
  tests.
- **Source:** a disposable clone at `07ee548a`: `uv run --locked pytest tests/integration/test_start.py -k "readme_holds_only_what_exists_now or readme_says_nothing_of_drivers"` → `2 failed, 99 deselected` (`AssertionError: Chrome`, `AssertionError: end-to-end`); the same at `f3ffde5d^` → `2 passed`; `git show f3ffde5d -- products/tracker18/README.md`; closing commit `6d8a1f5a` (`Failing:` lines); report beside this file, Considered row 1
- **Why no companion carries it:** it is work on `main`, a product file and its tests, not something a
  definition document fails to state. The documents agree that the README holds only what exists now
  (FR-4).
