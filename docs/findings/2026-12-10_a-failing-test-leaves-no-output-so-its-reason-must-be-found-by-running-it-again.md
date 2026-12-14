# Finding — a failing test leaves no output, so its reason must be found by running it again

Raised by the owner on 2026-12-10, while ka-desk's walk was halted at the close. Every level of the
testing pyramid should keep the output of a failing test where the next reader finds it. A model, or the
owner, should never have to run a test again to learn why it failed.

## What happened, three times on 2026-12-09 and 2026-12-10

Each time ka-desk's walk stopped at the close, the walk's state carried only the failing scenarios'
places, for example:

> stopped at close: close-red — features/ka_desk_moves_a_change_mark_only_while_motion_runs.feature:64: failed

and nothing about why. The close's own log, `system/logs/close-suite-ka-desk-<change>.log`, holds the
`Test command:` run (cargo, clippy, vitest) and the builds, and not one line of Behave's output: the
log of `2026-12-10_mark-every-change-of-state-live` is 1,140 lines with no scenario name, no step and no
assertion in it. The throwaway copy the close ran in is removed.

So each time, the reason had to be found by cloning the branch, installing the web packages, building the
test build and running the failing feature again, each run taking minutes:

- `2026-12-09_open-a-named-project-and-read-it-live`: 25 scenarios red. Finding the race behind them took
  several runs with debug output added.
- `2026-12-10_set-the-scene-moving-and-let-it-stop`: three scenarios red. One re-run showed
  `ASSERT FAILED: The screen offers controls beyond Check again and copying: ['Pause motion']`, which the
  close had seen and dropped.
- `2026-12-10_mark-every-change-of-state-live`: one scenario red, being re-run now for the same reason.

## Why it matters

- A re-run costs minutes and tokens that the first run already spent.
- A re-run may not fail the same way. A race, a timing assertion or a flaky dependency can pass the
  second time, and then the cause is lost for good.
- The halt reason is what the owner and the next seat read first. A place with no reason sends both to
  the logs, and the logs hold nothing.

## What the owner asks for

At every level the pipeline runs (unit, integration, UI, end to end, Behave, and the close and the gates
that run them), a failing test's own output is kept where the next reader can find it. That means the
test's name, the failing step or assertion with its message, and the traceback or captured output. The
halt reason, or a file it names, carries it, so nobody runs a test again to learn why it failed.

## Checked

- `system/logs/chain-walk-ka-desk-state.json`, `ended_reason` of the halted walk, quoted above.
- `system/logs/close-suite-ka-desk-2026-12-10_mark-every-change-of-state-live.log`: 1,140 lines,
  `grep -c -iE "scenario|behave|ASSERT"` gives 0.
- `core/tools/CHANGELOG.md`, the close's entry: it runs `uv run --locked behave` "in a throwaway copy" and
  stops with `close-red` "when a scenario does not pass". It names no place where Behave's output is kept.
