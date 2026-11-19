# Change request — 2026-11-19_build-the-copy-from-disk

**Request:** Make the Behave README scenarios build their copy of the repository from the files on disk, not by cloning the checkout's last commit.

In `products/tracker18/.behave/features/readme_copy.py`, `clone_repository` (lines 158-166) reads `git rev-parse --show-toplevel` and `git rev-parse HEAD`, clones that repository and checks that commit out, so a scenario types the last commit's README and not an edit in hand. Change it to build the copy the way `_clone` in `products/tracker18/tests/integration/test_fresh_clone.py` (lines 191-214) does:

- take the index's listing of the repository that holds the tracker (`git ls-files -z`), skip each listed file the disk no longer holds (a deletion that is not staged leaves the file in the index), and copy every other file to its own path in a folder of the scenario's scratch folder;
- make that folder a Git repository with one commit, and clone it into the directory the README's `git clone` names, as `clone_as_the_readme_says` and `fresh_copy` already ask of `clone_repository`;
- copy the whole repository, each file at its own path, not tracker18's folder alone: the README's last part starts tracker17 from the top of the copy, and a copy of tracker18 alone fails `the_readme_runs_tracker17_beside_tracker18.feature` for a reason that is not the README's. A file never staged is not copied.

Correct the module docstring and `clone_repository`'s docstring, which say the copy is a clone "at the commit that folder's checkout is on". `test_fresh_clone.py` is the model only: it is not imported and not changed.

Add one Behave check that proves the new construction, in a disposable copy of the repository: an uncommitted edit to the README is what the scenarios type, and a file deleted from disk but still listed in the index is absent from the copy. Run against `readme_copy.py` as it stands on `main` the check must fail on both; run after the change it passes. How the check reaches those two cases without editing or reading the checkout it runs from (a throwaway repository of its own, for instance) is the developer's to settle and record in its review notes.

Done when, each checkable in a disposable copy at the closing commit:

1. The new Behave check, run against `readme_copy.py` as it is on `main`, fails on both cases (the uncommitted README edit and the unstaged deletion); run after the change it passes.
2. `grep -n "rev-parse" products/tracker18/.behave/features/readme_copy.py` prints nothing (it prints lines 161 and 162 today).
3. `grep -n "commit" products/tracker18/.behave/features/readme_copy.py` prints no line of the module docstring or of `clone_repository`'s docstring that says the copy is made at a commit the checkout is on (both say so today).
4. From `products/tracker18/.behave`, `uv run --locked behave` exits 0, the tracker17 scenario included.

What must not be weakened: the copy is still made in the scenario's scratch folder and fetches nothing over the network, and no scenario reads from or writes to the checkout it was started from. The README's text, the NFDR and the product's code are not edited. NFDR § 9's sentence "The scenario still clones the commit" is the Principal Architect's edit once this lands. `check_test_isolation.py` reading `readme_copy.py` is not owed here (NFDR § 9 states the gap and gives no obligation). With no `git` or no repository the copy cannot be built and the scenario fails, as it does now (NFDR § 9).

**Sizing:** one capability, the README scenarios checking the files in hand. The acceptance boundary is station `2026-11-19_build-the-copy-from-disk`'s four reached-when items (source: that station and NFDR § 9, "The Behave README scenarios' copy is held to the same rule"). The change to `clone_repository`, its docstrings and the check that proves it are one boundary and stay together. Every case the change turns green that is red when it opens: the new check's two cases, which are red against `main`'s `readme_copy.py` by design and are added in the same change that turns them green; no other case is red.
**Category:** nfdr
**Behaviour:** changing
**Lane:** small
**Classified because:** the station's reached-when changes what the enforcement command (`uv run --locked behave`) reports: it gains a check, and the scenarios stop reading history (NFDR `nfdr` category note: a check that gains a rule is a new observable). Small because all six clauses hold: the request gives the construction, the two cases and the greps (1); every place it changes is a test helper or a Behave check, so the check's mechanism is the developer's to settle (2); each premise holds on `main`, the `rev-parse` reads at lines 161 and 162, the two docstrings, and `_clone` at lines 191-214 were read there (3); a Behave check is a test file and builds nothing new (4); it touches no saved data, its format, timing or credentials (5); NFDR § 9, the one entry governing `readme_copy.py`, is carried above: copy from disk, listed-but-missing files skipped, whole repository, never-staged not copied, no network (6).

**Sealed:** 2026-11-19 — accepted; merged to `main` via `--no-ff`.
Environment: owners-mac — no CI
