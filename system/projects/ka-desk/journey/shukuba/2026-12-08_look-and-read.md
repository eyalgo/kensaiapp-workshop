# 宿場 Shukuba — the owner opens one named project and sees it live in the approved look

*Item 1 on the active 根回し Nemawashi `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`. Slug: `look-and-read`.*

## What it is

All of SDD § 6 S-1 (`products/ka-desk/docs/SDD.md`), built on the existing skeleton. The owner adds an instance through the folder chooser, names one project in the "Project name" field, and sees that project's journey drawn live in the approved look: scene with depth, panels and trail band. Everything shown comes from the three server readings `read_journey`, `read_change_step` and `read_walk_states`. What the server cannot give is shown as unable to be shown yet, never as empty. No control asks for a move or sends an answer.

It is one station, not four, because on a product with an SDD a station takes a whole slice and each smaller cut delivered only part of S-1. It takes several change units; their number and order is the PM's at `tobiishi-open`.

*Refine 2026-12-09, after the second unit: the station also carries two defects that unit left in what it built, for a later unit here to fix. (1) "Where the project stands" keeps drawing the open stations and the seed from the held journey reading after the server stops offering `read_journey`, unmarked (`products/ka-desk/crates/ka-desk-core/src/domain/project_screen/stands.rs` lines 11–16). Guardrail 3 forbids that, and the line saying they cannot be shown yet is the content seat's to write. (2) "Run: {run name}" (`products/ka-desk/crates/ka-desk-core/src/domain/words.rs` line 208) uses "run", which `products/ka-desk/docs/CONTENT.md` line 99 rejects for a change's work. Item 5's "its place in the chain" waits on an item raised on the SDD's companion, because none of the three readings gives a chain or a position. The bar is unchanged.*

*Refine 2026-12-10, after the third unit: the two defects in the note above are fixed. *Where the project stands* draws the open stations and the seed only while `read_journey` is offered and answered, and otherwise says they cannot be shown yet (`products/ka-desk/crates/ka-desk-core/src/domain/project_screen/stands.rs` lines 16–26), and the step line reads "Identified as {run name}" (`products/ka-desk/crates/ka-desk-core/src/domain/words.rs` line 212). Item 5's place in the chain is settled: SDD v9 asks only that it says it cannot be shown yet, and item 5 now says so. The station also carries one wording issue the third unit left, for the content seat in a later unit here: "Open stations and picked seed shown again · {age}" (`words.rs` line 249) is drawn in the same part as "No station is open." and "No seed is picked." (`stands.rs` lines 19–20 and 27), so it reads as saying a seed is picked when none is.*

*Refine 2026-12-10, after the fourth unit: the scene stands still and the two columns are turned; motion, pause and reduced motion, and focus starting on the leading line are still this station's own work (items 5, 7 and 8). The station also carries two pieces of work no unit has taken. (1) `ka-desk-core`'s required architecture test (`products/ka-desk/docs/nfdr.md` QC-47: no import cycle among its modules and the list of its public items) has been handed on by two units in a row, because the card's `Setup command:` and `Dependencies command:` do not install `cargo-modules` (RN-31). `crates/ka-desk-core/tests/` does not exist, and the three cycles RN-31 names still stand (`products/ka-desk/crates/ka-desk-core/src/domain/project_screen.rs` lines 9–11 against `project_screen/running.rs` line 5, `stands.rs` line 6 and `changed.rs` line 6). Once the card installs the tool, the next unit here that touches the core adds the test and breaks the three cycles. (2) The unit that brings motion also draws the clouds `products/ka-desk/docs/DESIGN.md` gives the sky (line 517), which this unit's closed set of scene objects left out. The bar is unchanged.*

