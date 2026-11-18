# Changelog report — 2026-11-18_write-setup-instructions

## Change

The change `2026-11-18_write-setup-instructions` was made under the project tracker18. Its own product path is `products/tracker18`, in the instance repository.

One changelog was considered: `products/tracker18/CHANGELOG.md`, in the instance repository. It is the own product path's changelog, and every product file the branch changes lies under that path. The branch changes no root file that the structure map logs in `core/tools/CHANGELOG.md`. Its other changed paths sit in the change folder under `system/projects/tracker18/journey/`, which lies under no product path.

The path tool resolved the card of every project in the instance: swe-benchmark-poc, tracker17 and tracker18. It refused none.

## Changelog

The product path keeps no changelog, and no other product path this run considered keeps one.

- `products/tracker18/CHANGELOG.md`, instance repository: the product path keeps no changelog, so no file was created there. The branch's tree does not hold the file.

## What-left

The file was left as it was, because the change's own product path keeps no changelog. `products/tracker18/docs/what_left.md` is also absent from the branch's tree.

## Evidence

- `git cat-file -e 2026-11-18_write-setup-instructions:products/tracker18/CHANGELOG.md` failed: the path does not exist on the branch.
- `git cat-file -e 2026-11-18_write-setup-instructions:products/tracker18/docs/what_left.md` failed: the path does not exist on the branch.
- `git diff --name-only --no-renames main...2026-11-18_write-setup-instructions` lists eight paths under `products/tracker18/` (the README, the Behave scenarios and steps, and two integration tests) and six under the change folder. None of them is a listed root file.
- The branch tip when the run read it was `72ca5e0374517e11c4016304ae4caa561ab7008b`. The user-facing work is the README setup parts, built at `b1afe0006` (task 1, green) and closed at `72ca5e037`.
