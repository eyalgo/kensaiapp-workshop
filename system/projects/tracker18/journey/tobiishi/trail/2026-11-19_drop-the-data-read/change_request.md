# Change request — 2026-11-19_drop-the-data-read

**Request:** Take the read of the operator's saved tasks out of the fresh-clone test, so the test no longer opens `data/` before or after the README run.

In `products/tracker18/tests/integration/test_fresh_clone.py`, delete the helper `_data_state` (line 459) and, in `test_the_readmes_fresh_copy_commands_start_the_tracker_from_a_fresh_clone`, the lines that feed it: `data = PRODUCT_ROOT / "data"`, `before = _data_state(data)` and the closing `assert _data_state(data) == before`. The test makes its own clone, so it needs no read of the operator's saved tasks. Correct any docstring or comment in the file that this leaves false or that names a read of `data/`. History was the previous change's, and is already gone from the test.

Done when, each checkable in a disposable copy at the closing commit:

1. `grep -n "_data_state" products/tracker18/tests/integration/test_fresh_clone.py` prints nothing (it prints three lines today: the definition and two uses).
2. `grep -n -E 'PRODUCT_ROOT / "data"' products/tracker18/tests/integration/test_fresh_clone.py` prints nothing, and `grep -n -i -E "saved task|read.*data/|data/.*(before|after)"` on the same file prints nothing.
3. These still exist and pass: `test_the_first_line_check_refuses_a_location_outside_the_clone` and `test_the_page_check_refuses_a_page_that_is_not_the_first_run_page` in `test_fresh_clone.py`, `test_default_location_is_the_product_data_directory` in `tests/integration/test_saved_data.py`, and `test_default_location_and_clock_are_reached_only_where_the_clauses_allow` in `tests/architecture/test_reach.py`.
4. `uv run --locked --project products/tracker18 pytest products/tracker18/tests/` exits 0.

What must not be weakened: the first-line check, the first-run-page check and the two `DEFAULT_LOCATION` tests are what replaces the read, so none is edited, loosened or removed. The real `git`, `/bin/sh` and command folders the test keeps stay (the owner ruled them allowed for a layer-2 test, NFDR § 9, version 9). Only the test and its helpers change: the README's text, the NFDR and the product's code are not edited. The NFDR § 9 sentence "until the test changes" is the Principal Architect's once this station is reached. The repository the test builds is not touched here (`2026-11-19_build-the-repository`, already closed).

**Sizing:** one capability, the fresh-clone test no longer reading the saved tasks. The acceptance boundary is station `2026-11-19_drop-the-data-read`'s four reached-when items (source: that station and NFDR § 9, "The fresh-clone test uses the machine's own tools"). The removal and the docstring correction are one boundary and stay together. Every case the change turns green that is red when it opens: none. Items 1 and 2 are greps that print lines today and nothing after; no test is red at open.
**Category:** nfdr
**Behaviour:** changing
**Lane:** small
**Classified because:** the station's reached-when changes what the enforcement command (the fresh-clone test) reports: it stops asserting that `data/` is unchanged, so a rule leaves the check (NFDR `nfdr` category note: a check that gains or loses a rule is a new observable). Small because all six clauses hold: the request gives the exact lines to remove and the greps that show it (1, 2); every place it changes is a test (2); each premise holds on `main`, the three `_data_state` lines at 459, 523 and 536 and the four named tests were read there (3); it builds nothing new (4); it removes a test's read and touches no saved data, its format, timing or credentials (5); NFDR § 9, the one entry governing the file, is carried above (6).

**Sealed:** 2026-11-19 — accepted; merged to `main` via `--no-ff`.
Environment: owners-mac — no CI
