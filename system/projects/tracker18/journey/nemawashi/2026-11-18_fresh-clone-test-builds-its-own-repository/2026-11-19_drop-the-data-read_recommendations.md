# 宿場 Shukuba refine — recommendations to the Principal PM — `2026-11-19_drop-the-data-read`

*From the review of unit `2026-11-19_drop-the-data-read`, 2026-11-19. The report beside this file carries what the run
did; this file carries what it could not do and no companion can carry.*

## To the Principal PM

### 1. Retire the seed once its last station closes

- **Kind:** a seed to retire
- **Why:** both stations are walked: `build-the-repository` is ticked, and `drop-the-data-read` is reached and owed its close. The test builds its own repository and reads neither history nor `data/`, which is what the seed set out to make true.
- **Source:** `tracker18 · nemawashi · 2026-11-18_fresh-clone-test-builds-its-own-repository` (lines 29–30); the report's Considered row 1; `grep -n "rev-parse\|_data_state" products/tracker18/tests/integration/test_fresh_clone.py` prints nothing
- **Why no companion carries it:** it is a move on the journey, not something a document states.

### 2. Cut a seed for the Behave README scenarios' copy

- **Kind:** a seed to cut
- **Why:** NFDR version 12 holds the Behave README scenarios' copy to the fresh-clone test's rule — built from the files on disk, every file of the repository at its own path — and says the scenario still clones the commit and that changing it is the delivery tier's. No seed carries that change, and this seed's cut covers only the pytest test.
- **Source:** `products/tracker18/docs/nfdr.md:561-586`; `products/tracker18/.behave/features/readme_copy.py:161-162` (`git rev-parse --show-toplevel`, `git rev-parse HEAD`); `grep -rl "readme_copy\|Behave README\|README scenario"` over the active seed, `unpicked/` and the open station prints nothing
- **Why no companion carries it:** the document already says what is required; what is missing is the work, which is a seed.
