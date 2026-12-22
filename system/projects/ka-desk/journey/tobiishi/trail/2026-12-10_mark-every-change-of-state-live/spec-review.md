# Spec review: 2026-12-10_mark-every-change-of-state-live

Read at 047c4df3.

**Read:** `change_request.md`, `change_spec.md`, `deferred_decisions.md`, `project.md`, `docs/CONTENT.md`, `docs/DESIGN.md`, `docs/PRD.md`, `docs/SDD.md`, `docs/SRS.md`, `docs/UXD.md`, `docs/architecture_decisions.md`, `docs/code-quality.md`, `docs/fdr.md`, `docs/fdr_decisions.md`, `docs/nfdr.md`, `docs/threats.md`, `docs/adr/0001-build-a-rust-core-and-a-web-surface-in-a-tauri-window.md`, `docs/adr/0002-reach-kensaiapp-only-as-a-client-of-the-journey-server.md`, `docs/adr/0003-run-one-journey-server-for-each-kensaiapp-core-in-use.md`, `docs/adr/0004-keep-every-rule-in-the-core-and-let-the-surface-only-draw.md`, `docs/adr/0005-follow-the-journey-by-asking-the-server-again-on-a-short-interval.md`, `docs/adr/0006-draw-the-scene-and-its-motion-in-the-page-with-css.md`, `docs/adr/0007-write-the-surface-in-typescript-with-no-component-framework.md`, `docs/adr/0008-split-the-code-into-two-rust-crates-and-one-web-package.md`, `docs/adr/0009-reach-the-real-core-in-tests-through-a-bridge-built-only-for-tests.md`, `docs/adr/0010-find-each-instances-core-in-kensaiapps-own-order.md`, `docs/adr/README.md`

**Spec digest:** c073c052b346ceaa

**Findings:** 5

## Coverage map

### The request

