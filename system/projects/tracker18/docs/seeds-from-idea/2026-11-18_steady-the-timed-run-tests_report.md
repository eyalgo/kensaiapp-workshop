# Cut report — steady the timed-run harness: its measurement seams, and its timing tests under load

*Brief: `system/projects/tracker18/docs/seeds-from-idea/2026-11-18_steady-the-timed-run-tests_brief.md`. 2026-11-18. Outcome: cut.*

One seed, because the ask names one ("Cut a seed for …"), and it names both pieces as one reshaping
of the harness's entry.

## The ask, line by line

| Ask line | Carried by | Or why not |
|---|---|---|
| "Cut a seed for the timed-run harness: its measurement seams and its timing tests under load" | `tracker18 · nemawashi · 2026-11-18_steady-the-timed-run-tests` | — |
| "Two timing tests in `tests/integration/test_timed_run.py` fail when the machine is heavily" | `tracker18 · nemawashi · 2026-11-18_steady-the-timed-run-tests`, station `timing-under-load` | — |
| "The same file's four `monkeypatch.setattr` sites depart from the testing packet, and" | `tracker18 · nemawashi · 2026-11-18_steady-the-timed-run-tests`, station `measurement-seams` | — |
| "fixing them reshapes the harness's entry, which is the same reshaping. Both have no owner. The" | `tracker18 · nemawashi · 2026-11-18_steady-the-timed-run-tests`, both stations | — |
| "failure can stop any station whose bar asks for the whole suite to pass, the next one included." | `tracker18 · nemawashi · 2026-11-18_steady-the-timed-run-tests`, station `timing-under-load` | — |

## Upstream items raised

none

## Earlier rulings this ask changes

none

## Could also be cut

none

## Grounding and checks

- The four sites hold, at new lines: `grep -nE "monkeypatch.setattr\(harness" products/tracker18/tests/integration/test_timed_run.py` printed L3360, L3743, L4692, L5420 (the deferred decision cites tracker17's L3357, L3740, L4591, L5319). Holds; the seed carries tracker18's lines.
- The two timing tests exist: L86 and L799 of the same file. `main` is at `products/tracker18/tests/timed_run.py` L1816.
- Sweep: no seed in the instance seedbed, or in any project's root, `unpicked/` or `trail/`, carries the harness's seams or its timing under load for tracker18. tracker17's `trail/` holds its own timed-run work on tracker17's copy, which is a finished product's record and not this work.
- The NFDR carries a standing companion (`products/tracker18/docs/architecture_open_issues.md`, item 2.1 unanswered, on § 9's fresh-clone test). The seed draws nothing from the NFDR: its bars rest on the code and the unit's reports, and QC-48 is named only as the recommendation names it. So the unsettled-document stop does not fire.
