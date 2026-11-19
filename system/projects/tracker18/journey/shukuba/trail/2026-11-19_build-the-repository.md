# 宿場 Shukuba — the fresh-clone test builds the repository it clones

*Item 1 on the active 根回し Nemawashi `tracker18 · nemawashi · 2026-11-18_fresh-clone-test-builds-its-own-repository`. Slug: `build-the-repository`.*

## What it is

`_clone` in `products/tracker18/tests/integration/test_fresh_clone.py` clones the checkout's own latest commit: it runs `git rev-parse HEAD` and clones the toplevel, so a run on a dirty tree checks the last commit's README, not the edit in hand. This station makes the test build the repository it clones. It makes a folder, copies in the product's files as they stand on disk, keeps the product at `products/tracker18/`, makes a repository of that folder and clones it. The copy skips what `.gitignore` ignores and skips a file deleted and not yet staged. This is one station, apart from the second item, because the clone is the riskier edit and its bar is checked by running new stand-in cases, not by a grep alone. The data read the test also makes is the next station's.

## Reached when

All of these hold, each checkable by a fresh session:

1. New stand-in cases sit in `products/tracker18/tests/integration/test_fresh_clone.py` (or a test file beside it) and fail against the test as it stands at the opening of this station, and pass after: (a) an uncommitted edit to a tracked file is what the clone holds; (b) a tracked file deleted on disk and not staged is absent from the clone. Run in a disposable copy at the opening commit, the cases fail; at the closing commit they pass.
2. A guard case beside them: a file the product's `.gitignore` ignores, present on disk, is absent from the clone.
3. `grep -n "rev-parse" products/tracker18/tests/integration/test_fresh_clone.py` prints nothing. Before the work it prints two lines, `_clone`'s `rev-parse --show-toplevel` and `rev-parse HEAD`, so the bar can fail. `_clone`'s docstring names no commit.
4. `uv run --locked --project products/tracker18 pytest products/tracker18/tests/` exits 0, run in a disposable copy at the closing commit.

## Guardrail

- The test builds from files on disk. It does not read history and does not need a commit to exist for the edit in hand.
- The product keeps its place at `products/tracker18/` inside the folder the test makes, so the README's commands run as they do for a stranger.
- The real `git`, `/bin/sh` and command folders the test keeps stay: the owner ruled them allowed for a layer-2 test (NFDR version 9).
- The test and its helpers are the only code changed. The README's text and the NFDR are not edited. A docstring this change makes false is corrected in the same change.
- **Not here:** the data read, `_data_state` and the before-and-after `data/` comparison, are `tracker18 · nemawashi · 2026-11-18_fresh-clone-test-builds-its-own-repository`'s item 2, `drop-the-data-read`.
