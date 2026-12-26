# Change request — 2026-12-25_both-panel-columns-stand-straight

---

**Request:** In a wide window, the project view's left column (what waits on you, running now, and the seeds not yet picked) still turns 5 degrees toward the window's centre. `products/ka-desk/docs/DESIGN.md` version 12 rules that no panel column turns, left or right, at any window width (§ *Elevation & Depth*, the *Panel columns* row; RN-16; and the Don't "Don't turn, tilt or slant a panel column or a reading panel; only the scene behind them turns"). Stand the left column straight, so that every part of both columns, and the trail band, faces straight out of the window.

This is one capability, how the panel columns stand, and it is accepted when that rule holds on the screen at every window width and every test and scenario that pinned the old turn pins the new rule instead.

**The scenarios are QA's, and the developer touches none of them.** Every edit under `products/ka-desk/.behave/` in this change is made by QA, in QA's `red-behaviour` step: features, steps, descriptions and docstrings alike. The developer adds, changes, renames and removes nothing in that folder. The spec, the design and the plan give the developer no task there. If the developer finds that a scenario is wrong or missing, the developer asks QA through the chain's own ask and does not edit it. The close refuses the whole branch if a developer commit touches that folder.

What the developer changes:

1. `products/ka-desk/web/src/style.css`, inside `@container (min-width: 60rem)`, the rule for the `waits`, `running` and `next` parts (lines 836–842). It draws the turn with `transform: perspective(1400px) rotateY(5deg)` and `transform-origin: left center`. The turn goes. The parts keep their place in the grid.
2. The comment above `.project-view` in the same file (lines 736–741), which says the left column is "turned toward the centre".
3. `products/ka-desk/web/tests/ui/frame.test.ts`, the case at line 199. It asserts that the left column faces the centre, at 1440 and at 960 wide. It should assert that all five parts face straight out at both widths, by the measure and the bound it already uses for the right column, and its name should say so.
4. `products/ka-desk/web/tests/e2e/look-and-read.spec.ts`, the test at line 148. Its name says the columns are turned toward the centre, and line 185 asserts that the left parts are. Both should say and assert straight.

What QA's step has to bring into line, for QA to word and to settle:

- `ka_desk_stands_the_right_column_straight_and_turns_the_left_toward_the_centre.feature` holds the one scenario that asserts the old turn. Its file name, title and description say it too. It has to show the new behaviour: in a wide window, at 1440 by 900 and at 960 by 900, each left part faces straight out of the window, as the right column already does. That fails on `main` today. What the scenario says about the right column, the margins, the trail band and unmirrored text is kept behaviour and stays covered.
- `ka_desk_stands_the_project_view_in_its_turned_frame.feature` calls the columns turned in its file name, title and description. Its steps assert no turn of the left column.
- `steps/right_column_steps.py` and `steps/scene_and_frame_steps.py` say in their opening docstrings that the left column, or both columns, are turned. The step "these parts are turned about a vertical axis to face {side}, toward the window's centre" in `scene_and_frame_steps.py` has no other caller than the scenario above.

What must not change: the columns' places and margins, the trail band's place, the order the parts are read and tabbed in, the single column in a narrow window and at 200% text, and the scene's own turn toward the pointer, which RN-16 keeps. No part moves with the pointer. The station's guardrail holds: nothing on the screen asks for a move or sends an answer, the app writes no journey file, and what the server does not give is never shown as empty or as a guess.

Not in this change: the blue stones for the finished steps. That is a separate capability, about which steps ka-desk keeps while a project is open and what it may say of them, with its own cases to settle. It stays with the station as a change of its own. The owner's sign-off on a real Mac stays with the station too.

For reference only: the branch `2026-12-25_stand-the-left-column-straight`, a dropped change, built this same result, and its code-integrity review found no bug in it. Its commit 6a8fa49c mixes the stylesheet with edits to the scenario folder, so it must not be merged, rebased or cherry-picked here. This change starts from `main`.

The change is done when the cases in items 3 and 4 and QA's changed scenario, each red on `main` today, are green, with the whole suite and every Behave scenario green at the close. It leaves no known red.

**Category:** feature
**Behaviour:** changing
**Lane:** full
**Classified because:** The station's 2026-12-25 refine note after the seventeenth unit: "the left column does not stand straight on `main` yet … Every edit under `products/ka-desk/.behave/` is QA's, so the unit that takes this walks a lane that runs QA's step." A committed browser test, a committed frame test and a committed scenario pin the left column's turn, so the observable look changes. Not small: clause 2 fails, because the request leaves to QA what the changed scenario checks and how it is worded, and the small lane never launches QA. Not medium: this edits pieces already on `main` and adds none, and an edit may be labelled medium only once `tobiishi-open` says so, which it does not; its medium rule still covers only a new piece that copies one on `main`.
**Size:** not shown — no plan or measured task figures exist before the request. The largest piece that must land whole is the one stylesheet rule with the two test files that pin it, because the tests go red the moment the turn goes. Estimated 7 files, 3 the developer's and 4 QA's, with none created beyond a possible rename. Set beside the sealed changes `2026-12-24_warn-where-two-adapters-continue-silently` (6 files, +147 −44) and `2026-12-24_keep-the-header-word-and-show-a-loss-at-once` (20 files, 5 new, +1281 −49, full lane), it is not clearly bigger, so it stays whole.

**Sealed:** 2026-12-26 — accepted; merged to `main` via `--no-ff`.
