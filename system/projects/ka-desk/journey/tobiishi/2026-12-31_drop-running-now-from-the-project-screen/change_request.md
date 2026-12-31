# Change request — 2026-12-31_drop-running-now-from-the-project-screen

*The PM-minted intake for one **飛び石 Tobiishi** — the single change the chain carries through the
pipeline. **Opened by hand.** No 宿場 Shukuba station stands behind it: when it was opened, ka-desk had
no picked seed and no open station. It rests on the owner's words quoted below.*

---

**Request:** Remove the *Running now* part from ka-desk's project screen. The change in flight stands beside the open station instead, and its steps show on the stones.

The owner's words, 2026-12-30: "I meant only to drop *Running now*. Once the steps are there, I don't need it." The steps' names are on the stones since `ka-desk · tobiishi · 2026-12-30_write-the-step-name-on-each-stone` sealed. On 2026-12-31 the owner asked why the part is still there.

**The requirements are settled.** Paths are under `products/ka-desk/docs/`: `PRD.md` v11 § Core Features (*The project view*, *What is running shows on the path*); `SRS.md` FR-24 to FR-26, FR-75, FR-76, AC-34; `fdr.md` R-15 to R-17, R-116, R-131, R-133, R-135 to R-137, R-139; `UXD.md` UX-F2, UX-S5, UX-I8, UX-I10, UX-A12; `CONTENT.md` § *A kept step*, RN-17; `DESIGN.md` *The change in flight*, RN-21; `SDD.md` § 6 `look-and-read` *Reached when*, RC-3. This request adds only the exact words and cases they leave to a change. No document changes with it.

What is true today, under `products/ka-desk/`:

- `project_screen` (`crates/ka-desk-core/src/domain/project_screen.rs`) builds five parts. The second, `running_part` (`project_screen/running.rs`), draws the change, its steps, every running walk, and "Nothing is running." when neither reading gives anything.
- *Where the project stands* (`project_screen/stands.rs`) draws the open station, the seed and the finish line, and nothing of the change.
- A stone's one movement is found through the marks on the *Running now* lines (`scene/moves.rs`, `change_line`). So the marks have to move with the change's lines, or the stones stop moving.
- No reading gives the running step's role, the run's start, the change request's path or the whole chain (`<CORE>/mcp/kensai_mcp/entrypoints/kensaiapp/server_read_texts.py`, the texts of `read_change_step` and `read_walk_states`). The change waits on none of them.

**What must be true after:**

1. **The project screen has four parts, in this order:** *What waits on you*, *Where the project stands*, *Seeds not yet picked*, *Walked so far*. No part, heading or empty space is left for *Running now*, and the left column closes up.
2. **The change in flight stands in *Where the project stands***, after the open station's lines and before the seed, set apart by an ink rule as `DESIGN.md` says. It stands there with no station open too, and while the journey reading is not given. It draws on `read_change_step` alone:

   | `read_change_step` | What is drawn at the change's place |
   |---|---|
   | running | "Change in flight: {change key}", or today's words when the key is missing. Under it, the lines of item 3 |
   | nothing-pending, with a change | "Change in flight: {change key}". Under it, "No step is under way." and the lines of item 3 |
   | nothing-pending, with no change | "No change is in flight." Under it, only "How long the run has gone can't be shown yet." |
   | ended, or no state file | "No change is in flight." and nothing under it |
   | unreadable, or not a change walk | today's "The change's state can't be shown from this file:" with the path and "Copy path" |
   | not answered yet · not given · server never reached | today's "Reading the journey" · "Whether a change is in flight can't be shown yet." · the unreachable sentence |

   The old mark, and the lines that say this reading stopped being given or is given again, come along with the words and rules they have today.
3. **Under a change in flight, these lines are drawn, in this order:**
   - "Its change request's path can't be shown yet."
   - "The running step's role can't be shown yet. How long the run has gone can't be shown yet." One line that wraps. With no step under way, only its second sentence.
   - "The rest of the chain can't be shown yet." Once, in place of today's sentence under every step.

   No role is guessed from a step's name, no path is worked out, and no stop control is shown.
4. **The steps are no longer drawn in a panel.** A screen reader still gets every step the stones show, in the stones' order, at the change's place: "Step: {step name}" with the name as the server gives it, the word "done" or "running", and "Identified as {run name}" where the panel names the run today. These lines take no space on screen, no focus and no Tab stop.
5. **A step's change is told by one drawn word beside the change's name**, since the marks on the step lines are no longer drawn. It names each step the newest changing answer turned running or done, in the stones' order: "plan done, build running · just now". A step is named once however many runs it has, and a new run of a step already running reads as that step "running".
   - It ages, stands, rises once, and stays still under pause and reduced motion as today's change marks do. A project's first reading gives none. A later change of step replaces it, and another change in flight takes it away.
   - "done" is said only on the evidence `CONTENT.md` § *A kept step* asks for.
   - A step or run that leaves with no such evidence gives today's "Something shown here before is no longer given · {age}" as the last of the change's lines. A drawn word that calls a step running goes when that step is no longer given.
   - That line and the same line for the journey reading can both stand in the part. Neither replaces the other.
6. **The stones move as today**: in the same view in which the word of item 5, or the mark on the change's name, first shows.
7. **No walk gets a line of its own.** The lines for the walk, the change walk, the owed moves and the product documents go, with their steps and state-file paths, and so does "Nothing is running." FR-76 and DR-4 leave another walk only the header's words. The header and the window's title still follow `read_walk_states`, with the words and marks they have today, whichever walk runs.
8. A change key, step name or run that holds markup shows as plain text and adds no element to the page.

