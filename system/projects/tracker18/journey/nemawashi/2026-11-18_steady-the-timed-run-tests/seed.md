# 根回し Nemawashi seed — steady the timed-run harness: its measurement seams, and its timing tests under load

## What it is

Two timing tests in `products/tracker18/tests/integration/test_timed_run.py`,
`test_timed_run_exercises_and_reports_task_volume` (L86) and
`test_timed_run_reports_name_save_and_landing_at_exact_volume` (L799), fail when the machine is
heavily loaded, and pass again when it is not (they no longer fail since the measurement seams landed; see the timing-under-load divergence line below). The carry's red run failed them at a load average of
23.72 and its closing run failed a pair at 12 to 19, while each repeat passed. So any station whose
bar asks for the whole suite to pass can fail for a reason that is not its own. The same file stands
a rejected measurement in through `monkeypatch.setattr(harness, …)` at four sites (L3360, L3743,
L4692, L5420, from `grep -nE "monkeypatch.setattr\(harness" tests/integration/test_timed_run.py`),
against the testing packet's rule that a seam is a hand-written fake passed to the constructor.
Fixing them makes `main` in `products/tracker18/tests/timed_run.py` (L1816) take its measurements as
collaborators, which reshapes the harness's entry. After this seed, both are gone: the harness takes
its measurements as handed-in collaborators, and a loaded machine no longer fails the suite.

Serves the Way `show-it-real`: a stranger who clones the instance and runs the suite the README
names should see it pass, not fail on a slow machine. Moves the finish line's first bar, Works (the
full automated suite passes).

## Source

Cut from `system/projects/tracker18/docs/seeds-from-idea/2026-11-18_steady-the-timed-run-tests_brief.md`,
which quotes recommendation 2 of the PM's `shukuba-refine` of
`tracker18 · tobiishi · 2026-11-18_carry-tracker17-code`, filed with
`tracker18 · nemawashi · 2026-11-17_carry-tracker17-and-run-it-on-its-own-address`:
"Cut a seed for the timed-run harness: its measurement seams and its timing tests under load";
"Two timing tests in `tests/integration/test_timed_run.py` fail when the machine is heavily";
"The same file's four `monkeypatch.setattr` sites depart from the testing packet, and";
"fixing them reshapes the harness's entry, which is the same reshaping. Both have no owner. The";
"failure can stop any station whose bar asks for the whole suite to pass, the next one included."

Grounded on that unit's `code-integrity-report.md` § Calls made, item 1 (the two readings of the
failures, and "That belongs to a seed of its own, not this change."), its `deferred_decisions.md`
entry *The timed-run test's patched measurements* (`Owner: none`), its developer's closing commit
`0ee36b0`, and `<CORE>/doctrine/engineering/testing_python.md` § Rules.

## Stations — dynamic checklist

- [x] measurement-seams — `main` in `tests/timed_run.py` takes its measurements as collaborators handed in; `grep -nE "monkeypatch.setattr\(harness" tests/integration/test_timed_run.py` prints nothing (it prints four sites today), the tests that used them pass hand-written fakes to `main` instead, and `python3 tests/timed_run.py` from the product root and `uv run --locked pytest tests/` still exit 0
- [x] timing-under-load — with busy processes holding the load average above 12 (read by `os.getloadavg()` before each run), `uv run --locked pytest tests/` exits 0 across three runs in a row with both timing cases still collected, `python3 tests/timed_run.py` exits 0, and neither `tests/timed_run.py` nor `tests/integration/test_timed_run.py` has changed since `dab409a`

The re-cut keeps the proposal's two stations and their order, and sharpens both bars. Order stands as a real dependency, since the timing fix is built on `main`'s reshaped entry. *measurement-seams*: its reached-when named a command that exits 0 today, which checks nothing alone, so the four-site grep and the whole-suite exit are the bar and the command stays as a guard. *timing-under-load*: "made and recorded" described an act, so the bar is a loaded-machine run that fails today and passes after, the load read from the machine; the Tech Lead's call stays open between the two readings, as the seed's fence says. No SDD slice covers harness work, so no whole-slice rule or split item applies.

*timing-under-load*, re-aimed 2026-11-19 by the PM's refine of `tracker18 · tobiishi · 2026-11-19_timing-under-load`: the two cases no longer fail under load since *measurement-seams* landed (that unit's halt report: six loaded runs at `dab409a`, loads 13 to 111, all passing; the refine's own three runs at loads 21 to 30 passed too). So the bar drops the design choice and the failing-base check, which no run can now meet, and keeps the loaded-suite run as the proof.

## Relation to existing work

`tracker18 · nemawashi · 2026-11-17_draw-the-board-as-slabs-on-the-stage` asks in its `speed-bar`
station that `python3 tests/timed_run.py` exits 0; this seed leaves that command working and does
not touch the one-second limit itself. `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`
is a full-suite bar this failure can stop.

## Out (later / elsewhere)

"How the suite holds QC-48 is the Tech Lead's call inside that seed" — the recommendation's own
fence: this seed does not choose between the two readings in advance. Any change to the one-second
limit, to what the timed run measures, or to tracker17's copy of the same tests.
