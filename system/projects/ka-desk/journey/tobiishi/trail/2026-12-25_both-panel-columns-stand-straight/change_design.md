# Change Design — Both panel columns stand straight

**Date:** 2026-12-26
**Category:** feature
**Behaviour:** changing
**Publishes text:** no
<!-- Decided by the CP-438 test: does this change put text in front of a person to read? `yes` names each place, as the person knows it. Otherwise write `no`. The chain reads the first word, which must be exactly `yes` or `no`. -->
**Needs a plan:** no — the design names the one stylesheet rule, the one comment and the two test cases, all in one part, with nothing to order between parts or layers.
<!-- Decided by the owner's test of 2026-11-21: `yes` when the build has to be ordered across several parts or layers, `no` when this design already says plainly what to build. The reason after the dash is one sentence, on both words. The chain reads the first word, which must be exactly `yes` or `no`: `yes` runs the plan step, and `no` passes it, so the developer builds from this design. -->
**Language resolution:** Rust — step 1, `project.md` `Languages:` — `core/doctrine/engineering/languages/rust/README.md` opened (no Rust file touched); TypeScript — step 1, `project.md` `Languages:` — `core/doctrine/engineering/languages/typescript/README.md` opened
**Cites:**
- design § 1. Change Summary
- design § 2. Blast Radius
- design § 4. Code Strategy
- design § 5. Test Additions
- design § Records this change makes false
- design § Architect Review Notes
- spec CP-657
- spec CP-658
- spec CP-659
- spec CP-660
- spec CP-663
- spec CP-664
- spec CP-666
- spec CP-668
- spec CP-671

---

## 1. Change Summary

In a wide window the three left parts ("What waits on you", "Running now", "Seeds not yet picked") are drawn turned 5 degrees about a vertical axis by one rule in the web surface's stylesheet. This change removes that turn, so all five parts face straight out of the window at every width (spec CP-657, CP-658). The parts keep their grid places, so the columns, margins, trail band, reading order and the one-column layout below 960 pixels are unchanged (CP-659 to CP-661). The scene's own turn toward the pointer is drawn elsewhere, by `web/src/motion/`, and is not touched (CP-662, CP-669). The comment above `.project-view` that calls the left column turned is reworded (CP-666). The frame test and the browser test that pin the old turn are changed to pin the straight column and renamed (CP-663, CP-664). One part changes: `view-renderer`, in `web`. The Behave scenarios are QA's and already carry the new behaviour on this branch (red commit `19d270f6`). The developer touches nothing under `products/ka-desk/.behave/` (CP-668).

---

## 2. Blast Radius

Placement by `docs/SDD.md` § 3: the change adds no logic. It removes one static style declaration from `view-renderer`, the part that owns the web surface's layers and drawing (`Lives in: web`). The stylesheet `web/src/style.css` is that part's, loaded by `web/index.html`. No TypeScript module imports it in production, so no import edge in `docs/nfdr.md` § 1.2 changes.

| Module | Status | What changes |
|---|---|---|
| `web` — `view-renderer` (`web/src/style.css`) | Modified | In the `@container (min-width: 60rem)` block, the rule for `.part[data-part="waits"]`, `running` and `next` loses its `transform` and `transform-origin` declarations, and keeps `grid-column: 2`. The comment above `.project-view` stops calling the left column turned. |
| `web` — tests of `view-renderer` (`web/tests/ui/frame.test.ts`, `web/tests/e2e/look-and-read.spec.ts`) | Modified | One frame test case and one browser test re-pinned to the straight column and renamed (§ 5). |
| `web/src/view/` (TypeScript) | Unchanged | — |
| `web/src/motion/` | Unchanged | — (the scene's pointer turn, `motion/turn.ts`, is not the panel columns' turn) |
| `web/src/bridge/`, `web/src/main.ts`, `web/src/logger.ts`, `web/src/app-error.ts`, `web/src/font-stylesheet.ts` | Unchanged | — |
| `crates/ka-desk-core` (`domain`, `ports`) | Unchanged | — |
| `crates/ka-desk-app` (`adapters`, `entrypoints`, `main.rs`) | Unchanged | — |
| `products/ka-desk/.behave/` | Unchanged by the developer | QA's red commit `19d270f6` already changed it. No developer commit touches it (CP-668). |

