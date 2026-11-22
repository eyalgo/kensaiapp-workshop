# 宿場 Shukuba — tracker17's browser tests run in Chrome, Firefox and Safari, and pass

*Item 5 on the active 根回し Nemawashi `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`. Slug: `carried-e2e-through-browsers`.*

## What it is

`products/tracker18/tests/e2e/` holds only the harness and one smoke test per browser. tracker17's end-to-end tests are in four files under `products/tracker17/tests/e2e/`: `test_first_project.py`, `test_tasks.py`, `test_unreadable_data.py` and `test_start_command.py`. They drive Chromium through Playwright. This leg carries those four files into tracker18 under the same names and the same test names. The first three drive the harness's `browser` fixture, so each of their tests runs once in Chrome, once in Firefox and, on a Mac, once in Safari. To do that, `DrivenBrowser` and the seam behind it gain what the tests need to click, type, read and wait, and the tests pass no Selenium type (NFDR QC-74). `test_start_command.py` starts the real start command and drives no browser, so it runs once. A tracker17 test is left out only where tracker18's SRS or FDR changed the behaviour it checks, and the change spec names each such test and the row that changed it. One station, because the new seam methods and the tests that need them only mean something together.

## Reached when

1. **The files.** `ls products/tracker18/tests/e2e` lists `test_first_project.py`, `test_tasks.py`, `test_unreadable_data.py` and `test_start_command.py`, none of which is there on 2026-11-22. `diff <(grep -h '^def test_' products/tracker17/tests/e2e/test_{first_project,tasks,unreadable_data,start_command}.py | sort) <(grep -h '^def test_' products/tracker18/tests/e2e/test_{first_project,tasks,unreadable_data,start_command}.py | sort)` (fixed-string off, case-sensitive) prints either nothing or only test names that the unit's `change_spec.md` lists as not applying, each with the SRS or FDR row that changed the behaviour.
2. **No Playwright, no Selenium in a test.** `grep -rln -i -E 'playwright|selenium' products/tracker18/tests/e2e --include='test_*.py'` prints nothing. The carried tracker17 files import `playwright`, so a verbatim copy would be listed.
3. **Every browser, the same tests.** `uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/ --collect-only -q`, on this Mac, lists the browser-driven tests of the three browser files under the ids `chrome`, `firefox` and `safari`, and the number of ids carrying `[chrome]` equals the number carrying `[firefox]` and `[safari]` (counted with `grep -c '\[chrome\]'` and the other two, case-sensitive). `test_start_command.py`'s test is listed once, with no browser id.
4. **They pass.** `uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/ -v -rs` on this Mac, with both images built, exits 0. Its output shows each carried test as PASSED under `chrome`, under `firefox` and under `safari`, shows no `SKIPPED`, `XFAIL` or `XPASS` line, and still prints one release line per browser.
5. **The earlier walks still hold.** The project card's `Test command:` exits 0, so the QC-76, QC-82, QC-86 and QC-88 walks, run over the carried files too, pass on the committed tree.

## Guardrail

- The tests keep what tracker17's tests assert: the same texts, focus, limits, order and escaping. They are not loosened to pass in a browser. A behaviour a browser really does differently is a finding, not a skipped or weakened leg (QC-82).
- No test skips, xfails or branches on the browser's name, Safari off a Mac excepted. The Safari leg needs its driver turned on (`safaridriver --enable`, the owner's step, SDD § 11 R-5).
- The tracker's own code (`main.py`, `domain`, `application`, `persistence`, `web`) and the images are not touched. A carried test that fails because the tracker is wrong is surfaced, not fixed here.
- The existing smoke test, the release lines and the failure messages of a leg that cannot start are not changed, and no test asserts a speed.
- **Not here:** the page-requests test and the network-off run are `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`'s `network-off-run` station; the README's setup text is its `setup-text` station; the tests for the new surface belong to the seeds that build it.
