# 宿場 Shukuba — a Chrome page open no longer times out in the card's run

*Item 7 on the active 根回し Nemawashi `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`. Slug: `chrome-page-opens-under-load`.*

## What it is

In one of two runs of the project card's **Test command** on 2026-11-24, a plain Chrome page open timed out. The adapter's `open` raised `WaitedPastBound` after 15 seconds, on `TimeoutException: Timed out receiving message from renderer`, in `test_the_first_project_lands_on_its_page_with_spaces_line_break_and_created_line[chrome]`. The unit `tracker18 · tobiishi · 2026-11-24_chrome-steps-wait-for-their-page` made the steps after a page helper wait, and left page opens as they were (CP-864). Its second run passed, and nothing on the route carries the failure. Every later station here seals through that command, so a gate that fails now and then on Chrome would halt each of them.

This station finds the cause from evidence, kept in the unit's folder as a committed file that quotes what was observed, and fixes it where the cause is. One station, because the fix means nothing until the cause is named and the named cause means nothing until three runs pass.

## Reached when

1. **The cause is named from evidence.** The folder of the unit that reaches this station, `system/projects/tracker18/journey/tobiishi/<key>/`, holds a committed file that quotes the failing message, `Timed out receiving message from renderer`, and the adapter's `WaitedPastBound` after 15 seconds. It names the cause in one sentence and says what in the file or the run showed it. A file that says only "load" or "flaky" does not meet this.
2. **Three runs in a row pass.** The project card's **Test command** (`system/projects/tracker18/project.md`, the `**Test command:**` line), run three times one after another on this Mac with both browser images built, exits 0 each time. Each run's output is kept in the unit's folder, and each shows a release line for Chrome, Firefox and WebKit.
3. **Nothing was set aside to get there.** `grep -rn -E 'skip|xfail|xpass' products/tracker18/tests/e2e` (case-sensitive, extended regex) prints no line keyed to a browser, and `git diff <base>..HEAD -- products/tracker18/tests/e2e` adds no `retry`, `rerun` or `flaky` mark and no change that lowers an asserted value, where `<base>` is the commit this station opened on. The three runs each show the same collected count as that base's run, and no `SKIPPED`, `XFAIL` or `XPASS` (NFDR QC-82).
4. **The wait bound is unchanged.** The 15-second bound in the adapter's `open` reads the same at HEAD as at `<base>`: `git diff <base>..HEAD -- products/tracker18/tests/e2e | grep -n -E '^[+-].*15'` prints nothing.

## Guardrail

- The bound stays at 15 seconds. A cause that only a longer bound removes is a finding to hand on, not a fix made here, and this station is then not reached.
- No run is repeated or set aside to obtain a pass: each of the three counts as it came.
- No test is loosened, skipped or branched on a browser.
- How `open`, `go` and `reload` wait is the unit's to change only where the cause lies in it (CP-864); the steps after a page helper, WebKit's start press, the pins and the images stay as `carried-e2e-through-browsers` and `webkit-start-press-and-date-field` left them.
- **Not here:** the request-recording test and the network-off run, which are `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`'s item `network-off-run`; the README lines, its item `setup-text`; the QC-90 work on the unit tests' stand-ins, a seed the Principal PM is asked to cut.
