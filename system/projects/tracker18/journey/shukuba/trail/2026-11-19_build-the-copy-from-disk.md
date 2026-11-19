# 宿場 Shukuba — the Behave README scenarios build their copy from the files on disk

*Item 1 on the active 根回し Nemawashi `tracker18 · nemawashi · 2026-11-19_behave-readme-scenarios-build-their-own-copy`. Slug: `build-the-copy-from-disk`.*

## What it is

`clone_repository` in `products/tracker18/.behave/features/readme_copy.py` clones the checkout's last commit (it reads `git rev-parse --show-toplevel` and `git rev-parse HEAD`). Change it to build the copy from the files on disk, the way `_clone` in `products/tracker18/tests/integration/test_fresh_clone.py` does: take the index's listing (`git ls-files -z`) of the repository that holds the tracker, skip each listed file the disk no longer holds, copy every other file to its own path, `git init` a repository in the scenario's scratch folder, commit it, and clone it into the directory the README's `git clone` names. The copy holds the whole repository, not tracker18's folder alone, so the tracker17 scenario still runs. It is one change to one file, plus the Behave check that proves it; the module and function docstrings stop naming a commit.

## Reached when

1. A Behave check added by this station shows, in a disposable copy of the repository, that an uncommitted edit to the README is what the scenarios type, and that a file deleted from disk but still listed in the index is absent from the copy. Run against `readme_copy.py` as it stands before this station (`git clone` of `HEAD`), the check fails on both; run after, it passes.
2. `grep -n "rev-parse" products/tracker18/.behave/features/readme_copy.py` (case-sensitive, basic regex) prints nothing; it prints lines 161 and 162 before the work.
3. `grep -n "commit" products/tracker18/.behave/features/readme_copy.py` prints no line of the module docstring or of `clone_repository`'s docstring that says the copy is made at a commit the checkout is on (both say so before the work).
4. From `products/tracker18/.behave`, `uv run --locked behave` exits 0, the tracker17 scenario (`the_readme_runs_tracker17_beside_tracker18.feature`) included.

## Guardrail

- The copy is still made in the scenario's scratch folder and fetches nothing over the network; no scenario reads from or writes to the checkout it was started from.
- `tests/integration/test_fresh_clone.py` is not imported and not changed; its `_clone` is the model only.
- The copy holds every file of the repository, each at its own path; a copy of tracker18's files alone fails the tracker17 scenario for a reason that is not the README's.
- A file never staged is not copied.
- Not here: NFDR § 9's sentence "The scenario still clones the commit" (the Principal Architect's edit after this lands); `check_test_isolation.py` reading `readme_copy.py` (NFDR § 9 states the gap and gives no obligation); `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`.
