# Changelog report — 2026-12-10_set-the-scene-moving-and-let-it-stop

## Change

- Change key: `2026-12-10_set-the-scene-moving-and-let-it-stop`
- Project: ka-desk
- The change's own product path: `products/ka-desk`, in the instance repository.
- Considered changelog: `products/ka-desk/CHANGELOG.md`, in the instance repository. It is considered
  because it is the own product path's, and every product path the branch changes lies under it.
- The other product paths, each in the instance repository: `products/swe-benchmark-poc`,
  `products/tracker17` and `products/tracker18`. The branch changes no path under any of them. The
  branch's other changed paths sit in the change folder under `system/projects/ka-desk/journey/`, which
  is under no product path and is not a listed root file, so they are logged in no changelog.
- The path tool refused no project card.

## Changelog

The product path keeps no changelog, and no other product path this run considered keeps one.

- `products/ka-desk/CHANGELOG.md`, in the instance repository: the product path keeps no changelog,
  so no file was created there.

## What-left

The file was left as it was, because the change's own product path keeps no changelog. The branch's
tree holds no `products/ka-desk/docs/what_left.md` either.

## Evidence

- The branch's tree at `b8549d4a343ff150a026a275a4ac1eaf2dd4c2b0` holds neither
  `products/ka-desk/CHANGELOG.md` nor `products/ka-desk/docs/what_left.md` (`git cat-file -e` on each
  failed).
- The branch's changed paths against `main` (`git diff --name-only --no-renames main...<key>`) all lie
  under `products/ka-desk/` or the change folder.
- No product edit was made, so no source commit justifies one.
