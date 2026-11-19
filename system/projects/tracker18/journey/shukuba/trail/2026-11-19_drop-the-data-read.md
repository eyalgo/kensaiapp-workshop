# 宿場 Shukuba — the fresh-clone test no longer reads the saved tasks

*Item 2 on the active 根回し Nemawashi `tracker18 · nemawashi · 2026-11-18_fresh-clone-test-builds-its-own-repository`. Slug: `drop-the-data-read`.*

## What it is

`products/tracker18/tests/integration/test_fresh_clone.py` still reads every file under the product's `data/` folder before and after the README run and asserts they are equal (`_data_state`, and the `before` and `data` lines in `test_the_readmes_fresh_copy_commands_start_the_tracker_from_a_fresh_clone`). The test makes its own clone, so it needs no read of the operator's saved tasks: NFDR § 9 says the checks of the tracker's first line and of the first-run page, and the two tests that hold `main` to `DEFAULT_LOCATION`, already fail for a run that writes there. This station removes the helper, the comparison and the lines that feed it, and corrects any docstring that names the read. History was the previous station's, and is already gone from the test.

## Reached when

All of these hold, each checkable by a fresh session in a disposable copy at the closing commit:

1. `grep -n "_data_state" products/tracker18/tests/integration/test_fresh_clone.py` prints nothing. Before the work it prints three lines (the definition and two uses), so the bar can fail.
2. `grep -n -E 'PRODUCT_ROOT / "data"' products/tracker18/tests/integration/test_fresh_clone.py` prints nothing, and no docstring or comment in the file names a read of `data/` (`grep -n -i -E "saved task|read.*data/|data/.*(before|after)"` prints nothing).
3. These still exist and pass: `first_line_findings` and `page_findings` checks (`test_the_first_line_check_refuses_a_location_outside_the_clone`, `test_the_page_check_refuses_a_page_that_is_not_the_first_run_page`) and the two `DEFAULT_LOCATION` tests (`test_default_location_is_the_product_data_directory` in `tests/integration/test_saved_data.py`, `test_default_location_and_clock_are_reached_only_where_the_clauses_allow` in `tests/architecture/test_reach.py`).
4. `uv run --locked --project products/tracker18 pytest products/tracker18/tests/` exits 0.

## Guardrail

- The first-line, first-run-page and `DEFAULT_LOCATION` checks are not weakened or removed; they are what replaces the read.
- The real `git`, `/bin/sh` and command folders the test keeps stay (NFDR version 9).
- The test and its helpers are the only code changed. The README's text and the NFDR are not edited; the NFDR § 9 sentence "until the test changes" is the Principal Architect's once this is reached. A docstring this change makes false is corrected in the same change.
- **Not here:** the repository the test builds is `tracker18 · shukuba · 2026-11-19_build-the-repository`, already closed.
