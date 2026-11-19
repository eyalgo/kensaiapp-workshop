# Changelog report — 2026-11-19_drop-the-data-read

## Change

The change `2026-11-19_drop-the-data-read`, made under the project tracker18. Its own product path is
`products/tracker18`, in the instance repository.

Considered changelogs:

- `products/tracker18/CHANGELOG.md`, in the instance repository. It is considered because it is the own
  product path's, and because the one path the branch changes,
  `products/tracker18/tests/integration/test_fresh_clone.py`, lies under that product path.

The path tool resolved every project card (swe-benchmark-poc, tracker17, tracker18) and refused none.
No listed root file changed.

## Changelog

The product path keeps no changelog, and no other product path this run considered keeps one.

- `products/tracker18/CHANGELOG.md`, in the instance repository: the product path keeps no changelog,
  because the branch's tree holds no such file, so no file was created there and no entry was written.

## What-left

The file was left as it was because the change's own product path keeps no changelog. The branch's
tree holds no `products/tracker18/docs/what_left.md` either.

## Evidence

- The branch changes one path since it left `main`: `products/tracker18/tests/integration/test_fresh_clone.py`,
  14 lines deleted, in commit `76543e59e73c` ("drop the fresh-clone test's read of the saved tasks"),
  followed by the closing marker commit `3345a35f9ce3`.
- `git cat-file -e` on the branch found no `products/tracker18/CHANGELOG.md` and no
  `products/tracker18/docs/what_left.md`.
