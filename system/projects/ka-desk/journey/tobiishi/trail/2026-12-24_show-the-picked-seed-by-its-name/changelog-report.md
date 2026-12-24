# Changelog report — 2026-12-24_show-the-picked-seed-by-its-name

## Change

- Change key: `2026-12-24_show-the-picked-seed-by-its-name`. Project: ka-desk. The change's own product path: `products/ka-desk`, in the instance repository.
- Considered changelog: `products/ka-desk/CHANGELOG.md`, in the instance repository. It is the own product path's, and the branch's two product paths changed lie under it (`crates/ka-desk-core/src/domain/project_screen/stands.rs` and its test file `tests/stands.rs`).
- The branch also changes two files in the change folder under `system/projects/ka-desk/journey/tobiishi/`. They lie under no product path and are not root files listed in the structure map, so no changelog logs them.
- The product paths of the other projects (`products/swe-benchmark-poc`, `products/tracker17`, `products/tracker18`) were resolved, and the branch changes no path under any of them. The path tool refused no project card.

## Changelog

The product path keeps no changelog, and no other product path this run considered keeps one.

- `products/ka-desk/CHANGELOG.md`, in the instance repository: the branch's tree holds no such file (`git cat-file -e` on the branch failed), so its product path keeps no changelog, and no file was created there.

## What-left

The file was left as it was because the change's own product path keeps no changelog. The branch's tree holds no `products/ka-desk/docs/what_left.md` either.

## Evidence

- `d5359b1e` names the picked seed from its path: `seed_line` in `stands.rs` now fills "Picked seed: {name}" with `seed_name(path)`, which gives the folder's name for a seed held as `<folder>/seed.md` and drops the `.md` ending otherwise, in place of the path's last part. This is the change a user would have read about, had the product path kept a changelog.
- `3f10ed7f`, `de8a2c74` and `271f5154` close the implementation and record the gate inputs and the review. They change no product file.
