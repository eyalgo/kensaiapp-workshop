# Changelog report — 2026-12-31_drop-running-now-from-the-project-screen

## Change

- Change key: `2026-12-31_drop-running-now-from-the-project-screen`. Project: ka-desk. The change's own product path: `products/ka-desk`, in the instance repository.
- Considered changelog: `products/ka-desk/CHANGELOG.md`, in the instance repository. It is considered because it is the own product path's, and every product path the branch changes lies under it.
- The branch changes no listed root file, so `core/tools/CHANGELOG.md` is not considered. Its other changed paths sit in the change folder under `system/projects/ka-desk/journey/`, which lies under no product path.
- The path tool refused no project card. It resolved ka-desk, ka-watch, swe-benchmark-poc, tracker17 and tracker18, each to a product path under `products/` in the instance repository.

## Changelog

The product path keeps no changelog, and no other product path this run considered keeps one.

- `products/ka-desk/CHANGELOG.md`, in the instance repository: the branch's tree holds no such file, so `products/ka-desk` keeps no changelog, and no file was created there.

## What-left

The change's own product path keeps no changelog, so `products/ka-desk/docs/what_left.md` was left as it was. The branch's tree holds no such file either.

## Evidence

- The branch tip read at the start is `e9e5110c247f47e4133390eeccf9fe21206664cf`, the developer's "implementation complete" commit.
- `git cat-file -e` for `products/ka-desk/CHANGELOG.md` and for `products/ka-desk/docs/what_left.md` at that tip both reported that the path does not exist.
- `git diff --name-only --no-renames main...` on the branch lists paths under `products/ka-desk/` and three files in the change folder, and no root file.
