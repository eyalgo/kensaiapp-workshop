# 根回し Nemawashi seed — open one project in ka-desk and see it live in the approved look

## What it is

ka-desk today is a skeleton and shows nothing of a journey. After this seed, the owner adds an instance through the folder chooser, names one project, and sees that project's journey drawn live in the approved look, with no control that asks for a move. What is shown comes only from the three readings the journey server gives today: `read_journey`, `read_change_step` and `read_walk_states`. What the server cannot give (what waits on the owner, the finish line, the seeds not yet picked) is shown as unable to be shown yet, never as empty.

Serves the Way `show-it-real`: the window shows a real project's journey as it is on disk, and says plainly what it cannot show. It also serves `design-to-the-edge` through the scene, its depth and its stoppable motion. Rests on SDD §§ 2–4 and no earlier slice. Moves toward the PRD bars Live, Finds KensaiApp by itself, Says what is missing, Motion can be stopped and Shows the design (`system/projects/ka-desk/finish_line.md`; `products/ka-desk/docs/PRD.md` § Success Metrics).

The owner ordered this slice first on 2026-12-08, because the slice before it (`pick-and-see`) cannot start against today's server. This slice needs no server contract beyond the three readings.

## Source

Cut from `products/ka-desk/docs/SDD.md` § 6 S-1, slug `look-and-read` ("the owner can open one named project of one instance and see its journey live in the approved look, with nothing on the screen that asks for a move"), its § 7 edges, RC-2 and RN-15, RN-16, RN-18, RN-20. Carry S-1's complete *Reached when*, including its machine bar, and §§ 2–4. Behaviour from `products/ka-desk/docs/fdr.md` and `products/ka-desk/docs/nfdr.md` § 9 (test strategy) and § 10 (verification map) binds it as SDD § 6 *Traces to* lists.

Measured 2026-12-08 at `9d39ceb2`: `find products/ka-desk/crates products/ka-desk/web/src -type f` returns an error module in the core, a `main.rs` of 5 lines, and `main.ts`, `app-error.ts` and `logger.ts` in the web package. No `web/tests/e2e/` spec exists. `ls .github` fails, so no CI workflow exists yet. The server offers `read_journey`, `read_change_step` and `read_walk_states` and no project-listing tool (`grep -nE 'def (read_|list_)' mcp/kensai_mcp/entrypoints/kensaiapp/server.py` in the shared core). The product's skeleton exists, so this seed builds on it and does not make one.

## Stations — dynamic checklist

**Route:** cut 2026-12-08 — bad1aa2a2ac83465

- [ ] `look-and-read` — all of SDD § 6 S-1, delivered and its *Reached when* met whole: add an instance through the folder chooser, find its core as host or satellite or let the owner choose, the missing-tools screen, open a project by typed name on `read_journey` alone with a refusal shown in the server's words (name kept, instance not marked missing, "Remove from the list" asking first), one setting persisting and a damaged one set aside with the screen saying where; the project view's parts from the three readings only (running now, where it stands, finish-line and seeds-not-picked saying they cannot be shown yet, trail counts, "Nothing waits on you that ka-desk can show", a copy control on each path, no move or answer control); a change on disk within 2 seconds at tracker18's size and with 79 trail stations, a lost server leaving readings marked old, the window responsive and the reading returning on its own; the scene with depth, pause and macOS reduced motion each stopping all motion with every state's word kept, visible focus, narrow and 200% reflow, offline fallback typefaces; the machine bar (`cargo test -p ka-desk-core`, `cargo test -p ka-desk-app`, `--test architecture`, clippy `-D warnings`, `vitest run`, `playwright test tests/e2e/look-and-read.spec.ts` existing and collecting); and a development build on a real Mac opening one of the owner's real projects through the real server, the owner seeing the scene, the parts and a live change and stopping the motion (the owner's sign-off is theirs, no test stands in).

Divergence from the proposal: the four proposed stations (`first-use-and-the-named-project`, `the-project-read-live`, `the-scene-and-stoppable-motion`, `seen-on-the-owners-mac`) are merged into one, because on a product with an SDD a station takes a whole slice and each proposed one delivered only part of S-1 (the cut needs a split item raised on the SDD's companion, which is not raised); the work stays whole and the station takes several change units, ordered by the PM at `tobiishi-open`.

## Relation to existing work

`ka-desk · nemawashi · 2026-12-08_pick-a-seed-and-see-the-result` and `ka-desk · nemawashi · 2026-11-25_install-ka-desk-from-a-disk-image` both rest on this seed's app, and `install-and-use` is the owner's second delivery. Each depends on this seed's working app and live reading, so neither can be walked before it. This seed depends on neither.

## Out (later / elsewhere)

Any control that asks for a move or sends an answer (`pick-and-see`, `run-and-stop`, `answer-and-follow`, `advance-journey`). The full lists of seeds and trail entries with their find field (`find-and-copy`). A project list from the server, several instances and switching, while "Remove from the list" for the one listed instance stays here (`switch-and-continue`). The installer and CI (`install-and-use`). ka-desk never works the project list out from folders.
