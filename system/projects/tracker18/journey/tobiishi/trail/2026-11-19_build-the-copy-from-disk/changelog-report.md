# Changelog report — 2026-11-19_build-the-copy-from-disk

## Change

- Change key: `2026-11-19_build-the-copy-from-disk`, project tracker18, product path `products/tracker18` in the instance repository.
- Considered changelog: `products/tracker18/CHANGELOG.md`, in the instance repository, because it is the change's own product path's. Every path the branch changes lies under that product path too: `products/tracker18/.behave/features/readme_copy.py`, `products/tracker18/.behave/features/steps/readme_copy_steps.py` and `products/tracker18/.behave/features/the_readme_copy_is_built_from_the_files_on_disk.feature`.
- No listed root file changed, so `core/tools/CHANGELOG.md` was not considered.
- The path tool resolved every other project card (swe-benchmark-poc, tracker17) and refused none.

## Changelog

The product path keeps no changelog, and no other product path this run considered keeps one.

- `products/tracker18/CHANGELOG.md`, instance repository: the product path keeps no changelog, so no file was created there.

## What-left

The file was left as it was, because the change's own product path keeps no changelog. The branch's tree holds no `products/tracker18/docs/what_left.md` either.

## Evidence

- `git cat-file -e 2026-11-19_build-the-copy-from-disk:products/tracker18/CHANGELOG.md` failed: the path does not exist on the branch's tree.
- `git cat-file -e 2026-11-19_build-the-copy-from-disk:products/tracker18/docs/what_left.md` failed: the path does not exist on the branch's tree.
- `git diff --name-only --no-renames main...2026-11-19_build-the-copy-from-disk` lists only the three Behave files named above.
- The branch's source commits over the product: `45b46cef24`, `a093c5b2cc`, `5acc529044`, closed by the marker commit `2773e11e49`. The change is a small-lane change, so the change folder holds `change_request.md` alone.
