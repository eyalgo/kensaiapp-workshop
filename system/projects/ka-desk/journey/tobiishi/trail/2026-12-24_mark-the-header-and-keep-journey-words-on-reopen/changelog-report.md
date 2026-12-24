# Changelog report — 2026-12-24_mark-the-header-and-keep-journey-words-on-reopen

## Change

- Change key: `2026-12-24_mark-the-header-and-keep-journey-words-on-reopen`
- Project: `ka-desk`
- The change's own product path: `products/ka-desk`, in the instance repository.
- Considered changelogs:
  - `products/ka-desk/CHANGELOG.md`, in the instance repository. It is considered because it is the own product path's, and because every product file the branch changes lies under `products/ka-desk`.
- The branch's other changed paths are its change folder's records under `system/projects/ka-desk/journey/tobiishi/`. They lie under no product path and are no listed root file, so no changelog carries them.
- No project card was refused by the path tool. `swe-benchmark-poc`, `tracker17` and `tracker18` each resolved to their own product path, and the branch changes no path under any of them.

## Changelog

The product path keeps no changelog, and no other product path this run considered keeps one.

- `products/ka-desk/CHANGELOG.md`, in the instance repository: the product path `products/ka-desk` keeps no changelog. The branch's tree at `449c0f428` holds no such file, so no file was created there and no entry was written.

## What-left

The file `products/ka-desk/docs/what_left.md` was left as it was, because the change's own product path keeps no changelog. The branch's tree holds no such file either.

## Evidence

- `git cat-file -e` for `products/ka-desk/CHANGELOG.md` on branch `2026-12-24_mark-the-header-and-keep-journey-words-on-reopen` at `449c0f428` failed: the path does not exist in the branch's tree.
- `git cat-file -e` for `products/ka-desk/docs/what_left.md` at the same commit failed the same way.
- `git diff --name-only --no-renames main...2026-12-24_mark-the-header-and-keep-journey-words-on-reopen` lists only paths under `products/ka-desk/` and the change folder. No root file listed in the structure map's § 3, *The changelog*, is among them.
- The branch's tip when the run read it was `449c0f428`, the implementation's closing commit.
