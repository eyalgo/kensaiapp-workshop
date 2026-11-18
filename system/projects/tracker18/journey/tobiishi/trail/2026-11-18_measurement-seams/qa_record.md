# QA record — 2026-11-18_measurement-seams

Change: 2026-11-18_measurement-seams

Way in: browser

Base commit: fe5c8cfe42e16af2d74708a590d064bc2827077b

No reach: The browser way in opens the tracker's pages in headless Chromium, and every behaviour this change adds, changes or keeps (CP-439 to CP-450) lives in the timed-run harness `tests/timed_run.py`, its test file `tests/integration/test_timed_run.py` and the suite's own checks, which no page of the tracker runs or shows; the spec puts the tracker itself and its pages out of scope, so no scenario through a browser could fail before the change or pass after it.

Review notes: (1) The sort: CP-439, CP-441, CP-444, CP-445 and CP-446 are new or changed; CP-440, CP-442, CP-443, CP-447, CP-448, CP-449 and CP-450 are kept; CP-451 is untouched, because it names only what the change leaves alone. (2) CP-442 and CP-443 are the one kept behaviour an operator sees, the 106 lines and exit status of `python3 tests/timed_run.py`; the command way in could reach them, but the NFDR on main records `browser` and QA picks no way in of its own, so they stay held by the timed run itself, as CP-442 states. (3) CP-447 to CP-450 are the records' checks stated as rules (the suite, QC-28, QC-64, QC-62), not behaviour of the product, and are sorted kept because the two changed test files pass through them. No rule needed a question for the Product Owner.