No transitive blast radius: no public interface changes, and no module imports the stylesheet. No unit of two or more modules is created, and the one unit touched, `web`, already has its architecture test (`web/tests/architecture`, NFDR QC-8, QC-9), so no architecture test is owed.

**Files inside each part**

| Part | File | Job (one sentence, no "and") | Budget |
|---|---|---|---|
| `view-renderer` | `web/src/style.css` | Draws the surface's look from the classes and data attributes the renderer writes. | None — CSS is no registered language. 1014 lines at base, ends no longer. |
| `view-renderer` | `web/tests/ui/frame.test.ts` | Checks how the project view's parts stand in the window at each width. | 800 (TypeScript test file). 407 at base, ends within a few lines of that. |
| `view-renderer` | `web/tests/e2e/look-and-read.spec.ts` | Checks the approved look through the real app at the golden path. | 800 (TypeScript test file). 448 at base, ends at about the same count. |

---

## 4. Code Strategy

One module, one delta, no sub-jobs (§ 3 omitted). The three files have no ordering edge between them beyond red then green: the two test edits fail on the base, and the stylesheet edit turns them green.

| Sub-job / change | Hint |
|---|---|
| `web/src/style.css` — the left parts' wide-window rule | Delete the two declarations. Do not replace them with a zero turn or with `transform: none`: the base `.part` rule sets no transform, so with the lines gone each left part's computed transform reads `none`, as it already does in the one-column layout (see `## Architect Review Notes`). |
| `web/src/style.css` — the comment above `.project-view` | None. Reword only the clause about the left column, so that both columns face straight out of the window (RN-16). Keep the rest of the comment, including the reading-order sentence and CP-81. |
| `web/tests/ui/frame.test.ts` — the case at line 199 | Rename it `all_five_parts_face_straight_out_and_the_margins_match_at_1440_and_960`. At each width, assert `Math.abs(facing(...).x) < 0.001` for every part in `PARTS`, in place of the `> 0.02` loop over `LEFT` and the two single checks for `stands` and `walked`. Tighten `Math.abs(face.y)` from `< 0.02` to `< 0.001`. Keep the margin check, `face.z > 0`, `face.across > 0` and `face.down > 0` as they are. `LEFT` stays in use elsewhere in the file. |
| `web/tests/e2e/look-and-read.spec.ts` — the test at line 148 | Rename it `the_parts_stand_in_two_straight_columns_with_the_trail_band_below`. At line 185, assert `Math.abs(left.faces) < 0.001` in place of `left.faces > 0.02`. Keep every other assertion in the test. |

---

## 5. Test Additions

| Sub-job | Test file | Layer | Fakes handed in | What to add / modify |
|---|---|---|---|---|
| `view-renderer` | `web/tests/ui/frame.test.ts` | 4 — UI | the mock bridge and the fixture view, handed to the renderer by `mountRenderer` | Modify and rename the case at line 199 as § 4 says. On the base it fails with "waits at 1440: expected 0.0871557 to be less than 0.001", and after the change it passes (CP-657, CP-658, CP-663). |
| `view-renderer` | `web/tests/e2e/look-and-read.spec.ts` | 5 — End-to-End | none — the real app, through the suite's `desk` fixture | Modify and rename the test at line 148 as § 4 says. It fails on the base, where a left part leans about 0.087, and passes after (CP-657, CP-664, CP-665). |

**What this change stops proving.** Two assertions are retired, and in both the clause is gone, not moved: the left column's turn (`> 0.02` in the frame test, `> 0.02` in the browser test) is the behaviour DESIGN.md version 12 removed, and the `< 0.001` assertions above prove its opposite. The frame test's up-or-down bound of `< 0.02` is not retired but tightened to `< 0.001`, so everything it proved stays proved.

**Every spec Example and rule, mapped:**