- `change_request.md` L8: "Make every change of state on ka-desk's project view show up live, with a word" → CP-503, `change_spec.md` L77-80: "Each drawn-from-answer line that a change of state adds, or whose words it changes, carries a mark beside its words, inside that line … The mark is a word saying the line is new or changed, then ` · `, then the age"
- `change_request.md` L8: "and, while motion is on, a movement" → CP-512, `change_spec.md` L140-142: "While motion runs, each mark of CP-503 or CP-505 that appears or is replaced, and each line of CP-504 that appears or is replaced, rises once as the DESIGN row for *Live state change* sets"
- `change_request.md` L8: "and prove it lands on screen within 2 seconds" → CP-517, `change_spec.md` L175-177: "pass under `pnpm --dir web exec playwright test` only when, within 2 seconds of that moment, the changed line shows its new words and carries its mark reading "· just now""
- `change_request.md` L8: "a step appearing in *Running now*" → CP-502 and CP-503, `change_spec.md` L63-65: "in *Running now*, *Where the project stands* or *Walked so far*, a drawn-from-answer line that one view draws and the other does not, or that both draw with different words"
- `change_request.md` L8: "a station opening" → CP-502 and CP-503, the same words, `change_spec.md` L63-65; the Examples row, `change_spec.md` L238: "The journey answer adds the open station "Lantern bridge"."
- `change_request.md` L8: "a station ticked on the seed" → CP-503, `change_spec.md` L81-83: "a nested line whose words change while its parent's do not carries its own mark (a seed station going from "· not ticked" to "· ticked", or the seed's count changing)"
- `change_request.md` L8: "the header … changing between "Walk running" and "State cannot be shown yet"" → CP-502 (b) and CP-505, `change_spec.md` L94-95: "When the header's state words change (CP-502 (b)), the header carries a mark beside its state words". The request can be read two ways here: every such change of the header, or only a change between two `read_walk_states` answers. The spec carries the second, `change_spec.md` L66-67: "where both are drawn from a `read_walk_states` answer", and parks the other reading in `deferred_decisions.md`.
- `change_request.md` L8: "and window title changing" → CP-505, `change_spec.md` L96-97: "The window title carries no mark, and keeps exactly the words it carries today", a divergence recorded with its reason at `change_spec.md` L350-351 (Gap 5).
- `change_request.md` L8: "R-57 (with motion on, a change of state is shown as a movement, never a silent redraw)" → CP-512, `change_spec.md` L140-142 (above)
- `change_request.md` L8: "R-61 (with motion stopped, the change is still marked, with its word beside it)" → CP-513, `change_spec.md` L148-150: "While motion is stopped, a mark of CP-503 or CP-505 and a line of CP-504 appear at once at their resting place with their words, and nothing moves or fades"
- `change_request.md` L8: "UX-I8 (the changed thing carries a word saying it changed and when)" → CP-503 and CP-507, `change_spec.md` L103-104: "A mark's age counts from the view that first showed the change of state"
- `change_request.md` L8: "a mark with its word and age in the part that changed" → CP-503, `change_spec.md` L77-80 (above)
- `change_request.md` L8: "the existing live-change rise from `web/src/motion/` while motion is on" → CP-512 and CP-516, `change_spec.md` L167: "The rise is started only through `web/src/motion/`"
- `change_request.md` L8: "Under pause or macOS reduced motion, the mark and its word stay with no movement." → CP-513, `change_spec.md` L148-150 (above)
- `change_request.md` L8: "The words are the content seat's." → CP-510, `change_spec.md` L124-126: "Every word this change adds to the screen … come from the change's `change_text.md`"
- `change_request.md` L8: "Its new wording must not claim a station or a seed the reading does not give." → CP-511, `change_spec.md` L131-134: "neither say nor imply that a station is open or a seed is picked, so they stay true beside "No station is open." and "No seed is picked." They name no station and no seed." (finding 4)
- `change_request.md` L10: "The committed scripted servers answer the three readings at tracker18's size and with 79 trail stations." → CP-517, `change_spec.md` L173-175: "The committed timing tests at both sizes NFDR QC-32 names — a project of tracker18's size, 14 stations in its trail, and one with 79 stations in its trail and 28 seeds not yet picked on its disk"; the spec records its reading that these exist today, `change_spec.md` L353-357 (Gap 6), and leaves where the size is set to the design, L358.
- `change_request.md` L10: "A committed timing test changes the scripted answer at each size and shows the changed answer on screen within 2 seconds, with no reload and focus left where it was (station item 6)." → CP-517, `change_spec.md` L177-179: "Through that change, the half-typed text in the "Project name" field stays and keeps focus, and the page is not reloaded"
- `change_request.md` L12: "nothing on the screen asks for a move or sends an answer, and the app writes no journey file" → Out of Scope, `change_spec.md` L315-317: "Move controls, answer fields, project lists worked out from folders, any state judged from a folder's files, and any journey file written. This change adds none"
- `change_request.md` L12: "No project list is worked out from folders, and no state is judged from a folder's files." → Out of Scope, `change_spec.md` L315-316 (above)
- `change_request.md` L12: "no change line names a station, seed, step or waiting item the readings do not give" → CP-506, `change_spec.md` L98-100: "No mark and no line of CP-503 to CP-505 names a station, seed, step, change, walk, waiting item or file that the reading it marks does not give in the view it is drawn in"; and CP-504, L91-92: "It names no station, seed, step, change, walk or file"
- `change_request.md` L12: "a part that cannot be shown yet gets no change line saying it changed" → CP-506, `change_spec.md` L99-100: "and none is drawn for a reading that cannot be shown yet"; and CP-502, L70-72
- `change_request.md` L12: "A lost server still leaves every reading marked old, with no change line drawn while it is lost" → CP-509, `change_spec.md` L116-118: "While the journey server is lost, no mark of CP-503 to CP-505 and no line of CP-504 is drawn … and every reading stays marked old as today"
- `change_request.md` L12: "Motion still never carries journey state or decides completion" → CP-515 and CP-516, `change_spec.md` L157: "A mark carries its meaning in words, never in colour, motion or a shape alone"; L163-164: "Which lines changed, which left, which header words changed, every mark's words and every age come in the view the core sends"
- `change_request.md` L12: "the renderer still draws without animating (SDD § 3, RN-23)" → CP-516, `change_spec.md` L168-169: "and the view starts no animation (SDD § 3, the `view-renderer` row)"
- `change_request.md` L12: "Focus never moves on a change." → CP-514, `change_spec.md` L151-155. The clause can be read two ways: focus never moves at all, or focus behaves as today, where a removed focused line hands focus to its replacement. The spec carries the second, L153-155: "Where a change of state removes the line that holds focus, focus goes to the line that takes its place in that part, as it does today (CP-79; FDR R-124; UXD UX-I11)".
- `change_request.md` L12: "Every committed Behave scenario still passes through the test build at the close." → CP-524, `change_spec.md` L223-224 (finding 2)
- `change_request.md` L14: "A change on disk appears within 2 seconds, with no reload and no focus moved, and it is marked as a change, moved while motion is on and worded either way." → CP-517, CP-503, CP-512, CP-513, `change_spec.md` L175-179, L77-80, L140-142, L148-150
- `change_request.md` L15: "focus starting on the leading line, narrow and 200% reflow, and offline fallback typefaces (item 8)" → Out of Scope, `change_spec.md` L309-310
- `change_request.md` L16: "QC-36's warn lines (item 10)" → Out of Scope, `change_spec.md` L310
- `change_request.md` L17: "moving the motion controller's assembly out of `web/src/motion/index.ts`" → Out of Scope, `change_spec.md` L311
- `change_request.md` L18: "tests for the two motion rules that stayed green with the rule removed" → Out of Scope, `change_spec.md` L312
- `change_request.md` L19: "the owner's sign-off" → Out of Scope, `change_spec.md` L313
- `change_request.md` L22: "waiting items and their announcement, because nothing waits that ka-desk can show in this slice" → Out of Scope, `change_spec.md` L303-308, parked in `deferred_decisions.md` L28-33
- `change_request.md` L23: "`ka-desk-core`'s QC-47 architecture test and RN-31's three cycles" → CP-521, `change_spec.md` L208-211: "The core's own QC-47 test … and the breaking of RN-31's three cycles are added by the change that first runs where the card's `Setup command:` and `Dependencies command:` install `cargo-modules`"
- `change_request.md` L25: "the change-line, wording and timing tests it adds are new" → CP-517, `change_spec.md` L179-180: "Both tests exist and pass today without the mark (Verified Claims); this change makes each also require the mark", a divergence recorded at L352-358 (Gap 6)

