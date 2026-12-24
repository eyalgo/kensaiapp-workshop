# Change request — 2026-12-24_move-the-motion-assembly-and-prove-its-two-rules

*The PM-minted intake for one **飛び石 Tobiishi** — the single change the chain
(`core/launchers/change/launcher.sh <project>` → `core/tools/chain_development.py`) carries
through the pipeline. Opened by `tobiishi-open` from the open station `ka-desk · shukuba ·
2026-12-08_look-and-read` (item 1 on the active seed `ka-desk · nemawashi ·
2026-12-08_open-a-project-and-see-it-live`).*

---

**Request:** Two pieces of the station's motion work that every refine since the fifth unit has
carried forward, done together because both serve the same capability: the motion that the pause
control and macOS reduced motion must stop (station item 7, NFDR QC-13).

1. **Move the motion controller out of `products/ka-desk/web/src/motion/index.ts`.** That file holds
   the whole `createMotion` function (it builds the state, the effects, the ambient motions, the turn,
   the entrance, the rise and the move, and wires the stop and the restart), and the TypeScript layout
   rule says an `index.ts` holds re-exports and nothing else
   (`<CORE>/doctrine/engineering/languages/typescript/layout.md`, the `index.ts` rule). Move
   `createMotion`, the `Motion` and `MotionPage` types and their doc comments, unchanged, into a new
   module `products/ka-desk/web/src/motion/controller.ts`. `index.ts` then only re-exports
   `createMotion`, `Motion`, `MotionPage` and `MotionState`, so every importer keeps its import as it
   is (`web/src/main.ts` imports `./motion`; five view modules import types from `../motion/index`).
   No line of behaviour changes.
2. **Add the two motion-rule tests that would fail if their rule were removed.** The fifth unit's
   audit showed both rules stayed green with the rule taken out. Add them to
   `products/ka-desk/web/tests/ui/motion.test.ts`, beside the existing `stopping` and `recurring
   motions` cases:
   - **A finished animation that fills forwards is still stopped.** `createEffects` keeps an animation
     started with `fill: "forwards"` after it finishes, because it still holds its element where it
     ended (`products/ka-desk/web/src/motion/effects.ts` lines 28–31). The test runs the pointer turn
     to its end, then turns motion off (pause, and separately reduced motion), and asserts the turned
     element is back where reduced motion draws it and no animation is held for it. It must fail when
     the `fill !== "forwards"` guard is removed, so that a finished turn is forgotten on `finish`.
   - **A removed scene's recurring motions are cancelled.** `createAmbient`'s `forgetRemoved`
     (`products/ka-desk/web/src/motion/ambient.ts` lines 82–92) cancels the endless animation of
     every marked element that left the page when a new scene is attached. The test attaches a scene,
     replaces it with a new one, and asserts the old scene's marked elements have no running
     animation and `document.getAnimations()` holds only the new scene's. It must fail when
     `forgetRemoved`'s cancel loop is removed.

   For each test, the developer removes its rule on the branch, sees the test fail, restores the rule,
   and records that in the closing commit.

What must not be weakened: every existing motion test stays green; pause and reduced motion still
stop all motion with every word kept (station item 7); nothing on the screen asks for a move or sends
an answer; QC-9 (`web/src/motion/` imports nothing of the product but `web/src/logger.ts`) and QC-13
(`animate(` only in `web/src/motion/` and `web/src/logger.ts`) still hold, checked by
`pnpm --dir web exec vitest run tests/architecture`. The web package's cycle check (QC-47) stays
clean with the new module.

Out of this change, and still the station's own: item 8's reflow and offline typefaces, the
rule-discrimination evidence for the core's ledger and line-rise rules (they serve the live change
marks, a different capability), QC-36's warn lines, the owner's remarks on the panels, and the
owner's real-Mac sign-off.

**Category:** refactor
**Behaviour:** preserving
**Lane:** small
**Classified because:** the station's note after the fifth unit names both as work with no behaviour of its own — "the assembly moves to a module of its own" and "two motion rules no test would miss" — so the change moves code unchanged and adds tests only. No public name moves (the `index.ts` re-exports keep every importer's path), and no check gains a rule. Small: the work is a move that keeps behaviour plus tests only (clause 1); the request names the new module, what it holds, and what each test asserts and must fail on (clause 2); each premise was read on `main` at open (`index.ts` holds `createMotion`, `effects.ts` lines 28–31, `ambient.ts` lines 82–92; clause 3); the new file is one a mechanical move needs (clause 4); no saved data, security or timing code changes, since the timing code is only read by the new tests (clause 5); and QC-9, QC-13 and QC-47 are the product entries governing these places, all carried above (clause 6).
**Size:** fits — the largest piece that must land whole is the whole change: one new module, a re-export-only `index.ts` and two cases in `tests/ui/motion.test.ts`, three files, plainly no larger than one task of the smallest sealed ka-desk change (`2026-12-09_keep-the-project-view-truthful`, 18 files).

**Sealed:** 2026-12-24 — accepted; merged to `main` via `--no-ff`.
