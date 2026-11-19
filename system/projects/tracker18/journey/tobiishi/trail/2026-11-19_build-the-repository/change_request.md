# Change request — 2026-11-19_build-the-repository

**Request:** Make the fresh-clone test build the repository it clones, from the product's files as they stand on disk, instead of cloning the checkout's latest commit.

Today `_clone` in `products/tracker18/tests/integration/test_fresh_clone.py` runs `git rev-parse --show-toplevel` and `git rev-parse HEAD`, clones the toplevel and checks out that commit. So a run on a dirty tree checks the last commit's README, not the edit in hand. After this change, `_clone` makes a folder, copies in the product's files as they are on disk, keeps the product at `products/tracker18/` inside that folder, makes a repository of the folder, and clones that repository, so the README's commands run as they do for a stranger. The copy skips what the product's `.gitignore` ignores and skips a tracked file deleted on disk and not yet staged. The test reads no history, and no commit has to exist for the edit in hand.

New stand-in cases go in `test_fresh_clone.py` (or a test file beside it). Each fails against the test as it stands at the opening of this change and passes after it:

1. An uncommitted edit to a tracked file is what the clone holds.
2. A tracked file deleted on disk and not staged is absent from the clone.

A guard case sits beside them: a file the product's `.gitignore` ignores, present on disk, is absent from the clone.

Also required: `grep -n "rev-parse" products/tracker18/tests/integration/test_fresh_clone.py` prints nothing (it prints two lines today), `_clone`'s docstring names no commit, and `uv run --locked --project products/tracker18 pytest products/tracker18/tests/` exits 0. The existing stand-in cases (`_stand_in_source` and the runs built on it) and the call of `run_fresh_clone` with `source=PRODUCT_ROOT` keep passing on the new `_clone`. Any docstring this change makes false is corrected in the same change.

What must not be weakened: the product keeps its place at `products/tracker18/` in the folder the test makes. The test builds from files on disk and reads no history. The real `git`, `/bin/sh` and command folders the test keeps stay (the owner ruled them allowed for a layer-2 test, NFDR version 9). Only the test and its helpers change: the README's text, the NFDR and the product's code are not edited. The data read (`_data_state` and the before-and-after `data/` comparison) is not touched here, it is the next station's.

**Sizing:** one capability, the clone the test checks being the tree in hand. The acceptance boundary is station `2026-11-19_build-the-repository`'s four reached-when items (source: that station and NFDR § 9, "The fresh-clone test uses the machine's own tools"). The three new cases, the removal of `rev-parse` and the docstring correction are the one boundary's proof and stay together. Every case the change turns green that is red when it opens: the two new stand-in cases (an uncommitted edit; a file deleted and not staged). The guard case is green at open.
**Category:** nfdr
**Behaviour:** changing
**Lane:** full
**Classified because:** the station's reached-when changes what the enforcement command (the fresh-clone test) reports: it now judges the tree on disk, so a dirty tree gets a different verdict than before, and it gains new cases. That is an `nfdr` change whose check decides pass or fail on a different basis. It is full because the request leaves the copying mechanism (how files are enumerated, how the ignore rule is applied) to the design, which clause 2 allows only where every place changed is a test; but clause 6 applies NFDR § 9, and the copying touches the stand-in repository helpers the other cases share, so the lane checks catch what a short path would not.

**Sealed:** 2026-11-19 — accepted; merged to `main` via `--no-ff`.
Environment: owners-mac — no CI