### The records

- `docs/fdr.md` L211: "With motion on, a change of state must be shown as a movement, never as a silent redraw." → CP-512, `change_spec.md` L140-142
- `docs/fdr.md` L216: "With motion stopped by either R-59 or R-60, a change of state must still be marked, without movement and with its word beside it." → CP-513, `change_spec.md` L148-150
- `docs/fdr.md` L188: "Live updates must preserve text the owner is entering and focus on a control that remains available. When a focused control disappears, focus must move to a reachable replacement." → CP-514, `change_spec.md` L151-155
- `docs/fdr.md` L221-222 (R-62, R-63): "A colour must never carry a meaning alone" and "Text must keep a contrast of at least 4.5 to 1 against what is behind it." → CP-515, `change_spec.md` L157-159
- `docs/UXD.md` L442: "It is also marked in words beside the item, such as "Done 2 min ago" or "New · just now". The word stays after the movement ends, until that item changes again or the owner switches project." → CP-503 and CP-508, `change_spec.md` L77-80 and L109-115 (finding 3)
- `docs/UXD.md` L442: "A clock that counts ("4 min ago") is not a change of state: it updates without moving." → CP-507, `change_spec.md` L106-108: "a change of the age words alone is not a change of state, moves nothing and makes no new mark"
- `docs/UXD.md` L176-177: "When the run moves to the next step, the step's state changes with a movement in the list and in the scene." → the list half by CP-512; the scene half is out of scope, `change_spec.md` L294-297, and parked in `deferred_decisions.md` L14-19
- `docs/UXD.md` L442 and L473 (a waiting kind newly given joins Part 1 "with a movement and a word"; "A new waiting item from a kind the server starts giving while ka-desk runs is announced too") → out of scope, `change_spec.md` L303-308, and parked in `deferred_decisions.md` L28-33
- `docs/UXD.md` L445: "A new reading never moves keyboard focus, never clears an answer field, and never scrolls the screen. One exception: when a reading removes the control that has focus, focus goes to what takes its place" → CP-514, `change_spec.md` L151-155
- `docs/UXD.md` L471: "A change of state then uses at most a fade, with its word beside it" → CP-513, `change_spec.md` L148-150 ("nothing moves or fades", inside the fade the record allows)
- `docs/UXD.md` L473: "Announced: a new waiting item, a move's outcome …" → CP-514, `change_spec.md` L155-156: "No mark and no line of CP-504 is announced to assistive technology: UXD UX-A9's list of what is announced holds none of them."
- `docs/UXD.md` L466: "Text over the scene holds these ratios against the lightest and the darkest colour the scene reaches behind it, at any moment" → CP-515, `change_spec.md` L158-159
- `docs/DESIGN.md` L528: "Live state change | 240ms, 8px rise of the changed mark, then still | Points out a new state without moving a whole reading paragraph; the word and time stay." → CP-512, `change_spec.md` L140-144
- `docs/DESIGN.md` L539-540: "A state change finishes within its duration even if later readings arrive; clocks update without motion (UX-I8)." → CP-512, `change_spec.md` L145: "The rise ends within its duration even when a later view arrives during it"; CP-507, L106-108
- `docs/DESIGN.md` L551-554: "Paused or reduced motion is static … New states appear at once with their persistent words." → CP-513, `change_spec.md` L148-150
- `docs/CONTENT.md` L80-81: "Relative event times must use `just now` below one minute, then completed whole minutes, hours or days … Never round a relative age upward." → CP-507, `change_spec.md` L104-106
- `docs/CONTENT.md` L71, L73, L84 (sentence case; "Control labels and standalone status labels must have no final period"; "A middle dot may separate short independent facts, such as a state and its age") → CP-510, `change_spec.md` L126-127: "sentence case, a middle dot between a state and its age, no final period on a mark"
- `docs/SRS.md` L189: "A change to a journey file must appear on the screen within 2 seconds … on a project with 28 unpicked seeds and 79 stations in its trail, and on tracker18." and L283 (AC-7, "Verified by a timed test of ka-desk's own share") → CP-517, `change_spec.md` L173-180
- `docs/SRS.md` L288 (AC-12): "A change of state is still marked, without movement and with its word beside it. Verified by a test and by the owner." → the test by CP-519, `change_spec.md` L192-197; the owner's half is out of scope, L313
- `docs/SDD.md` L115-116: the `view-renderer` row must not own "Guessing state … or starting an animation"; the `motion-controller` row owns "state transitions" → CP-516, `change_spec.md` L163-169
- `docs/SDD.md` L326: "Committed scripted servers answer the three readings at tracker18's size and with 79 trail stations, and the timing test shows a changed answer on screen within 2 seconds at both." → CP-517, `change_spec.md` L173-180
- `docs/nfdr.md` L65-71 (QC-2, "named review gate at `development-design`, for every change that touches `web/src/view/`") → CP-516 and CP-523, `change_spec.md` L218-219: "that the surface derives no journey state, CP-516's split included (QC-2, for a change touching `web/src/view/`)"
- `docs/nfdr.md` L194-207 (QC-13: "With motion stopped, a change of state is still marked by its word" … "`animate(` and `console.` appear only in `web/src/motion/` and `web/src/logger.ts`") → CP-519 and CP-520, `change_spec.md` L192-200
- `docs/nfdr.md` L117-128 (QC-8, QC-9) and L155-161 (QC-48) → CP-520, `change_spec.md` L200 (finding 5)
- `docs/nfdr.md` L165-170 (QC-11, "`SystemTime::now` and `Instant::now` are listed under `disallowed-methods`") → CP-520, `change_spec.md` L203-204: "`cargo clippy --workspace --all-targets -- -D warnings` passes, so the core still reaches no clock (QC-11)"
- `docs/nfdr.md` L89-92 (QC-4) and L259-264 (QC-18) → CP-520, `change_spec.md` L201-203
- `docs/nfdr.md` L136-154 (QC-47, "A missing tool fails the test; it never skips it") → CP-520 for the web package, `change_spec.md` L201; CP-521 for the Rust units, L205-212, with the record's own sequencing quoted from RN-31 (`docs/nfdr.md` L1027-1028: "the card owes that line before a change can add the test and pass its gates")
- `docs/nfdr.md` L407-410 (QC-31, "named review gate at `development-specs` and `development-design`, re-reviewed whenever a change adds a field … to the view") → CP-522, `change_spec.md` L213-215
- `docs/nfdr.md` L306-333 (QC-23, QC-24, QC-25) → CP-523, `change_spec.md` L219-222
- `docs/nfdr.md` L414-422 (QC-32, "a timing test of the test build against a scripted journey server that serves each size and changes its answer at a known moment") → CP-517, `change_spec.md` L173-177
- `docs/nfdr.md` L458-470 (QC-36) → Out of Scope, `change_spec.md` L313-314: "This change adds no adapter and no failure the core meets, so QC-36 asks no new line of it."
- `docs/nfdr.md` L617 (layer 1, "every rule of the screen") → CP-518, `change_spec.md` L184-191
- `docs/nfdr.md` L623 (layer 7, "the FDR's rules as Behave scenarios") → CP-524, `change_spec.md` L223-226
- `docs/code-quality.md` L76-79 and L91 (a production file over its size budget fails the measurement; the CI job fails on it) → not carried (finding 1)
- `docs/adr/0004-keep-every-rule-in-the-core-and-let-the-surface-only-draw.md` L17-21: "Every rule about what ka-desk shows lives in the Rust core. … The web surface draws that view as given" → CP-516, `change_spec.md` L163-166
- `docs/adr/0006-draw-the-scene-and-its-motion-in-the-page-with-css.md` L21-22: "Every animation runs under one motion module, which the pause control and the reduced-motion setting stop together." → CP-512, CP-513 and CP-516, `change_spec.md` L167

