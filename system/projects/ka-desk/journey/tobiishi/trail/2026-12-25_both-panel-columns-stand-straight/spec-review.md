# Spec review: 2026-12-25_both-panel-columns-stand-straight

Read at 096ec9a1.

**Read:** `change_request.md`, `change_spec.md`, `project.md`, `docs/CONTENT.md`, `docs/DESIGN.md`, `docs/PRD.md`, `docs/SDD.md`, `docs/SRS.md`, `docs/UXD.md`, `docs/architecture_decisions.md`, `docs/code-quality.md`, `docs/fdr.md`, `docs/fdr_decisions.md`, `docs/nfdr.md`, `docs/threats.md`, `docs/adr/0001-build-a-rust-core-and-a-web-surface-in-a-tauri-window.md`, `docs/adr/0002-reach-kensaiapp-only-as-a-client-of-the-journey-server.md`, `docs/adr/0003-run-one-journey-server-for-each-kensaiapp-core-in-use.md`, `docs/adr/0004-keep-every-rule-in-the-core-and-let-the-surface-only-draw.md`, `docs/adr/0005-follow-the-journey-by-asking-the-server-again-on-a-short-interval.md`, `docs/adr/0006-draw-the-scene-and-its-motion-in-the-page-with-css.md`, `docs/adr/0007-write-the-surface-in-typescript-with-no-component-framework.md`, `docs/adr/0008-split-the-code-into-two-rust-crates-and-one-web-package.md`, `docs/adr/0009-reach-the-real-core-in-tests-through-a-bridge-built-only-for-tests.md`, `docs/adr/0010-find-each-instances-core-in-kensaiapps-own-order.md`, `docs/adr/README.md`

**Spec digest:** ed5697aa82fb8bd2

**Findings:** 7

## Coverage map

### The request

