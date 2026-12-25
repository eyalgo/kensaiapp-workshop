# Change Spec — Both panel columns stand straight

**Date:** 2026-12-25
**Category:** feature
**Behaviour:** changing
**Request:** "In a wide window, the project view's left column (what waits on you, running now, and the seeds not yet picked) still turns 5 degrees toward the window's centre. `products/ka-desk/docs/DESIGN.md` version 12 rules that no panel column turns, left or right, at any window width (§ *Elevation & Depth*, the *Panel columns* row; RN-16; and the Don't "Don't turn, tilt or slant a panel column or a reading panel; only the scene behind them turns"). Stand the left column straight, so that every part of both columns, and the trail band, faces straight out of the window." The request goes on, in this folder's `change_request.md`, to list what the developer changes, what QA's step brings into line, what must not change and what is not in this change. Every part of it is carried by the rules below.
**Language resolution:** Rust — step 1, `project.md` `Languages:` — `core/doctrine/engineering/languages/rust/README.md` opened; TypeScript — step 1, `project.md` `Languages:` — `core/doctrine/engineering/languages/typescript/README.md` opened

---

## Change Summary

In a window wide enough for two columns, the left column's three parts are drawn turned 5 degrees toward the window's centre today. The design language, from its version 12, says no panel column turns at any width (DESIGN.md § *Elevation & Depth*, *Panel columns* row; RN-16; § *Do's and Don'ts*). This change stands the left column straight, so that all five parts face straight out of the window. The tests and the scenario that pin the old turn are changed to pin the new rule. Nothing else about the frame moves.

---

## Rules

Terms used below:

- **Wide window:** a window whose project view is 960 CSS pixels wide or wider, where the parts stand in two columns. The two widths every wide-window rule is checked at are **1440 by 900** and **960 by 900** CSS pixels.
- **The left parts:** "What waits on you", "Running now" and "Seeds not yet picked", in the left column. **The right part:** "Where the project stands", in the right column. **The trail band:** "Walked so far". **The five parts:** all of these.
- **Leaning sideways:** the left-or-right part of the direction a part's face points, as drawn on the screen, taken as a fraction of one. 0 means the face points straight out of the window. A part turned 5 degrees leans about 0.087. **Leaning up or down** is the same measure taken vertically.

### How the panel columns stand

- **CP-657:** In a wide window, each of the left parts faces straight out of the window, leaning sideways by less than 0.001, at 1440 by 900 and at 960 by 900. No left part is turned about a vertical axis, toward the centre or away from it (DESIGN.md § *Elevation & Depth*, *Panel columns* row: "No turn, left or right, at any window width"; RN-16).
- **CP-658:** In a wide window, the right part and the trail band still face straight out of the window, each leaning sideways by less than 0.001, at both widths. At both widths, each of the five parts leans up or down by less than 0.02, faces toward the viewer and not away, and draws its text unmirrored, left to right and top to bottom.

### What stays where it is

- **CP-659:** In a wide window, at both widths, the parts keep their places: the left parts stand one above the next in the order "What waits on you", "Running now", "Seeds not yet picked", with their left edges level within 0.5 CSS pixel; the right part stands at the window's right edge; the left column's margin from the window's left edge equals the right part's margin from the window's right edge within 1 CSS pixel; and the gap between the columns, which shows the landscape, is wider than that margin. The trail band lies between the two columns at the bottom, centred in the window within 1 CSS pixel.
- **CP-660:** Below 960 CSS pixels wide, and at 200% text, the five parts stand in one column, in the order "What waits on you", "Running now", "Where the project stands", "Seeds not yet picked", "Walked so far", no part is turned, and the screen does not scroll sideways.
- **CP-661:** The five parts are read and tabbed in the order "What waits on you", "Running now", "Where the project stands", "Seeds not yet picked", "Walked so far", at every window width. The two columns are a placement on the screen, not a second reading or keyboard order.
- **CP-662:** The scene behind the parts still turns toward the pointer, by no more than 7 degrees on either axis, and no part, no header plate and not the trail band moves when the pointer moves (DESIGN.md RN-16: "only the scene behind them turns").

### What the tests and scenarios pin