- CP-657 (both Examples rows) → the frame row and the browser row above, and QA's scenario `ka_desk_stands_both_panel_columns_straight.feature:30`.
- CP-658 → the frame row above (right part and trail band sideways, every part up or down, toward the viewer, unmirrored), and QA's kept scenario at line 60 of the same feature.
- CP-659 → covered by the existing frame cases `in_a_wide_window_each_part_stands_in_its_column`, `the_trail_band_is_centred_at_the_bottom_between_the_columns`, `the_columns_stand_at_the_windows_outer_edges_with_the_landscape_between_them` and `two_columns_hold_at_960_pixels_wide`, unchanged, and by QA's kept scenario `ka_desk_stands_the_project_view_in_its_frame.feature:29`. The left parts' drawn boxes move when the turn goes, and these cases are what checks they still stand in place.
- CP-660, including the 959-pixel boundary next to the 960 width the rule is set at → covered by the existing frame case `below_960_pixels_and_at_200_percent_text_the_parts_stand_flat_in_one_column`, unchanged, and QA's kept scenarios at lines 97, 114, 133 and 153 of the frame feature.
- CP-661 → covered by `web/tests/ui/project-view.test.ts` `five_parts_are_drawn_in_the_given_order_with_nested_lines` and the tab-order Behave scenario, both unchanged.
- CP-662 → covered by `web/tests/ui/motion.test.ts` (the pointer-turn, still-parts and stopped-motion cases), unchanged.
- CP-663, CP-664 → the two rows above.
- CP-665, CP-671 → the close's run of the card's `Test command:` and every Behave scenario. No test is skipped, removed or marked as expected to fail.
- CP-666 → read the reworded comment and the two new test names. Words about the scene's own turn stay.
- CP-667 → QA's red commit `19d270f6`, already on the branch.
- CP-668 → the developer's commits list no path under `products/ka-desk/.behave/`.
- CP-669 → covered by the two plate-clear scenarios of `ka_desk_draws_the_approved_gate_post_and_stones.feature`, unchanged.
- CP-670 → covered by the frame case `each_focused_control_lies_in_the_window_with_nothing_over_it`, unchanged.

---

## Testing the change from outside the code

- Each left part faces straight out of the window in a wide window — reached through the browser, the way in `docs/nfdr.md` § 9 records (`**Behave way in:** browser`): QA's scenario opens a project at 1440 by 900 and at 960 by 900 and measures each left part's lean sideways and up or down against 0.001 (`ka_desk_stands_both_panel_columns_straight.feature:30`, red on the base per `qa_record.md`). The kept behaviours are shown through the same way in, by the kept scenarios that record lists.

---

## Records this change makes false

None — read `docs/adr/` (0001 to 0010 and the index), `docs/nfdr.md` (§ 1.2 and every entry naming `development-design`), `docs/fdr.md` and `docs/SDD.md` § 3; nothing in them goes false. Outside those four, `docs/DESIGN.md` (version 12, the *Panel columns* row and RN-16) and `docs/UXD.md` (version 8, RN-32) already state that no panel column turns, and this change brings the code into line with them.

---

## Architect Review Notes

- **The turn is removed, not zeroed (b):** the declarations are deleted rather than set to `rotateY(0deg)` or overridden with `transform: none` — so "faces straight out" (CP-657) holds by construction: no transform is left on a panel column, and the computed value reads `none` in the wide layout as it already does in the one-column layout, which `expectFlatInOneColumn` asserts. A zero turn would still give each part its own 3D context, through `perspective`, with nothing to show for it.
- **The test names are fixed here (b):** CP-663 and CP-664 ask that each name say the parts face or stand straight, and give no name. The design fixes `all_five_parts_face_straight_out_and_the_margins_match_at_1440_and_960` and `the_parts_stand_in_two_straight_columns_with_the_trail_band_below` so that the `Needs a plan: no` design says plainly what to build.
- **The two measures differ, and that is kept (b):** the browser test reads only each part's own computed transform, while the frame test's `facing` applies every transform on the part and above it. CP-664 keeps the browser test's measure as it is, and the frame test covers a turn coming from a parent. This design changes neither measure.
- **Review gates delegated to this stage:** QC-2 is not triggered, because no file under `web/src/view/` changes. QC-14, QC-15 and QC-42 are not triggered, because no adapter or port changes. QC-24 is not triggered, because no dependency is added. QC-25's entry-point review is not triggered, because no entry point is added. QC-31 is not triggered, because no field is added to the settings file or the view. QC-13 holds: the change starts no animation, and the only motion left is the scene's, through `web/src/motion/`.
- **Language packet:** no TypeScript production file changes, and the stylesheet is no registered language. The two test edits change assertions and names only, and add no collaborator, real resource or new double. No packet departure.
