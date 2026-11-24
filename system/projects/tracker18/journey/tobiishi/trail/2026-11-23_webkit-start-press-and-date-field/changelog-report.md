# Changelog report — 2026-11-23_webkit-start-press-and-date-field

## Change

- Change key: `2026-11-23_webkit-start-press-and-date-field`.
- Project: tracker18.
- The change's own product path: `products/tracker18`, in the instance repository.
- Considered changelog: `products/tracker18/CHANGELOG.md`, in the instance repository. It is the own
  product path's, and every product path the branch changes lies under it (22 files, all under
  `products/tracker18/tests/`). The branch's other changed paths sit in the change folder under
  `system/projects/tracker18/journey/`, which lies under no product path and is no listed root file.
- The path tool refused no project card. It resolved ka-desk, swe-benchmark-poc and tracker17 to
  their own product paths, which the branch does not change.

## Changelog

The product path keeps no changelog, and no other product path this run considered keeps one.

- `products/tracker18/CHANGELOG.md`, in the instance repository: the product path keeps no changelog
  on the change's branch, so no file was created there and no entry was written.

## What-left

The file was left as it was, because the change's own product path keeps no changelog. The branch's
tree holds no `products/tracker18/docs/what_left.md` either.

## Evidence

- The branch tip read at the start is `d4e1ff34c139b16f81f15d09c2b7d843cff4c170`, 37 commits ahead of
  `main`, from `de86a13e5` (change spec) to `d4e1ff34c` (implementation complete).
- `git cat-file -e` on the branch for `products/tracker18/CHANGELOG.md` and for
  `products/tracker18/docs/what_left.md` failed for both: neither path exists on the branch.
- `git ls-tree main products/tracker18/` lists no `CHANGELOG.md` there either.
- `git diff --name-only --no-renames main...2026-11-23_webkit-start-press-and-date-field` lists only
  files under `products/tracker18/tests/` and the change folder.
