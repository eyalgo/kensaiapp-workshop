# 宿場 Shukuba refine — recommendations to the Principal PM — `2026-11-18_carry-tracker17-code`

*From the review of unit `2026-11-18_carry-tracker17-code`, 2026-11-18. The report beside this file
carries what the run did; this file carries what it could not do and no companion can carry.*

## To the Principal PM

### 1. Cut seeds for the SDD slices `long-motion-and-pause` and `two-themes`

- **Kind:** a seed to cut
- **Why:** The product's documents state the display choices, the pause control and motion, the two
  themes, and the setup text about them, and no seed carries any of it. The unit handed this work on
  twice with no owner. The route's only seeds are `first-board`'s four shares, so without a cut these
  slices never reach the route and the finish line's *Shows the design* bar, which runs in both
  themes, cannot be met. The other five slices after `first-board` (`slab-travel`, `narrow-and-sort`,
  `summary-towers`, `comments-and-name`, `delete-and-rename`) have no seed either; this unit handed
  none of their work on, so they are named here only so the cut can weigh them together.
- **Source:** the unit's `deferred_decisions.md`, entries 2 and 5 (`Owner: none`); `change_spec.md`
  § Out of Scope; `products/tracker18/docs/SDD.md` L904 (slice `long-motion-and-pause`) and L963
  (`two-themes`), and L843, L1014, L1056, L1092, L1118 for the other five; `system/projects/tracker18/finish_line.md`, bar 4; `ls journey/nemawashi/unpicked/`:
  the board, design-system and suite seeds only.
- **Why no companion carries it:** the documents already state the work. What is missing is a seed to
  walk it.

### 2. Cut a seed for the timed-run harness: its measurement seams and its timing tests under load

- **Kind:** a seed to cut
- **Why:** Two timing tests in `tests/integration/test_timed_run.py` fail when the machine is heavily
  loaded. Both of the unit's closing runs show it, and the integrity report says it "belongs to a seed
  of its own". The same file's four `monkeypatch.setattr` sites depart from the testing packet, and
  fixing them reshapes the harness's entry, which is the same reshaping. Both have no owner. The
  failure can stop any station whose bar asks for the whole suite to pass, the next one included.
- **Source:** the unit's `code-integrity-report.md`, *Calls made* item 1 and *Test evidence* (red run:
  4 failed, two of them timing cases, load average 23.72); `0ee36b0` body, *Closing run* (first gate
  call exited 1 on two timing cases at a load of 12 to 19); `deferred_decisions.md`, entry 6
  (`Owner: none`).
- **Why no companion carries it:** it names work, a change to the harness and the tests, not something
  a document should state. How the suite holds QC-48 is the Tech Lead's call inside that seed.