**Proof.** A test for each row of item 2 and each bullet of items 3 and 5, for a step change with motion on and with motion stopped, for a running walk that is not the change's own, and for what a screen reader is given for five audits running at once. The product's existing tests at 1440 by 900, 960 by 900 and 320 CSS pixels wide, and at 200% text, hold with four parts.

**What must not be weakened.** What waits stays first and holds the first focus. The station and the change stay on screen without scrolling at the project sizes the tests use (R-22). A new reading moves no focus. A lost server keeps the last reading, marked old, and turns no step done. The scene, the stones and their names do not change. ka-desk asks for no move and writes no journey file.

**What pins the old state and has to follow.**

- Core, `crates/ka-desk-core/`: `src/domain/project_screen.rs` with `running.rs`, `stands.rs`, `changed.rs`; `reading_view.rs`; `words.rs`; `view/project.rs` (`PartKey::Running`, the line's record); `change_marks.rs` with `snapshot.rs` (`Source`) and `place.rs` (`insert_gone`, and the one removal line kept per part); `scene/moves.rs`; the comment in `project/reading_changes.rs`. The tests beside them, those under `desk/` (`tests/change_marks.rs`, `opening/tests.rs`, `opening/tests/lost_opening.rs`, `following/tests/withdrawal.rs`), `screen/tests.rs`, `view/tests.rs`, and `tests/architecture/core-public-items.txt`.
- App: `crates/ka-desk-app/tests/journey_recovery.rs`.
- Web, `web/`: `src/bridge/port.ts`, `src/view/project-view.ts`, `src/style.css`. In `tests/ui/`: `frame`, `project-view`, `change-marks`, `motion`, `move`, `reflow-and-contrast`, `renderer`, `scene-look`, `text-only` and `support/fixtures.ts`. In `tests/e2e/`: `project.spec.ts`, whose step lines are no longer drawn, and `look-and-read.spec.ts` and `no-network.spec.ts`, which look for "Change in flight".
- QA's, `.behave/features/`: 17 features and their steps name *Running now*, its lines or "Nothing is running". `ka_desk_shows_an_open_projects_journey`, `ka_desk_keeps_finished_steps_as_blue_stones`, `ka_desk_marks_a_step_leaving_running_now` and `ka_desk_says_when_a_running_now_reading_stops_being_given_or_is_given_again` are mostly about it. Every edit there is QA's, and the developer makes none.

**Not in this change:**

- **The header saying both "<n> waiting on you" and "Walk running".** It is its own capability, and nothing can produce it today: no reading gives a waiting item, and the core has no count (`StateKind::WaitingCount`, "nothing produces it today"). Removing the part loses nothing of it.
- **The next move panel** of FR-24. The screen has none today.
- The role, the run's time, the change request's path, the whole chain and "Stop the walk" themselves, which wait on the journey server (`SDD.md` `run-and-stop`).
- The path at the top, the instance screen, and any change to the stones.

Sizing: one capability, items 1 to 8: the owner reads what runs without a part for it. Moving the change, keeping its marks and the screen reader's words, and the tests are obligations of that one capability. Taking the part away without them would lose what the owner sees today. No case known to be red when this change opens is turned green by it, and it leaves no known red.

**Category:** feature
**Behaviour:** changing
**Lane:** medium
**Medium kind:** both
**Classified because:** "drop *Running now*": a part leaves the screen, the change moves into another part, and committed tests and scenarios pin the five parts and their lines.
**Size:** not shown — before a plan there are no task loads to read. The largest piece that must land whole is taking the *Running now* key out of the core's view record, with the page and every test that reads that key. Estimated about 35 to 40 files outside QA's folder and about 25 in it, few of them new. Set beside `2026-12-14_start-keyboard-reading-on-the-leading-line` (97 files, 22 new) and `2026-12-26_keep-finished-steps-as-blue-stones` (47 files, 6 new), it is not clearly bigger, so it stays whole.
**Behaves differently:** the project screen shows four parts instead of five. The change's name stands under the open station. Step lines, walk lines and "Nothing is running." are no longer drawn, and one word beside the change's name says which step changed. The tests that must expect something else are listed under "What pins the old state and has to follow".
**Why this lane:** medium. The result differs, and the settled documents with items 1 to 8 fix every word, place and case a person sees.
**Why not the others:** not full, because no decision about what is delivered is open, no saved data, security or concurrency is touched, the ages and the reading interval keep their rules, and each added piece has one to copy. Not small, because what the page shows changes.

**Evidence for the medium lane.**

- **Edited pieces.** `running_part`'s change lines are drawn by *Where the project stands*, with the results of item 2 (covered by `project_screen/tests/change_lines.rs`, `running_now.rs`, `stands.rs`); its walk lines go. `with_moves` asks the same question, which step's mark is new, of the lines' new place (`scene/moves/tests.rs`); its one caller is `screen/project.rs`. The mark ledger keeps its comparison and ages, and its removal line is kept per reading instead of per part (`change_marks/tests/`); *Walked so far*, with one reading, is unchanged. `project_screen` has one caller, the same `screen/project.rs`.
- **Unchanged users of the same readings.** `scene_of` reads `change_status` and the kept steps as today. The header and title read `header_walks`, which this change does not touch.
- **Added pieces.** The word that names the changed steps copies the header's own mark: words with an age, from the same ledger, drawn by `createChangeMark` (`change_marks/header.rs`, `web/src/view/change-mark.ts`, tested in `header_and_ends.rs`). The lines only a screen reader gets copy the `.announcer` rule in `web/src/style.css`, which hides text from sight and not from a screen reader, but they are ordinary lines and not a live region (UX-A9). Both sit in the layers of the pieces they copy, and nothing needs registering beyond the public-items list. How the view record marks a line as not drawn is the developer's choice.