- **CP-663:** The frame test at `products/ka-desk/web/tests/ui/frame.test.ts` line 199, named today `the_left_column_faces_the_centre_the_right_column_and_the_trail_band_face_straight`, is renamed so that its name says all five parts face straight out. At 1440 by 900 and at 960 by 900 it asserts that each of the five parts leans sideways by less than 0.001, the bound it already uses for the right part. It keeps asserting the margin check (the left column's margin equals the right part's within 1 CSS pixel) and, for each of the five parts, the up-or-down bound of 0.02, the face toward the viewer and the unmirrored text. On the code before this change it fails; after it, it passes.
- **CP-664:** The browser test at `products/ka-desk/web/tests/e2e/look-and-read.spec.ts` line 148, named today `the_parts_stand_in_two_columns_turned_toward_the_centre_with_the_trail_band_below`, is renamed so that its name says the columns stand straight. Its assertion at line 185, that each left part leans sideways by more than 0.02, asserts instead that each leans sideways by less than 0.001. It keeps every other assertion it makes: the left parts left of the window's centre and one above the next, the right part right of the centre and straight, and the trail band centred, below the window's middle, between the columns and straight. On the code before this change it fails; after it, it passes.
- **CP-665:** `products/ka-desk/web/tests/e2e/look-and-read.spec.ts` stays a test file that exists, collects at least one test and passes, and every Behave scenario under `products/ka-desk/.behave/` passes, at the close of this change (NFDR QC-45: "Every named required test file exists, collects at least one test and passes", with the Behave scenarios and that browser check among the checks it names).
- **CP-666:** No comment and no test name in the web surface describes a panel column as turned. This covers the comment above the `.project-view` rule in `products/ka-desk/web/src/style.css` (lines 736–741 today, which says the left column is "turned toward the centre") and the two test names in CP-663 and CP-664. Words about the scene's own turn toward the pointer stay as they are.
- **CP-667:** The Behave scenarios show the new behaviour. After QA's step, a scenario shows that in a wide window, at 1440 by 900 and at 960 by 900, each left part faces straight out of the window, as the right part does. That scenario fails on the code before this change. What the scenario set says today about the right part facing straight, the margins, the trail band and unmirrored text stays covered. No scenario's file name, title, description or step docstring calls the panel columns turned. The scenario wording, the file names and the fate of the step "these parts are turned about a vertical axis to face {side}, toward the window's centre" are QA's to settle.
- **CP-668:** Every edit under `products/ka-desk/.behave/` in this change is QA's, made in QA's `red-behaviour` step: features, steps, descriptions and docstrings alike. The developer adds, changes, renames and removes nothing in that folder, and no design or plan task sends the developer there. A developer who finds a scenario wrong or missing asks QA through the chain's own ask and edits nothing.

---

## Examples

| Scenario | Expected behavior | Rule |
|---|---|---|
| Open a project in a 1440 by 900 window and measure each left part | "What waits on you", "Running now" and "Seeds not yet picked" each lean sideways by less than 0.001 (today about 0.087) | CP-657 |
| Resize the same window to 960 by 900 and measure again | Still two columns; each left part leans sideways by less than 0.001 | CP-657 |
| At 1440 by 900 and 960 by 900, measure the right part and the trail band | Each leans sideways by less than 0.001; each of the five parts leans up or down by less than 0.02, faces the viewer, and its text reads left to right | CP-658 |
| At 1440 by 900, compare the margins | The left column's distance from the left edge equals the right part's distance from the right edge within 1 CSS pixel; the gap between the columns is wider than that; the trail band is centred within 1 CSS pixel at the bottom | CP-659 |
| Open the project 320 CSS pixels wide, then at 200% text in a 1440 by 900 window | One column in the reading order, no part turned, no sideways scroll | CP-660 |
| Press Tab through the project view in a wide window | The parts' controls are reached in the order waits, running, stands, next, walked | CP-661 |
| Move the pointer across a wide window with motion on | The scene turns toward the pointer by at most 7 degrees; no part, header plate or the trail band moves | CP-662 |
| Run the renamed frame test on the code before the change | It fails: "waits at 1440: expected 0.0871557 to be less than 0.001" | CP-663 |
| Run the renamed browser test on the code before the change, then after | Fails before (a left part leans about 0.087); passes after | CP-664 |
| Run the whole suite and every Behave scenario at the close | `look-and-read.spec.ts` collects at least one test; everything passes | CP-665 |
| Read the comment above `.project-view` and the two renamed test names | None calls a panel column turned | CP-666 |
| Run QA's changed scenario on the code before the change, then after | Fails before; passes after; right part, margins, trail band and unmirrored text still checked | CP-667 |
| List the developer's commits on the change branch | None touches a file under `products/ka-desk/.behave/` | CP-668 |

---

## Verified Claims