- `change_request.md` L5: "Stand the left column straight" → CP-657, `change_spec.md` L27: "In a wide window, each of the left parts faces straight out of the window, leaning sideways by less than 0.001, at 1440 by 900 and at 960 by 900. No left part is turned about a vertical axis, toward the centre or away from it"
- `change_request.md` L5: "so that every part of both columns, and the trail band, faces straight out of the window" → CP-657, `change_spec.md` L27 (as above); CP-658, `change_spec.md` L28: "the right part and the trail band still face straight out of the window, each leaning sideways by less than 0.001, at both widths"
- `change_request.md` L7: "it is accepted when that rule holds on the screen at every window width" → CP-657 and CP-658 for a wide window, `change_spec.md` L27–L28 (as above); CP-660, `change_spec.md` L33: "Below 960 CSS pixels wide, and at 200% text, the five parts stand in one column … no part is turned"
- `change_request.md` L7: "every test and scenario that pinned the old turn pins the new rule instead" → CP-663, `change_spec.md` L39; CP-664, `change_spec.md` L40; CP-667, `change_spec.md` L43: "After QA's step, a scenario shows that in a wide window, at 1440 by 900 and at 960 by 900, each left part faces straight out of the window"
- `change_request.md` L9: "Every edit under `products/ka-desk/.behave/` in this change is made by QA, in QA's `red-behaviour` step: features, steps, descriptions and docstrings alike" → CP-668, `change_spec.md` L44: "Every edit under `products/ka-desk/.behave/` in this change is QA's, made in QA's `red-behaviour` step: features, steps, descriptions and docstrings alike"
- `change_request.md` L9: "The developer adds, changes, renames and removes nothing in that folder" → CP-668, `change_spec.md` L44: "The developer adds, changes, renames and removes nothing in that folder"
- `change_request.md` L9: "The spec, the design and the plan give the developer no task there" → CP-668, `change_spec.md` L44: "no design or plan task sends the developer there"; the spec itself sets the developer no task in that folder (CP-667, `change_spec.md` L43: "The scenario wording, the file names and the fate of the step … are QA's to settle")
- `change_request.md` L9: "If the developer finds that a scenario is wrong or missing, the developer asks QA through the chain's own ask and does not edit it" → CP-668, `change_spec.md` L44: "A developer who finds a scenario wrong or missing asks QA through the chain's own ask and edits nothing"
- `change_request.md` L9: "The close refuses the whole branch if a developer commit touches that folder" → CP-668, `change_spec.md` L44: "The developer adds, changes, renames and removes nothing in that folder", the condition the close enforces; the refusal is the chain's own and the spec states no rule for it
- `change_request.md` L13: "The turn goes." → CP-657, `change_spec.md` L27: "No left part is turned about a vertical axis"
- `change_request.md` L13: "The parts keep their place in the grid." → CP-659, `change_spec.md` L32: "In a wide window, at both widths, the parts keep their places"
- `change_request.md` L14: "The comment above `.project-view` in the same file (lines 736–741), which says the left column is 'turned toward the centre'" → CP-666, `change_spec.md` L42: "This covers the comment above the `.project-view` rule in `products/ka-desk/web/src/style.css` (lines 736–741 today, which says the left column is 'turned toward the centre')"
- `change_request.md` L15: "It should assert that all five parts face straight out at both widths, by the measure and the bound it already uses for the right column" → CP-663, `change_spec.md` L39: "At 1440 by 900 and at 960 by 900 it asserts that each of the five parts leans sideways by less than 0.001, the bound it already uses for the right part"
- `change_request.md` L15: "and its name should say so" → CP-663, `change_spec.md` L39: "is renamed so that its name says all five parts face straight out"
- `change_request.md` L16: "Both should say and assert straight" (the test's name and its line 185) → CP-664, `change_spec.md` L40: "is renamed so that its name says the columns stand straight. Its assertion at line 185 … asserts instead that each leans sideways by less than 0.001"
- `change_request.md` L18: "for QA to word and to settle" → CP-667, `change_spec.md` L43: "The scenario wording, the file names and the fate of the step … are QA's to settle"
- `change_request.md` L20: "It has to show the new behaviour: in a wide window, at 1440 by 900 and at 960 by 900, each left part faces straight out of the window, as the right column already does" → CP-667, `change_spec.md` L43: "a scenario shows that in a wide window, at 1440 by 900 and at 960 by 900, each left part faces straight out of the window, as the right part does"
- `change_request.md` L20: "That fails on `main` today." → CP-667, `change_spec.md` L43: "That scenario fails on the code before this change."
- `change_request.md` L20: "Its file name, title and description say it too." → CP-667, `change_spec.md` L43: "No scenario's file name, title, description or step docstring calls the panel columns turned."
- `change_request.md` L20: "What the scenario says about the right column, the margins, the trail band and unmirrored text is kept behaviour and stays covered." → CP-667, `change_spec.md` L43: "What the scenario set says today about the right part facing straight, the margins, the trail band and unmirrored text stays covered."
- `change_request.md` L21: "`ka_desk_stands_the_project_view_in_its_turned_frame.feature` calls the columns turned in its file name, title and description" → CP-667, `change_spec.md` L43 (as above)
- `change_request.md` L22: "`steps/right_column_steps.py` and `steps/scene_and_frame_steps.py` say in their opening docstrings that the left column, or both columns, are turned" → CP-667, `change_spec.md` L43: "No scenario's … step docstring calls the panel columns turned"
- `change_request.md` L22: "The step 'these parts are turned about a vertical axis to face {side}, toward the window's centre' in `scene_and_frame_steps.py` has no other caller than the scenario above." → CP-667, `change_spec.md` L43: "the fate of the step 'these parts are turned about a vertical axis to face {side}, toward the window's centre' are QA's to settle"
- `change_request.md` L24: "the columns' places and margins" → CP-659, `change_spec.md` L32: "the left column's margin from the window's left edge equals the right part's margin from the window's right edge within 1 CSS pixel"
- `change_request.md` L24: "the trail band's place" → CP-659, `change_spec.md` L32: "The trail band lies between the two columns at the bottom, centred in the window within 1 CSS pixel."
- `change_request.md` L24: "the order the parts are read and tabbed in" → CP-661, `change_spec.md` L34: "The five parts are read and tabbed in the order 'What waits on you', 'Running now', 'Where the project stands', 'Seeds not yet picked', 'Walked so far', at every window width." (see finding 3)
- `change_request.md` L24: "the single column in a narrow window and at 200% text" → CP-660, `change_spec.md` L33: "Below 960 CSS pixels wide, and at 200% text, the five parts stand in one column" (see findings 3 and 6)
- `change_request.md` L24: "the scene's own turn toward the pointer, which RN-16 keeps" → CP-662, `change_spec.md` L35: "The scene behind the parts still turns toward the pointer, by no more than 7 degrees on either axis" (see finding 4)
- `change_request.md` L24: "No part moves with the pointer." → CP-662, `change_spec.md` L35: "no part, no header plate and not the trail band moves when the pointer moves"
- `change_request.md` L24: "nothing on the screen asks for a move or sends an answer" → Out of Scope, `change_spec.md` L94: "Adding anything that asks for a move or sends an answer". The request reads two ways: as a state the screen must keep, or as a fence on what this change adds. The spec carries the second.
- `change_request.md` L24: "the app writes no journey file" → Out of Scope, `change_spec.md` L94: "any write of a journey file"
- `change_request.md` L24: "what the server does not give is never shown as empty or as a guess" → Out of Scope, `change_spec.md` L94: "any new reading or placeholder for what the server does not give"
- `change_request.md` L26: "Not in this change: the blue stones for the finished steps" → Out of Scope, `change_spec.md` L90: "The blue stones for the finished steps"
- `change_request.md` L26: "The owner's sign-off on a real Mac stays with the station too." → Out of Scope, `change_spec.md` L91: "The owner's sign-off on a real Mac. It stays with the station."
- `change_request.md` L28: "it must not be merged, rebased or cherry-picked here. This change starts from `main`." → Out of Scope, `change_spec.md` L96: "nothing from it is merged, rebased or cherry-picked here. This change starts from `main`."
- `change_request.md` L30: "the cases in items 3 and 4 and QA's changed scenario, each red on `main` today, are green" → CP-663, `change_spec.md` L39: "On the code before this change it fails; after it, it passes."; CP-664, `change_spec.md` L40 (same words); CP-667, `change_spec.md` L43
- `change_request.md` L30: "with the whole suite and every Behave scenario green at the close" → every Behave scenario: CP-665, `change_spec.md` L41: "every Behave scenario under `products/ka-desk/.behave/` passes, at the close of this change"; the whole suite: not carried (finding 1)
- `change_request.md` L30: "It leaves no known red." → not carried (finding 1)

### The records

- `DESIGN.md` L400: "Panel columns | No turn, left or right, at any window width" → CP-657, `change_spec.md` L27; CP-658, `change_spec.md` L28; CP-660, `change_spec.md` L33: "no part is turned"
- `DESIGN.md` L262–L263: "two columns of working panels, both standing straight" → CP-657 and CP-658, `change_spec.md` L27–L28
- `DESIGN.md` L621: "Don't turn, tilt or slant a panel column or a reading panel; only the scene behind them turns." → CP-657, `change_spec.md` L27, for the turn; CP-658, `change_spec.md` L28: "each of the five parts leans up or down by less than 0.02", for the tilt (see finding 5)
- `DESIGN.md` L399: "Pointer turn | Maximum 7 degrees on either axis" → CP-662, `change_spec.md` L35: "by no more than 7 degrees on either axis"
- `DESIGN.md` L404–L405: "Keep the foreground panels stationary under pointer movement; only the scene turns." → CP-662, `change_spec.md` L35: "no part, no header plate and not the trail band moves when the pointer moves"
- `DESIGN.md` L405–L406: "Clamp pointer turn before a scene label could overlap a reading panel." → not carried (finding 2)
- `DESIGN.md` L601–L602: "Paused or reduced motion is static, with no entrance, hop, ripple, pointer turn or transition." → contradicted by CP-662, `change_spec.md` L35 (finding 4)
- `DESIGN.md` L346–L347: "Each column starts at 320px and grows to 372px; the gap between columns is at least 16px. The columns remain at the outside edges, leaving the extra width to the landscape." → CP-659, `change_spec.md` L32: "the gap between the columns, which shows the landscape, is wider than that margin"; Out of Scope, `change_spec.md` L93: "Any design token, colour, outline, shadow, column width or gap"
- `DESIGN.md` L354: "At widths below 960 CSS pixels, use one column" and L357–L358: "At any width, if zoom, enlarged text or a font fallback makes the columns interfere with reading or focus, use the same single-column arrangement." → CP-660, `change_spec.md` L33
- `DESIGN.md` L367–L368: "The two desktop columns are a visual placement, not a second reading or keyboard order." → CP-661, `change_spec.md` L34: "The two columns are a placement on the screen, not a second reading or keyboard order."
- `DESIGN.md` L836–L838: "Nothing else moves: the panels already stay still under the pointer, the pointer-turn clamp holds, focus is never clipped, the entrance and its stagger are unchanged, and the narrow and single-column layouts were already flat." → panels still: CP-662, `change_spec.md` L35; entrance: Out of Scope, `change_spec.md` L92: "every motion. They stay as they are"; narrow layouts: CP-660, `change_spec.md` L33; the clamp and focus never clipped: not carried (finding 2)
- `DESIGN.md` L839: "No token changes." → Out of Scope, `change_spec.md` L93: "DESIGN.md RN-16 says no token changes, and this change makes none."
- `UXD.md` L100–L103: "The left column holds what waits, what is running and the seeds not yet picked. The right column holds where the project stands … The trail is a band at the bottom centre." → Terms, `change_spec.md` L22; CP-659, `change_spec.md` L32
- `UXD.md` L475: "In a narrow window, or at high zoom, the parts stack into one column in the order of prominence, with no scrolling in two directions … On a resting project the next move is first and the waiting part is absent in this layout too" → CP-660, `change_spec.md` L33, for the column and the sideways scroll; the resting case contradicted (finding 3)
- `UXD.md` L448: "Tab follows the visible order: what waits when shown, what runs or the next move, the station and its change, the seed, then the finish line. The seeds not yet picked, the trail and the header follow." → CP-661, `change_spec.md` L34; the resting case contradicted (finding 3)
- `UXD.md` L455: "While on, it reads as pressed, the word 'Motion paused' stands beside it, nothing moves on its own, and the scene stops turning toward the pointer." → contradicted by CP-662, `change_spec.md` L35 (finding 4)
- `UXD.md` L477: "No effect covers, blurs or moves a control or a line of text out of reach once a transition ends, including the scene's turn toward the pointer" → not carried (finding 2)
- `fdr.md` L120: "The view must show one project in five parts, except when resting (R-115)." and L121: "the waiting part must be hidden and the next move must take first place" → contradicted by CP-659, CP-660 and CP-661 (finding 3)
- `fdr.md` L225: "The keyboard focus must move through the project view in the order of the screen." → CP-661, `change_spec.md` L34
- `nfdr.md` L615–L616: "Every named required test file exists, collects at least one test and passes." → CP-665, `change_spec.md` L41: "`products/ka-desk/web/tests/e2e/look-and-read.spec.ts` stays a test file that exists, collects at least one test and passes"
- `nfdr.md` L678: "Layers 6 and 7 are QA-role ATDD work" → CP-668, `change_spec.md` L44

## Not carried

### 1. The whole suite green, and no known red, at the close

`change_request.md` L30: "The change is done when the cases in items 3 and 4 and QA's changed scenario, each red on `main` today, are green, with the whole suite and every Behave scenario green at the close. It leaves no known red."
`change_spec.md` L41: "`products/ka-desk/web/tests/e2e/look-and-read.spec.ts` stays a test file that exists, collects at least one test and passes, and every Behave scenario under `products/ka-desk/.behave/` passes, at the close of this change"

CP-665 names one browser test file and the Behave scenarios. No rule says that the whole suite passes at the close: the Rust tests, clippy, the rest of the Vitest and Playwright suites. No rule says that the change leaves no known red. The Examples row at `change_spec.md` L61, "Run the whole suite and every Behave scenario at the close | … everything passes", says more than the rule it cites. That row is an example, and no rule carries it.

### 2. RN-16's pointer-turn clamp and unclipped focus

`DESIGN.md` L836–L838: "Nothing else moves: the panels already stay still under the pointer, the pointer-turn clamp holds, focus is never clipped, the entrance and its stagger are unchanged"
`DESIGN.md` L405–L406: "Clamp pointer turn before a scene label could overlap a reading panel."
`UXD.md` L477: "No effect covers, blurs or moves a control or a line of text out of reach once a transition ends, including the scene's turn toward the pointer"
`change_spec.md` L35: "The scene behind the parts still turns toward the pointer, by no more than 7 degrees on either axis, and no part, no header plate and not the trail band moves when the pointer moves"

The design language's note on this exact change lists what must still hold once the columns stand straight. The spec carries the still panels, the entrance and the flat narrow layouts, and leaves out two items on that list. No rule says that a scene label never overlaps a reading panel under the pointer turn, now that the left column is drawn at its full width rather than turned. No rule says that focus is never clipped. Neither is parked in a deferred-decisions file, and the folder holds none.

## Contradicted

### 3. The order and the single column state five parts where a resting project has four

`change_spec.md` L34: "The five parts are read and tabbed in the order 'What waits on you', 'Running now', 'Where the project stands', 'Seeds not yet picked', 'Walked so far', at every window width."
`change_spec.md` L33: "Below 960 CSS pixels wide, and at 200% text, the five parts stand in one column, in the order 'What waits on you', 'Running now', 'Where the project stands', 'Seeds not yet picked', 'Walked so far'"
`change_spec.md` L32: "the left parts stand one above the next in the order 'What waits on you', 'Running now', 'Seeds not yet picked'"
`fdr.md` L120: "The view must show one project in five parts, except when resting (R-115)."
`UXD.md` L475: "On a resting project the next move is first and the waiting part is absent in this layout too"
`UXD.md` L448: "Tab follows the visible order: what waits when shown, what runs or the next move"

The request asks that "the order the parts are read and tabbed in" and "the single column" not change (`change_request.md` L24). The order they have today includes the resting exception. CP-659, CP-660 and CP-661 drop it. As written, they say that "What waits on you" stands, is read and is tabbed first on every project and at every width. The FDR and the UXD say that on a resting project the waiting part is absent and the next move leads.

### 4. The scene's pointer turn is stated without its motion condition

`change_spec.md` L35: "The scene behind the parts still turns toward the pointer, by no more than 7 degrees on either axis"
`UXD.md` L455: "While on, it reads as pressed, the word 'Motion paused' stands beside it, nothing moves on its own, and the scene stops turning toward the pointer."
`DESIGN.md` L601–L602: "Paused or reduced motion is static, with no entrance, hop, ripple, pointer turn or transition."

CP-662 says the scene turns toward the pointer and names no condition. The records say it turns only while motion is on, and stops under the pause control or macOS's reduced-motion setting. The Examples row at `change_spec.md` L58 says "with motion on", but the rule does not. A check written from the rule would expect a turn that the records forbid while motion is paused.

### 5. The up-or-down bound lets a panel column tilt

`change_spec.md` L28: "At both widths, each of the five parts leans up or down by less than 0.02"
`change_spec.md` L102: "a part leans sideways by less than 0.001, and up or down by less than 0.02 — the bounds the frame test already uses for the right part and for every part"
`DESIGN.md` L621: "Don't turn, tilt or slant a panel column or a reading panel; only the scene behind them turns."

The spec's own measure says that a 5-degree turn leans about 0.087 (`change_spec.md` L23). By that measure, a lean of 0.02 is a tilt of a little over one degree about a horizontal axis, and CP-658 lets it pass. The design language forbids any tilt of a panel column. The Locked Answer gives one reason: the frame test already uses that bound. That reason explains where the number comes from. It does not square the number with the Don't. The sideways bound is set at 0.001 so that "a part turned even a tenth of a degree fails" (`change_spec.md` L102). The up-or-down bound is twenty times looser, and the spec gives no reason that rests on the records.

## Not checkable

### 6. "No part is turned" in the single column names no measure

`change_spec.md` L33: "Below 960 CSS pixels wide, and at 200% text, the five parts stand in one column … no part is turned, and the screen does not scroll sideways."
`DESIGN.md` L400: "Panel columns | No turn, left or right, at any window width"

The spec defines how straight is measured, leaning sideways and up or down (`change_spec.md` L23). It bounds that measure in CP-657 and CP-658, which apply to a wide window only. CP-660's clause "no part is turned" gives no bound and no axis, so a test cannot tell which lean passes it. The rule also names no window size for "at 200% text". The 1440 by 900 window appears only in the Examples row at `change_spec.md` L56.

### 7. The developer's ask to QA is an activity, not a state

`change_spec.md` L44: "A developer who finds a scenario wrong or missing asks QA through the chain's own ask and edits nothing."
`change_request.md` L9: "If the developer finds that a scenario is wrong or missing, the developer asks QA through the chain's own ask and does not edit it."

"Edits nothing" can be checked against the branch's commits. "Asks QA through the chain's own ask" describes something the developer does, on a condition no one can observe: that the developer found a scenario wrong. The rule names no record a later session could read to show the clause met or broken.
