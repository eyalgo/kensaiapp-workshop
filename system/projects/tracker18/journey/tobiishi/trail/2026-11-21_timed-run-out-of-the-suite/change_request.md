# Change request — 2026-11-21_timed-run-out-of-the-suite

*Opened by `tobiishi-open` from the station `2026-11-21_timed-run-out-of-the-suite` (item 3,
`timed-run-out-of-the-suite`, of the seed `tracker18 · nemawashi ·
2026-11-17_run-the-suite-in-four-browsers-offline`). No `Project:` field — the project is implied by
the `journey/tobiishi/` this sits in.*

---

**Request:** Take the timed-run measurement out of the suite, so the suite stops failing on a slow or
loaded machine when nothing is wrong with the code. Four tests and one constant do this today, and
one new check keeps it from coming back:

1. **The four tests that read the machine's clock.** In
   `products/tracker18/tests/integration/test_timed_run.py`, the calls `status = harness.main(tmp_path)`
   at lines 90, 221, 502 and 803 hand the harness no timer, so `main` falls back to its default
   `time.perf_counter` and each test then asserts the real measurement came in under its bar
   (`"over" not in report`). Give each of the four a timer of the test's own, the way every other call
   in that file already does, so each one checks the harness's verdict, its report and its refusals
   and nothing that depends on how fast the machine is. What each test checks about the verdict,
   report and refusals stays the same; only where the time readings come from changes. After the
   change, `grep -n 'harness\.main(tmp_path)'` on that file finds none of the four.
2. **The layer-6 walk QC-48 names.** Add a test under `products/tracker18/tests/architecture/` that
   walks every Python module under `products/tracker18/tests/` except `tests/timed_run.py` and fails on
   any call of the harness's `main`, or of any of its `measure_` or `timed_` functions, that hands in
   no timer of its own. All of these default `timer` to `time.perf_counter`, so such a call is a test
   reading the machine's clock through the harness (NFDR QC-48, its *verified by* clause, read whole).
   It passes on the committed tree, and it must be shown to fail on a temporary copy of a test that
   makes such a call. That copy is made in a disposable directory, never in the product's main
   checkout.
3. **The fresh-clone deadline.** Raise `STAND_IN_DEADLINE_SECONDS` in
   `products/tracker18/tests/integration/test_fresh_clone.py` from 4 to a value above 4. NFDR RN-28
   says raising that bound is owed now. Its value is a bound on how long the test waits, not a speed
   bar, and any assertion built from it (such as the one at line 545) moves with it.

What must not be weakened:

- The harness `tests/timed_run.py` keeps its 1-second bar and its measurements. The by-hand run is not
  changed. `python3 tests/timed_run.py`, run from `products/tracker18`, still exits 0.
- No test asserts a speed, and none is added that does. Every other bound on how long a test waits
  for something to happen stays as it is.
- The project card's `Test command:` is not edited, and it exits 0 at the end. Putting the end-to-end
  run back into it is the `browser-harness` station's.
- Not in this change: the browser legs and the images' start (`browser-harness`), the carried
  end-to-end tests (`carried-e2e-through-browsers`), and the README text (`setup-text`).

**Sizing.** The acceptance boundary is one system responsibility: *the suite does not measure the
tracker's speed* (NFDR QC-48, with RN-28's raised deadline). Its source is the station's reached-when
and NFDR version 21's QC-48 and RN-28. The four test fixes, the walk that enforces them, and the
deadline raise are that one responsibility's obligations, so they ride one merge. The walk only means
something once the four calls are fixed, because before that it fails on the tree. Cases this change
turns green that are red when it opens: the new layer-6 walk, which does not exist yet. The four
timed-run tests are red only on a loaded machine; they are not reliably red today.

**Category:** nfdr
**Behaviour:** changing
**Lane:** full
**Classified because:** the station's reached-when 2 adds a layer-6 check that fails on a call of the harness with no timer, so what the suite reports changes (a new check). Every place the change touches is a test, which an NFDR row drives (QC-48, RN-28), so it is `nfdr`. Full lane, because small-lane clause 5 fails: the whole change is about timing — the timers the tests hand in and a wait deadline.

**Sealed:** 2026-11-21 — accepted; merged to `main` via `--no-ff`.
Environment: owners-mac — no CI