*Refine 2026-12-10, after the fifth unit: the scene moves and the "Pause motion" control and macOS reduced motion stop it (`products/ka-desk/web/src/motion/`), and the clouds are drawn (`products/ka-desk/web/src/view/scene.ts`), so the note above's motion, pause, reduced motion and clouds are done. Focus starting on the leading line, the reflow and offline typefaces (item 8), the timing proof, the "shown again" wording, QC-36's warn lines, the core's QC-47 test (still waiting on the card's `cargo-modules`; `crates/ka-desk-core/tests/` does not exist) and the sign-off remain. The station also carries three pieces of work the fifth unit left, for a later unit here. (1) A change of state the view gives no change line for (a step appearing in *Running now*, a station opening, the header's words changing) is redrawn with no word and no movement: the core gives a change line only when the journey reading is withdrawn or returns (`products/ka-desk/crates/ka-desk-core/src/domain/project_screen/changed.rs` lines 27–31), against FDR R-57 and R-61 and UXD UX-I8, which S-1 traces; the words are the content seat's. (2) `products/ka-desk/web/src/motion/index.ts` line 33 assembles the controller in an `index.ts`, which the TypeScript packet's layout rule forbids ("`index.ts` holds re-exports and nothing else"); the assembly moves to a module of its own. (3) Two motion rules no test would miss: pausing after the pointer turn has finished (`products/ka-desk/web/src/motion/effects.ts` line 29) and forgetting a removed scene's marks (`products/ka-desk/web/src/motion/ambient.ts` lines 79–92) each stayed green with the rule removed. The bar is unchanged.*

## Reached when

The bar is S-1's *Reached when* in `products/ka-desk/docs/SDD.md` § 6, read whole. Where this list and the SDD differ, the SDD's words govern. Every item below holds, and a fresh session checks each against the code, the tests or the owner's sign-off line.

**Behaviour (checked by the named tests and by reading the app's screens):**

1. First use: an instance is added through the folder chooser and joins the list before any reading. Its core is found as host or satellite, or the owner chooses one. A missing tool shows the missing-tools screen.
2. A labelled "Project name" field sits beside the line saying projects cannot be listed yet. It opens with "Open the project" or Enter, is offered only once the field holds text, and is withdrawn with the reason while the server cannot be reached (text kept). Focus is in the field when no project is open, and Escape closes the list.
3. The project opens on `read_journey` alone. A refusal is shown under the instance in the server's words, with the typed name kept, focus in the field, the instance not marked missing and not read as "has no journey yet". An answer from `read_change_step` or `read_walk_states` alone opens nothing and is not shown as the project's state while `read_journey` is refused.
4. "Remove from the list" asks first and touches no folder. No list is ever worked out from folders.
5. The project view shows: what is running now, naming the step with no role, its place in the chain saying it cannot be shown yet; where it stands (open station, the seed and its stations); the finish line and the seeds not picked each saying they cannot be shown yet; the trail band showing the station trail count from `read_journey` and saying, for each kind the readings do not give, that it cannot be shown yet; "Nothing waits on you that ka-desk can show" above one line for each kind the server cannot give. Header and window title read "Walk running" or "State cannot be shown yet", never "Resting". Each shown path has a copy control. No move control and no answer field is shown.
6. A change on disk appears within 2 seconds, with no reload and no focus moved. A lost server leaves every reading marked old, the window responsive, and the reading returns on its own.
7. Pause and macOS reduced motion each stop all motion, with every state's word kept.
8. Visible focus starts on the leading line; the layout reflows in a narrow window and at 200% text; offline, fallback typefaces draw every part.
9. On reopening, ka-desk returns to the same project from its one setting. When the server refuses that project, the project list is the body, with the refusal under its instance and the field empty. A damaged setting is set aside and the screen says where.
10. SDD § 4 conditions on this surface: failure and request records go to the OS log with readable fields; the only network use is the font service; no listening socket in a production build.

**Machine bar** (run from `products/ka-desk`; each exits zero):

- `cargo test -p ka-desk-core`
- `cargo test -p ka-desk-app`
- `cargo test -p ka-desk-app --test architecture`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `pnpm --dir web exec vitest run`
- `pnpm --dir web exec playwright test tests/e2e/look-and-read.spec.ts`, where `web/tests/e2e/look-and-read.spec.ts` exists (absent today) and collects at least one test.

**Timing proof:** committed scripted servers answer the three readings at tracker18's size and with 79 trail stations, and the committed timing test shows a changed answer on screen within 2 seconds at both sizes.

**Owner's sign-off (no test stands in):** a development build on a real Mac opens one of the owner's real projects through the real server of that instance's core. The owner sees the scene, the parts and a live change (a real journey file changing, shown within 2 seconds), and stops the motion. The sign-off is a dated line under `## Sign-off` in this file, written by the PM at the owner's word. The station is not reached while that line is absent.

## Guardrail

- Nothing on the screen asks for a move or sends an answer, and the app writes no journey file.
- No project list is worked out from folders, and no state is judged from a folder's files.
- What the server does not give is never shown as empty or as a guess.
- The Behave layer is in: the project card's call is `behave` (`products/ka-desk/docs/nfdr.md` RN-5), and each change's close runs every committed Behave scenario through the test build. *(Refine 2026-12-09: the earlier line said the card had not made the call; the card made it on 2026-12-08.)*
- **Not here:** `ka-desk · nemawashi · 2026-12-08_pick-a-seed-and-see-the-result` (any move or pick control), `ka-desk · nemawashi · 2026-11-25_install-ka-desk-from-a-disk-image` (the installer and CI), and the later slices `run-and-stop`, `answer-and-follow`, `advance-journey`, `find-and-copy` (full lists and the find field) and `switch-and-continue` (server-listed projects and several instances), each as SDD § 6 names them.

## Sign-off

*None yet.*
