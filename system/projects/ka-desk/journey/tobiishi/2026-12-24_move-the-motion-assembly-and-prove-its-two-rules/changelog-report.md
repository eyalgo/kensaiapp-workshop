# Changelog report — 2026-12-24_move-the-motion-assembly-and-prove-its-two-rules

## Change

- Change key: `2026-12-24_move-the-motion-assembly-and-prove-its-two-rules`
- Project: ka-desk
- The change's own product path: `products/ka-desk`, in the instance repository.
- Considered changelog: `products/ka-desk/CHANGELOG.md`, in the instance repository. It is considered because it is the own product path's, and because three changed paths lie under that product path (`products/ka-desk/web/src/motion/controller.ts`, `products/ka-desk/web/src/motion/index.ts`, `products/ka-desk/web/tests/ui/motion.test.ts`).
- The other two changed paths sit under `system/projects/ka-desk/journey/`, under no product path, and neither is a root file that § *The changelog* lists. No root file changed, so `core/tools/CHANGELOG.md` is not considered.
- The path tool refused no project card. It resolved swe-benchmark-poc, tracker17 and tracker18 to `products/swe-benchmark-poc`, `products/tracker17` and `products/tracker18`, and the branch changes no path under them.

## Changelog

The product path keeps no changelog, and no other product path this run considered keeps one.

- `products/ka-desk/CHANGELOG.md`, in the instance repository: the product path keeps no changelog, because the branch's tree holds no `products/ka-desk/CHANGELOG.md`, so no file was created there.

## What-left

The file was left as it was, because the change's own product path keeps no changelog. The branch's tree holds no `products/ka-desk/docs/what_left.md` either.

## Evidence

- `git cat-file -e 2026-12-24_move-the-motion-assembly-and-prove-its-two-rules:products/ka-desk/CHANGELOG.md` failed: the path does not exist on the branch.
- `git show 2026-12-24_move-the-motion-assembly-and-prove-its-two-rules:products/ka-desk/docs/what_left.md` failed: the path does not exist on the branch.
- `git diff --name-only --no-renames main...2026-12-24_move-the-motion-assembly-and-prove-its-two-rules` lists the five changed paths named above.
- The branch's commits against `main`, read at tip `c631ac213`: `0d813f12d`, `be0a38c9a`, `1116d6554`, `bd45ebaf5`, `c631ac213`. The run made no product edit, so no commit is cited for one.
