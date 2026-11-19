# 根回し Nemawashi seed — make the fresh-clone test build its own repository and leave the saved tasks alone

## What it is

`products/tracker18/tests/integration/test_fresh_clone.py` checks that the README's commands start the
tracker from a fresh clone. Today it clones the checkout's own latest commit (`_clone`, L188-L192:
`git rev-parse HEAD`, then `git clone` of the toplevel), so it reads the repository's history, and a run
before a commit checks the last commit's README, not the edit in hand. It also reads every file under the
operator's `data/` before and after the run (`_data_state(data)`, L491-L505). After this seed, the test
builds the repository it clones in a folder it makes, from the product's files as they stand on disk, and
reads neither history nor `data/`. A stranger running the suite on a dirty tree gets the answer for the tree
in front of them.

Serves the Way `show-it-real`: the suite a stranger reruns has to check what they have, not what was last
committed. Moves the finish line's first bar, Works (the full suite passes), and its second bar, Simple to
set up, whose check this test is.

## Source

Cut from `products/tracker18/docs/nfdr.md` § 9, the bullet "The fresh-clone test uses the machine's own
tools": "The history read and the saved-tasks read are turned down", "The test is to build the repository it
clones in a folder it makes", and "Until the test changes, both reads are still in it" (version 9; owner's
answers in `products/tracker18/docs/trail/architecture/cycle-5.md` § 2.2 and `cycle-6.md` § 2.1). Grounded
by `grep -n "rev-parse\|_data_state" products/tracker18/tests/integration/test_fresh_clone.py`: both reads
are on disk. Drawn by the four-document pass, not from a slice: no SDD slice states it.

## Stations — dynamic checklist

- [x] build-the-repository — the fresh-clone test makes a folder, copies in the product's files as they stand on disk (skipping what `.gitignore` ignores and any file deleted and not yet staged), keeps the product at `products/tracker18/`, and clones that; new stand-in cases fail today and pass after (an uncommitted edit is what runs; a file deleted and not staged is absent from the clone), a gitignored file absent from the clone stands as a guard beside them; `grep -n "rev-parse" tests/integration/test_fresh_clone.py` prints nothing and `_clone`'s docstring names no commit; `uv run --locked pytest tests/` exits 0
- [ ] drop-the-data-read — `_data_state` and the before-and-after `data/` comparison are gone from the test (`grep -n "_data_state" tests/integration/test_fresh_clone.py` prints nothing), the test's docstrings name no read of `data/`, and the first-line and first-run-page checks and the two `DEFAULT_LOCATION` tests, which already fail for a run that writes there, still do; `uv run --locked pytest tests/` exits 0

Re-cut from three stations to two. `say-it-in-the-test` is merged into the two before it: a docstring is true or false of the code beside it, so each station's bar carries the docstrings of the read it removes, and a station that only reworded them would be a station whose value is that the others landed. The NFDR § 9 sentence "until the test changes" stays the Principal Architect's once both are reached, and this seed edits no NFDR. The bar of `build-the-repository` now names the cases that fail today, since "no `git rev-parse HEAD` stays" alone is a removal a grep checks but a run does not. The order stands as risk, not dependency: the clone is the riskier edit, and either could land first.

## Relation to existing work

`tracker18 · nemawashi · 2026-11-18_steady-the-timed-run-tests`, retired 2026-11-19, worked on the tests
layer too but in different files, `tests/timed_run.py` and `tests/integration/test_timed_run.py`; the two
did not overlap.

## Out (later / elsewhere)

The real `git`, `/bin/sh` and command folders the test keeps: the owner ruled them allowed for a layer-2
test (NFDR version 9). The shared core's machine rule, which the finding
`docs/findings/2026-11-18_the-machine-rule-binds-every-layer-where-the-owner-reads-real-resources-above-layer-1.md`
records. The README's text.
