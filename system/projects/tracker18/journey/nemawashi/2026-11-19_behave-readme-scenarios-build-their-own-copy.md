# 根回し Nemawashi seed — make the Behave README scenarios build their copy from the files on disk

## What it is

The Behave scenarios that type the README's commands make their copy in
`products/tracker18/.behave/features/readme_copy.py`. Today `clone_repository` (L158-L166) reads
`git rev-parse --show-toplevel` and `git rev-parse HEAD`, clones that repository and checks that commit
out. So a scenario reads the repository's history, and a run before a commit checks the last commit's
README, not the edit in hand. After this seed, the copy is built from the files on disk: the index's
listing, less the listed files missing on disk, made into a repository in the scenario's scratch folder
and cloned into the directory the README's `git clone` would make. A file never staged is not copied. A
stranger who edits the README and runs the scenarios gets the answer for the README in front of them.

The copy holds every file of the repository that holds the tracker, each at its own path, not
tracker18's files alone. The README's last part starts tracker17 from the top of the copy
(`.behave/features/the_readme_runs_tracker17_beside_tracker18.feature`), and a copy holding only tracker18
would fail that scenario for a reason that is not the README's.

Serves the Way `show-it-real`: the scenarios a stranger reruns have to check what they have, not what
was last committed. Moves the finish line's second bar, Simple to set up, whose written instructions
these scenarios type, and its first bar, Works.

## Source

Cut from `products/tracker18/docs/nfdr.md` § 9, the bullet "The Behave README scenarios' copy is held to
the same rule" (Settled, version 13): "So the copy is to be built from the files on disk, not cloned from
the checkout's commit", and "The scenario still clones the commit. `clone_repository` reads `git
rev-parse --show-toplevel` and `git rev-parse HEAD`". Grounded by
`grep -n "rev-parse" products/tracker18/.behave/features/readme_copy.py`: L161 and L162. The pattern to
follow is `_clone` in `products/tracker18/tests/integration/test_fresh_clone.py` (L191-L214), which
builds its copy from `git ls-files -z`, skips a listed file the disk no longer holds, `git init`s the
scratch folder and clones it. Drawn by the four-document pass, not from a slice: no SDD slice states it.
Named as owed by `tracker18 · nemawashi · 2026-11-18_fresh-clone-test-builds-its-own-repository`'s refine
(the docs cut it called for) and not carried by any candidate in the pool (`grep -rln
"readme_copy\|clone_repository" system/projects/tracker18/journey/nemawashi/unpicked` prints nothing).

## Stations — dynamic checklist

- [ ] build-the-copy-from-disk — `clone_repository` builds the repository from the index's listing less the listed files missing on disk, every file of the repository that holds the tracker at its own path, and clones it into the directory the README's `git clone` names; a Behave check made to fail today shows an uncommitted README edit is what the scenarios type and an unstaged deletion is absent from the copy; `grep -n "rev-parse" products/tracker18/.behave/features/readme_copy.py` prints nothing and the module docstring names no commit; `uv run --locked behave` from `products/tracker18/.behave` exits 0, the tracker17 scenario included

Route re-cut by the PM, 2026-11-19: one station kept as the cutter proposed it, since the work is one change to one file; its bar now names the index-less-missing-files construction and a check that fails today for the uncommitted edit and the unstaged deletion, because the proposal's bar left both unproven by anything a fresh session could run.

## Relation to existing work

Same rule, other layer, as `tracker18 · nemawashi · 2026-11-18_fresh-clone-test-builds-its-own-repository`,
retired 2026-11-19: that seed changed `tests/integration/test_fresh_clone.py`; this one changes
`.behave/features/readme_copy.py`. No file overlaps. Its `_clone` is the model, not a dependency: it is
not imported (a Behave helper and a pytest test share no module).

`tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline` leaves `.behave/` to the
chain's QA step in its Out line. This seed is the one place the copy's change is owned, so that seed is
not widened to take it.

## Out (later / elsewhere)

The NFDR § 9 sentence "The scenario still clones the commit" and its "When that change lands, this bullet
drops this sentence": the Principal Architect's edit once this lands. This seed edits no NFDR.
`check_test_isolation.py` not reading `.behave/features/readme_copy.py`: NFDR § 9 states that gap and
gives no obligation to close it. The fresh-clone test's own copy: already done by the retired seed above.