## Not carried

### 1. The code-quality measurement is named nowhere

`docs/code-quality.md` L76: "`"size_budget": "fail"` — a production file over its size budget fails the measurement, and so does a production file whose size was not measured."
`docs/code-quality.md` L79: "This product was created with `"size_budget": "fail"`."
`docs/code-quality.md` L91: "The job fails when the command exits nonzero, and it uploads the report either way."
`change_spec.md` L383-384: "NFDR § 9's layer-1 rule tests (CP-518), QC-13's motion tests (CP-519), the layer-6 checks and QC-11 (CP-520)"

The product's records hold a measurement that fails when a production file goes over its size budget, and a CI job that fails with it. This change adds code to the core's project screen and to the web surface, which are production files. The spec's list of the checks the records require (Gap 10, CP-518 to CP-524) names the NFDR's checks and no other. No line of the spec names this measurement or says whether it binds the change.

## Contradicted

### 2. The spec weakens a committed Behave step, for a reason that does not hold

`change_spec.md` L225-226: "The one committed step Locked Answers Gap 8 names changes as it says, keeping what it says it keeps asserting, and no other committed step changes."
`change_spec.md` L372-375: "requires the words "station" and "seed" in the return line, which CP-511 rewords. It keeps asserting that … words in *Where the project stands* read "just now" and do not say that anything could not be shown; it no longer requires "station" or "seed"."
`change_request.md` L12: "What must not be weakened: … Every committed Behave scenario still passes through the test build at the close."
`change_spec.md` L134: "They name no station and no seed."
`change_request.md` L8: "The words are the content seat's."