| Claim | Verified by | What came back |
|---|---|---|
| The rule for the left parts in the wide-window block draws a 5-degree turn | Read `products/ka-desk/web/src/style.css` lines 836–842, inside `@container (min-width: 60rem)` | `.part[data-part="waits"]`, `running`, `next`: `grid-column: 2; transform: perspective(1400px) rotateY(5deg); transform-origin: left center;` |
| The comment above `.project-view` calls the left column turned | Read `products/ka-desk/web/src/style.css` lines 736–741 | "…stand in the left column, turned toward the centre, where the project stands in the right one, facing straight out of the window (RN-16)…" |
| The frame test at line 199 asserts the left column's turn and uses 0.001 for the right part | Read `products/ka-desk/web/tests/ui/frame.test.ts` lines 199–221 | Left parts: sideways `> 0.02`; `stands` and `walked`: `< 0.001`; margins within 1; every part: up-or-down `< 0.02`, toward viewer, across and down positive |
| The browser test at line 148 is named for turned columns and line 185 asserts the turn | Read `products/ka-desk/web/tests/e2e/look-and-read.spec.ts` lines 148–198 | Name `the_parts_stand_in_two_columns_turned_toward_the_centre_with_the_trail_band_below`; line 185 `expect(left.faces).toBeGreaterThan(0.02);` |
| The step "these parts are turned about a vertical axis to face {side}, toward the window's centre" has one caller | Searched `products/ka-desk/.behave/features` for the step's words | Defined at `steps/scene_and_frame_steps.py:797`; used only at line 34 of `ka_desk_stands_the_right_column_straight_and_turns_the_left_toward_the_centre.feature` |
| No other test, scenario or source line pins or describes a turned panel column | Searched `web/src`, `web/tests`, `.behave/features` and `crates` for the turn's words and values | Only the lines above, the two features and two step docstrings the request names, and a fixture station name at `frame.test.ts:251` (sample text, asserts nothing); every other "turned" names the scene's own turn |
| CP-663 fails on the code before the change and CP-657 with CP-663 passes with the whole screen suite | In this worktree at base, edited only the frame test's left-part assertion to `< 0.001` and ran it by name; then also removed the two turn lines from the stylesheet rule and ran `pnpm exec vitest run tests/ui`; both files were then put back from git | Before: 1 failed, "waits at 1440: expected 0.0871557 to be less than 0.001". After: 21 files, 364 tests passed. The browser test and the Behave scenarios were not run on that tree |
| CP-658 (right part and trail band straight, no part mirrored or facing away) holds at base | `pnpm exec vitest run tests/ui/frame.test.ts -t the_left_column_faces_the_centre_the_right_column_and_the_trail_band_face_straight` | `0efbfac2`: passed |
| CP-659 places and margins hold at base | `-t in_a_wide_window_each_part_stands_in_its_column`, `-t the_trail_band_is_centred_at_the_bottom_between_the_columns`, `-t the_columns_stand_at_the_windows_outer_edges_with_the_landscape_between_them`, `-t two_columns_hold_at_960_pixels_wide`, in `tests/ui/frame.test.ts` | `0efbfac2`: all four passed |
| CP-660 one flat column holds at base | `tests/ui/frame.test.ts -t below_960_pixels_and_at_200_percent_text_the_parts_stand_flat_in_one_column` | `0efbfac2`: passed |
| CP-661 the parts come in reading order at base | `tests/ui/project-view.test.ts -t five_parts_are_drawn_in_the_given_order_with_nested_lines` | `0efbfac2`: passed. The tab-order scenario in `ka_desk_stands_the_project_view_in_its_turned_frame.feature` was not run here; CP-665 runs it at the close |
| CP-662 the scene's turn and the still parts hold at base | `tests/ui/motion.test.ts -t the_scene_turns_toward_the_pointer_never_past_seven_degrees_and_back_when_it_leaves` and `-t the_turn_moves_no_part_no_header_and_no_trail_band` | `0efbfac2`: both passed |
| Language rendering | No rule pins output rendering a language-level fact: every measure and order above is chosen by the product's design | none — no rendering row is owed |

---

## Out of Scope

- The blue stones for the finished steps: which steps ka-desk keeps while a project is open and what it may say of them. That is a separate capability with its own cases, and it stays with the station as a change of its own.
- The owner's sign-off on a real Mac. It stays with the station.
- The scene's own turn toward the pointer, its perspective, the tilted water and every motion. They stay as they are (CP-662), and nothing here changes how far or how fast the scene turns.
- Any design token, colour, outline, shadow, column width or gap. DESIGN.md RN-16 says no token changes, and this change makes none.
- Adding anything that asks for a move or sends an answer, any write of a journey file, and any new reading or placeholder for what the server does not give. This change alters only how the left column stands.
- The fixture station name "Station: draw the scene and the turned columns" at `products/ka-desk/web/tests/ui/frame.test.ts:251`. It is sample text in a large-project fixture and asserts nothing about a column.
- The dropped branch `2026-12-25_stand-the-left-column-straight`. Its commit 6a8fa49c mixes the stylesheet with edits under `products/ka-desk/.behave/`, and nothing from it is merged, rebased or cherry-picked here. This change starts from `main`.

---

## Locked Answers (the divergence record — self-review 2026-12-25)

- **Gap 1 — What "faces straight out" means, as a number:** a part leans sideways by less than 0.001, and up or down by less than 0.02 — the bounds the frame test already uses for the right part and for every part. The request asks for "the measure and the bound it already uses for the right column" in the frame test and "straight" in the browser test without a number there; the same 0.001 is used in both, so the two tests and QA's scenario agree on one bound and a part turned even a tenth of a degree fails. (b)
- **Gap 2 — NFDR QC-45 stated as a rule:** CP-665 states that the browser test file keeps existing, collecting at least one test and passing, with every Behave scenario passing, citing QC-45. The request asks for the whole suite and every Behave scenario green at the close but does not name QC-45's demand that the named file exist and collect a test; this change edits that file, so the record's check binds it. (e)
- **Gap 3 — No other existing test named as changing:** with the turn removed and the frame test's assertion changed, the whole screen suite passed (Verified Claims). The browser test and the scenarios the request names are the only others that pin the turn, so no test beyond the request's is named. No (f) entry is owed.
