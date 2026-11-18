# Brief — steady the timed-run harness: its measurement seams, and its timing tests under load

## Owning project

`tracker18`

## The ask

The recommendation `nemawashi-refine` is answering: `2026-11-18_carry-tracker17-code #2`, written by
the PM's `shukuba-refine` of `tracker18 · tobiishi · 2026-11-18_carry-tracker17-code`, addressed to
the Principal PM, and filed with `tracker18 · nemawashi · 2026-11-17_carry-tracker17-and-run-it-on-its-own-address`.

system/projects/tracker18/journey/nemawashi/trail/2026-11-17_carry-tracker17-and-run-it-on-its-own-address/2026-11-18_carry-tracker17-code_recommendations.md:L25 "Cut a seed for the timed-run harness: its measurement seams and its timing tests under load"

system/projects/tracker18/journey/nemawashi/trail/2026-11-17_carry-tracker17-and-run-it-on-its-own-address/2026-11-18_carry-tracker17-code_recommendations.md:L28 "Two timing tests in `tests/integration/test_timed_run.py` fail when the machine is heavily"

system/projects/tracker18/journey/nemawashi/trail/2026-11-17_carry-tracker17-and-run-it-on-its-own-address/2026-11-18_carry-tracker17-code_recommendations.md:L30 "The same file's four `monkeypatch.setattr` sites depart from the testing packet, and"

system/projects/tracker18/journey/nemawashi/trail/2026-11-17_carry-tracker17-and-run-it-on-its-own-address/2026-11-18_carry-tracker17-code_recommendations.md:L31 "fixing them reshapes the harness's entry, which is the same reshaping. Both have no owner. The"

system/projects/tracker18/journey/nemawashi/trail/2026-11-17_carry-tracker17-and-run-it-on-its-own-address/2026-11-18_carry-tracker17-code_recommendations.md:L32 "failure can stop any station whose bar asks for the whole suite to pass, the next one included."

## Evidence

system/projects/tracker18/journey/tobiishi/trail/2026-11-18_carry-tracker17-code/code-integrity-report.md:L181 "on a loaded machine. I took the second. `uptime` read a load average of 23.72 at the end of that"

system/projects/tracker18/journey/tobiishi/trail/2026-11-18_carry-tracker17-code/code-integrity-report.md:L184 "timing unchanged, and this review touched neither. **Whose:** the Tech Lead, for how the suite"

system/projects/tracker18/journey/tobiishi/trail/2026-11-18_carry-tracker17-code/code-integrity-report.md:L186 "run or get their own gate. That belongs to a seed of its own, not this change."

system/projects/tracker18/journey/tobiishi/trail/2026-11-18_carry-tracker17-code/code-integrity-report.md:L236 "That earlier run is the red run, made before any fix: 3431 passed, 2 skipped, 4 failed. The"

system/projects/tracker18/journey/tobiishi/trail/2026-11-18_carry-tracker17-code/deferred_decisions.md:L45 "The timed-run test's patched measurements — packet departure, handed on by development-design"

system/projects/tracker18/journey/tobiishi/trail/2026-11-18_carry-tracker17-code/deferred_decisions.md:L48 "the fix makes `main` take its measurements as collaborators, which reshapes the harness's entry and every test of it"

products/tracker18/docs/nfdr.md:L629 "| QC-48 | response time | `python3 tests/timed_run.py` | the tree | `development-implementation`, on the owner's machine |"

The four sites on main today (session's), from `grep -nE "monkeypatch.setattr\(harness" products/tracker18/tests/integration/test_timed_run.py`, which printed L3360 (`measure_task_filter`), L3743 (`measure_task_sort`), L4692 (`measure_project_summary`) and L5420 (`name`).

The developer's closing commit of the same unit, `0ee36b0`, says in its body (session's reading of `git log -1 --format=%B 0ee36b0`): the gate's first call exited 1 on two timing cases of `test_timed_run.py` at a load average of 12 to 19, the file then passed 369 of 369 run alone, and the repeated call exited 0.

## Security source

none

## Already swept

- No candidate in `system/projects/tracker18/journey/nemawashi/unpicked/` carries it (session's): the board seed's `speed-bar` station asks only that `python3 tests/timed_run.py` exits 0, and the suite seed and the design-system seed name neither the harness's seams nor its timing tests.
- No product document should state it (session's): the NFDR's QC-48 already sets the timed run's bar and who runs it; how the suite's own tests of that harness hold on a loaded machine, and how they hand the harness its measurements, is the delivery tier's work, as the recommendation's L37-L38 says.

## Look at

- `products/tracker18/tests/timed_run.py` — the harness whose entry the seams fix reshapes.
- `products/tracker18/tests/integration/test_timed_run.py` — the four `monkeypatch.setattr` sites and the timing cases.
- `<CORE>/doctrine/engineering/testing_python.md` § Rules — the packet line the four sites depart from.
- `system/projects/tracker18/journey/tobiishi/trail/2026-11-18_carry-tracker17-code/code-integrity-report.md` § Calls made, item 1 — the two readings of the timing failures.

## Out

system/projects/tracker18/journey/nemawashi/trail/2026-11-17_carry-tracker17-and-run-it-on-its-own-address/2026-11-18_carry-tracker17-code_recommendations.md:L38 "a document should state. How the suite holds QC-48 is the Tech Lead's call inside that seed."

## Rulings

none