The request lists the committed Behave scenarios under what must not be weakened. The spec makes one committed step drop part of its check, so that it no longer requires the words "station" and "seed" in the return line. Its reason is that CP-511 rewords that line. But CP-511 only forbids naming a particular station or seed and saying or implying that one is open or picked. It does not forbid the words "station" and "seed". The request leaves the wording to the content seat, so a new line could still hold both words and the step could pass unchanged. The spec settles in advance that a committed check is weakened, when its own rule does not require it.

### 3. Marks are cleared in cases where UX-I8 keeps them

`change_spec.md` L110-112: "or the project view is closed or shows another project. Every project view opens with no mark: opening a project, or opening it again, draws none until a change of state"
`docs/UXD.md` L442: "The word stays after the movement ends, until that item changes again or the owner switches project."

UX-I8 ends a mark in two cases only: the item changes again, or the owner switches project. CP-508 adds two more. A mark goes when the project view is closed, for example when § 4's order replaces the body and later brings the same project back. It also goes when the same project is opened again, for example by naming it again in the "Project name" field while it is open. In neither case has the item changed or the owner switched project. The spec cites UX-I8 as its source for this rule, but the rule clears marks in cases UX-I8 says they stay.

## Not checkable

### 4. "Nor imply" has no measure

`change_spec.md` L131-133: "Its new words say that what the journey reading shows in this part is given again, and neither say nor imply that a station is open or a seed is picked"
`change_request.md` L8: "Its new wording must not claim a station or a seed the reading does not give."

The clause about what the words say can be checked against the words. The clause about what they imply cannot. Whether a sentence implies that a station is open is a judgement about meaning, and the spec gives no test, word list or reviewer that would decide it. A test could pass or fail this clause on the same words.

### 5. The command CP-520 names does not check QC-48

`change_spec.md` L198-200: "The layer-6 checks under `pnpm --dir web exec vitest run tests/architecture` hold: … the view's, motion's and the logger's imports are as QC-8, QC-9 and QC-48 state"
`docs/nfdr.md` L1053-1054: "the layer-6 test still lets only `shared-controls.ts` import the logger, which is stricter than QC-8 and still passes, and no test yet asserts QC-48."

CP-520 says the logger's imports meet QC-48 and names the layer-6 command as its evidence. The NFDR says no test yet checks QC-48. That command can pass while `web/src/logger.ts` imports a module of the product, so its result does not show this clause met or broken. The spec names no other place where the evidence would be.
