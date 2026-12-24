# Spec review: 2026-12-23_mark-step-and-reading-changes-live

Read at 43858d5d.

**Read:** `change_request.md`, `change_spec.md`, `deferred_decisions.md`, `project.md`, `docs/CONTENT.md`, `docs/DESIGN.md`, `docs/PRD.md`, `docs/SDD.md`, `docs/SRS.md`, `docs/UXD.md`, `docs/architecture_decisions.md`, `docs/code-quality.md`, `docs/fdr.md`, `docs/fdr_decisions.md`, `docs/nfdr.md`, `docs/threats.md`, `docs/adr/0001-build-a-rust-core-and-a-web-surface-in-a-tauri-window.md`, `docs/adr/0002-reach-kensaiapp-only-as-a-client-of-the-journey-server.md`, `docs/adr/0003-run-one-journey-server-for-each-kensaiapp-core-in-use.md`, `docs/adr/0004-keep-every-rule-in-the-core-and-let-the-surface-only-draw.md`, `docs/adr/0005-follow-the-journey-by-asking-the-server-again-on-a-short-interval.md`, `docs/adr/0006-draw-the-scene-and-its-motion-in-the-page-with-css.md`, `docs/adr/0007-write-the-surface-in-typescript-with-no-component-framework.md`, `docs/adr/0008-split-the-code-into-two-rust-crates-and-one-web-package.md`, `docs/adr/0009-reach-the-real-core-in-tests-through-a-bridge-built-only-for-tests.md`, `docs/adr/0010-find-each-instances-core-in-kensaiapps-own-order.md`, `docs/adr/README.md`

**Spec digest:** 084da376e46e0993

**Findings:** 10

## Coverage map

### The request

The request's whole text is one line, `change_request.md` L5, so every part below cites L5 except the
size line's last sentence, which is L10.

- `change_request.md` L5: "when the running step changes (one step ends and the next starts), the scene must show it as a movement" → CP-570, `change_spec.md` L56: "a step at a position gives way to a different step, so that position's stone moves"; CP-571, `change_spec.md` L70: "While motion runs, each stone CP-570 names moves once."
- `change_request.md` L5: "not as one stone vanishing and another appearing" → CP-570, `change_spec.md` L56: "a step at a position gives way to a different step, so that position's stone moves". A stone with no stone in its place still leaves at once, CP-573, `change_spec.md` L89–90: "A stone that the newer view no longer draws leaves at once, with no movement", with the reason in Locked Answers Gap 3, `change_spec.md` L416–421.
- `change_request.md` L5: "The panel already marks the step's line with a word and an age; the scene now moves too (UXD UX-F2 step 5, FDR R-57)" → CP-570, `change_spec.md` L51–52: "A stone moves in the view that first gives a mark (CP-503) to one of its step's lines in *Running now*"; Verified Claims, `change_spec.md` L350: "Today a step change marks the step's line "Updated · just now""
- `change_request.md` L5: "when the server stops offering `read_change_step` or `read_walk_states`, or offers it again" → CP-574, `change_spec.md` L98–104: "For each of `read_change_step` and `read_walk_states`, taken one at a time: … **Withdrawn.** … **Back.**"
- `change_request.md` L5: "the parts those readings feed must carry a word saying so" → CP-575, `change_spec.md` L110: "*Running now* draws one line for each of the two readings that was withdrawn or came back." This reads two ways. Read as every part each reading feeds, it would reach the header, which `read_walk_states` feeds, and the scene, which `read_change_step` feeds. Read as the panel that draws each reading's lines, it reaches *Running now* alone. The spec carries the second reading. It says so in CP-581, `change_spec.md` L195: "No part but *Running now* draws a line of CP-575", and parks the header in `## Out of Scope`, `change_spec.md` L370–374, and in `deferred_decisions.md` L14–19.
- `change_request.md` L5: "and how long ago" → CP-576, `change_spec.md` L124–125: "Each line of CP-575 ends with ` · ` and the age of its withdrawal or return."
- `change_request.md` L5: "and with motion on a movement" → CP-579, `change_spec.md` L165–166: "While motion runs, each line of CP-575 rises once as the DESIGN row for *Live state change* sets, and then stands still."
- `change_request.md` L5: "just as the journey reading's withdrawal and return already do" → CP-575 to CP-579, with two departures recorded under Locked Answers: the return line's moment, Gap 5, `change_spec.md` L427–435, and the line's lifetime, Gap 7, `change_spec.md` L442–447.
- `change_request.md` L5: "Today the core gives that change line only for `read_journey`" → states today's product, carried as a claim by Verified Claims, `change_spec.md` L351: "`changed_line` returns nothing for *Running now* (line 30); `see_offers` takes only `offers.journey`"
- `change_request.md` L5: "The word must never claim that information the server does not give has changed" → CP-578, `change_spec.md` L155–156: "No line holds any of the whole words "new", "updated", "changed", "started", "ended", "finished" or "done", in any case."
- `change_request.md` L5: "it says only that a reading stopped being offered or came back" → CP-578, `change_spec.md` L148–150: "The withdrawal line says that what *Running now* shows from that reading is no longer given by KensaiApp's journey server. The return line says it is given again."
- `change_request.md` L5: "The words are the content seat's to write" → CP-578, `change_spec.md` L145 and L161: "The words of every line of CP-575 come from the change's `change_text.md`" and "The words themselves are the content seat's"
- `change_request.md` L5: "With Pause or macOS reduced motion on, both changes are still marked, with their word and no movement (FDR R-61)" → CP-572, `change_spec.md` L82–84: "While motion is stopped, no stone moves. … the step's word is the mark on its line in *Running now*"; CP-579, `change_spec.md` L170–171: "While motion is stopped, the line appears at once at its resting place with its words, and nothing moves or fades"
- `change_request.md` L5: "the standing change-mark keys and their independent ages … stay as they are" → CP-581, `change_spec.md` L192: "The standing marks keep their keys and their independent ages."
- `change_request.md` L5: "no change moves focus" → CP-580, `change_spec.md` L172: "A line of CP-575 appearing, being replaced or leaving moves no keyboard focus"; for the stone, CP-573, `change_spec.md` L94: "It stays hidden from assistive technology and inert". This reads two ways. Read literally, no change moves focus at all. Read with "What must not be weakened", today's behaviour stays, and today focus follows a removed control to its replacement. The spec carries the second reading, `change_spec.md` L173–175: "Where a withdrawal removes the line that holds focus, focus goes to the line that takes its place in *Running now*, as it does today (FDR R-124; UXD UX-I11)."
- `change_request.md` L5: "or reloads the page" → not carried
- `change_request.md` L5: "nothing on screen asks for a move or sends an answer" → `## Out of Scope`, `change_spec.md` L394–395: "**Move controls, answer fields, … and any journey file written.** This change adds none."
- `change_request.md` L5: "nothing the server does not give is shown as empty or as a guess" → CP-573, `change_spec.md` L93: "The scene draws only what the view's scene gives."; CP-581, `change_spec.md` L188–189: "Those of `read_change_step` and `read_walk_states` keep their words and their places."
- `change_request.md` L5: "no new scene object is drawn for a chain of steps the readings do not give" → CP-573, `change_spec.md` L88–89: "It adds no object, no stone for a step the readings do not give, no stone for a finished step, no trail of steps and no word."; `## Out of Scope`, `change_spec.md` L382–384
- `change_request.md` L5: "This change also adds the missing key assertion for pending, refused and superseded openings" → CP-583, `change_spec.md` L213–215: "also asserts that, after the pending, the refused and the superseded openings, the mark on "Step: review" has the same key it had before them"
- `change_request.md` L5: "Out of scope here … item 8's reflow and offline typefaces" → `## Out of Scope`, `change_spec.md` L388: "This covers item 8's reflow and offline typefaces"
- `change_request.md` L5: "QC-36's warn lines" → `## Out of Scope`, `change_spec.md` L388–389: "QC-36's warn lines"
- `change_request.md` L5: "moving the motion assembly out of `web/src/motion/index.ts`" → `## Out of Scope`, `change_spec.md` L389: "moving the motion assembly out of `web/src/motion/index.ts`"
- `change_request.md` L5: "the two earlier motion-rule tests" → `## Out of Scope`, `change_spec.md` L389–390: "the two earlier motion-rule tests"
- `change_request.md` L5: "the owner's panel remarks" → `## Out of Scope`, `change_spec.md` L390: "the owner's panel remarks"
- `change_request.md` L5: "the owner's real-Mac sign-off" → `## Out of Scope`, `change_spec.md` L390: "the owner's real-Mac sign-off"
- `change_request.md` L10: "No case is red when it opens." → Sizing decision, `change_spec.md` L31: "Red when the change opens: none of the committed cases."

### The records

- `fdr.md` L211: "With motion on, a change of state must be shown as a movement, never as a silent redraw." → CP-571, `change_spec.md` L70: "While motion runs, each stone CP-570 names moves once."; CP-579, `change_spec.md` L165–166
- `fdr.md` L216: "With motion stopped by either R-59 or R-60, a change of state must still be marked, without movement and with its word beside it." → CP-572, `change_spec.md` L82–84; CP-579, `change_spec.md` L170–171
- `fdr.md` L214–215 (R-59, R-60): "With it on, nothing on the screen moves on its own." → CP-572, `change_spec.md` L82: "While motion is stopped, no stone moves."; CP-585, `change_spec.md` L238–240
- `fdr.md` L217: "Motion must never delay an action or hide focus." → CP-585, `change_spec.md` L244–246: "a control of the parts acts at the press, and the focused control's whole focus ring stays visible"
- `fdr.md` L188: "Live updates must preserve text the owner is entering and focus on a control that remains available." → CP-580, `change_spec.md` L172–173
- `fdr.md` L222: "Text must keep a contrast of at least 4.5 to 1 against what is behind it." → CP-580, `change_spec.md` L176–178
- `fdr.md` L186 (R-111): "never as empty and never as a guess" → CP-581, `change_spec.md` L188–189; CP-573, `change_spec.md` L93
- `fdr.md` L124 (R-105): "every step of the running change's chain, in order" → handed on: `## Out of Scope`, `change_spec.md` L382–384, ruled out by the request's own "no new scene object is drawn for a chain of steps the readings do not give"
- `UXD.md` L176–177: "When the run moves to the next step, the step's state changes with a movement in the list and in the scene. The new step carries a word saying it changed and when (UX-I8)." → CP-570, `change_spec.md` L51–52; CP-571, `change_spec.md` L70
- `UXD.md` L442: "The word stays after the movement ends, until that item changes again or the owner switches project." → CP-577, `change_spec.md` L130–133; see finding 6
- `UXD.md` L442: "A clock that counts ("4 min ago") is not a change of state: it updates without moving." → CP-576, `change_spec.md` L128–129: "A change in the age words alone draws no new line and moves nothing"
- `UXD.md` L442: "It is also marked in words beside the item" → for the header when `read_walk_states` comes and goes, parked as a record gap, `deferred_decisions.md` L14–19
- `UXD.md` L471 (UX-A7): "A change of state then uses at most a fade, with its word beside it" → CP-572, `change_spec.md` L82; CP-579, `change_spec.md` L170–171
- `UXD.md` L473 (UX-A9): "Not announced: a running step's progress" → CP-580, `change_spec.md` L175–176: "No line of CP-575 is announced to assistive technology"
- `UXD.md` L476 (UX-A12): "The scene is hidden from assistive technology, and it is not focusable." → CP-573, `change_spec.md` L94
- `UXD.md` L477 (UX-A13): "No control waits for an effect to finish" → CP-585, `change_spec.md` L244–246
- `DESIGN.md` L527: "Live state change | 240ms, 8px rise of the changed mark, then still" → CP-579, `change_spec.md` L165–166; CP-571, `change_spec.md` L81
- `DESIGN.md` L538–539: "A state change finishes within its duration even if later readings arrive; clocks update without motion" → CP-571, `change_spec.md` L77–79, for the stone; not carried for the line, see finding 2
- `DESIGN.md` L402–403: "Opacity over time remains limited to the approved entry and ripple motions" → CP-571, `change_spec.md` L75–76; CP-579, `change_spec.md` L167–168: "fully opaque"
- `DESIGN.md` L550–553: "Paused or reduced motion is static … New states appear at once with their persistent words." → CP-572, `change_spec.md` L82–87; CP-579, `change_spec.md` L170–171
- `CONTENT.md` L80–81: "Relative event times must use `just now` below one minute, then completed whole minutes, hours or days … Never round a relative age upward." → CP-576, `change_spec.md` L126–128
- `CONTENT.md` L82: "qualify it as when the update was first shown wherever a bare age would imply when the event happened" → CP-578, `change_spec.md` L157–159; see finding 9
- `CONTENT.md` L119: "Information shown before that is no longer supplied | no longer given" → CP-578, `change_spec.md` L148–149
- `CONTENT.md` L73: "Control labels and standalone status labels must have no final period." → CP-578, `change_spec.md` L146: "with no final period"
- `CONTENT.md` L254: "Announce only the event classes listed in UX-A9; do not narrate every clock tick or running-step update." → CP-580, `change_spec.md` L175–176
- `nfdr.md` L69–75 (QC-2): "named review gate at `development-design`, for every change that touches `web/src/view/`" → CP-588, `change_spec.md` L265–266
- `nfdr.md` L214–224 (QC-13): "every animation is started through `web/src/motion/` … With either on, no animation runs … Effects neither delay actions nor hide focus." → CP-582, `change_spec.md` L206–208; CP-585, `change_spec.md` L236–246; CP-586, `change_spec.md` L249
- `nfdr.md` L130–181 (QC-8, QC-9, QC-10, QC-47, QC-48), L93–96 (QC-4), L279–284 (QC-18), L103–119 (QC-5), L185–190 (QC-11) → CP-586, `change_spec.md` L247–259
- `nfdr.md` L427–430 (QC-31): "named review gate at `development-specs` and `development-design`, re-reviewed whenever a change adds a field to the settings file or to the view" → CP-587, `change_spec.md` L260–262
- `nfdr.md` L403–405 (QC-29) → CP-587, `change_spec.md` L262–263: "The settings file gains no field, and no line or movement is kept between launches"
- `nfdr.md` L434–438 (QC-32): "a timing test of the test build against a scripted journey server that serves each size" → CP-589, `change_spec.md` L272–276
- `nfdr.md` L326–337 (QC-23, QC-24), L338–353 (QC-25) → CP-588, `change_spec.md` L267–271
- `nfdr.md` L527–528 (QC-49): "The complete Rust and TypeScript suite named by the project card's `Test command:` runs in the macOS guest" → CP-590, `change_spec.md` L278
- `nfdr.md` L647 (§ 9, layer 1): "`ka-desk-core`: every rule of the screen" → CP-584, `change_spec.md` L220–221
- `nfdr.md` L653 (§ 9, layer 7): "the FDR's rules as Behave scenarios" → CP-590, `change_spec.md` L280–282
- `nfdr.md` L478–490 (QC-36) → `## Out of Scope`, `change_spec.md` L392–393: "This change adds no adapter and no failure the core meets, so QC-36 asks no new line of it."
- `SDD.md` L116: "`view-renderer` … Must not own … Guessing state, replacing preserved input on refresh, or starting an animation" → CP-582, `change_spec.md` L199–208
- `SDD.md` L117: "`motion-controller` … state transitions and pause/reduced-motion cancellation" → CP-582, `change_spec.md` L206–207
- `SDD.md` L329 (S-1 machine bar): "`cargo test -p ka-desk-core`, `cargo test -p ka-desk-app`, … `pnpm --dir web exec playwright test tests/e2e/look-and-read.spec.ts` pass" → CP-590, `change_spec.md` L279
- `SRS.md` L170 and L174 (FR-56, FR-59) → CP-571, CP-572, CP-579, as for R-57 and R-61 above
- `SRS.md` L288 (AC-12): "Check each case both while something needs attention and while nothing does." → the product shows no waiting item in this build, `## Out of Scope`, `change_spec.md` L385–387
- `adr/0004-keep-every-rule-in-the-core-and-let-the-surface-only-draw.md` L17–21: "Every rule about what ka-desk shows lives in the Rust core." → CP-582, `change_spec.md` L199–200
- `adr/0006-draw-the-scene-and-its-motion-in-the-page-with-css.md` L21–22: "Every animation runs under one motion module" → CP-582, `change_spec.md` L206–207
- `code-quality.md` L76: "a production file over its size budget fails the measurement" → CP-591, `change_spec.md` L286–292

## Not carried

### 1. A change that reloads the page

`change_request.md` L5: "What must not be weakened: … no change moves focus or reloads the page"
`change_spec.md` L172–173: "A line of CP-575 appearing, being replaced or leaving moves no keyboard focus, clears no field, keeps the text the owner is typing and scrolls nothing."

The request names two things no change may do, move focus and reload the page. The spec carries the first, for the lines in CP-580 and for the stone through the inert scene in CP-573. No rule, Invariant or example says that neither the stone's movement nor a line of CP-575 reloads the page, and no test in CP-584 to CP-586 checks it.

### 2. A line's rise and a later view that changes more than its age

`DESIGN.md` L538–539: "A state change finishes within its duration even if later readings arrive; clocks update without motion (UX-I8)."
`change_spec.md` L168: "A later view that changes only its age moves nothing."

The design language places this on every state change. The spec carries it for the stone in CP-571, `change_spec.md` L77–79: "a later view that arrives while it runs neither cuts it short nor plays it again". CP-579 carries only the age-only case for a line of CP-575. It says nothing of a view that arrives during the 240 ms rise and changes something else, such as the other reading's line or the part above it. So the spec does not say whether that rise finishes, restarts or is cut short. CP-585's line test, `change_spec.md` L242–243, checks only the age-only case.

## Contradicted

### 3. "Every assertion unchanged" against the two Behave scenarios Gap 10 changes

`change_spec.md` L182–183: "This change alters none of the following, and the committed tests named for each in *Verified Claims* pass with every assertion unchanged:"
`change_spec.md` L355: "CP-581, the header carries no mark when `read_walk_states` is withdrawn, and a standing header mark comes back with the reading | `uv run --locked behave features/ka_desk_keeps_a_header_mark_while_its_reading_is_withdrawn.feature features/ka_desk_marks_each_change_of_state_where_it_happened.feature -n "Withdrawing and restoring the walk reading" -n "A reading of the walks that stops being offered"`"
`change_spec.md` L475–477: "Its title and last step change: *Running now* now shows the walk-states withdrawal line"

CP-581 holds every test that Verified Claims names for it to every assertion unchanged. Verified Claims names exactly the two Behave scenarios that Gap 10 changes: one scenario's title and last step, and the other scenario's step at line 26 (`change_spec.md` L479–481). The spec cannot hold both. A reader cannot tell whether CP-581's "every assertion unchanged" is broken by Gap 10, or whether Gap 10's edits are the exception CP-581 never states.

### 4. A withdrawal line kept through a reopening can never be replaced by a return

`change_spec.md` L102–104: "**Back.** The reading comes back when, after it was withdrawn during the same opening, a later listing names it again. A reading that was not offered when the project opened and is then named has not come back, and draws no line."
`change_spec.md` L130–136: "A line of CP-575 stays, its age moving on, until one of these ends it: the same reading's next withdrawal or return replaces it; … These keep the line, drawn again with its age still counted from the view that first showed it: the same project opened again"
`change_request.md` L5: "it says only that a reading stopped being offered or came back"

CP-577 keeps a withdrawal line through the same project opened again. CP-574 counts a return only after a withdrawal "during the same opening", and says that a reading not offered when the project opened and named later has not come back. Suppose the reading is withdrawn, the owner opens the same project again, and the server then offers the reading again. By CP-574 no return happens, so no return line replaces the withdrawal line. By CP-577 nothing else ends it short of a project switch. The withdrawal line goes on saying the reading is no longer given while the server gives it. That is the claim the request forbids. No example covers this sequence.

### 5. A step that changed while the server was lost

`change_spec.md` L51–52: "A stone moves in the view that first gives a mark (CP-503) to one of its step's lines in *Running now*."
`change_spec.md` L65: "the server answering again after a loss;"
`change_spec.md` L405–407: "Those are: no mark on the first answer, none on reopening, none after another screen or a lost server, and a new mark when a step changes again (CP-502, CP-508, CP-509)."
`CONTENT.md` L334: "A first drawing establishes a baseline; a lost connection does not advance it; unchanged words retain their stamp"
`CONTENT.md` L215: "Recovery may reveal an older event for the first time: never say that event happened just now."

The content standard says a lost connection does not advance the baseline. So when the server answers again, a step that changed during the loss is compared with the reading from before the loss and is marked. CP-570's first sentence then moves its stone, since that view first gives the mark. CP-570's list says the server answering again after a loss moves no stone. Gap 1 supports the list by saying no mark is given after a lost server, which the content standard contradicts. The spec gives two answers for this case and no example settles it.

### 6. The lines vanish while the server is lost

`change_spec.md` L139–141: "While the journey server is lost, no line of CP-575 is drawn. Each line still standing is drawn again, with its age, once the server answers again (as CP-509 does for marks)"
`UXD.md` L442: "The word stays after the movement ends, until that item changes again or the owner switches project."
`UXD.md` L443: "When the journey server cannot be reached, the screen keeps the last reading, marks every part "old" with the time it was read"

Gap 7, `change_spec.md` L444–445, makes UX-I8 the binding rule for how long a line of CP-575 stays. UX-I8 ends the word only when the item changes again or the owner switches project. Losing the server is neither. CP-577 still takes every line off the screen for the length of the loss, while UX-I9 has the screen keep the last reading, marked old. That marks now behave this way (CP-509) is a precedent from another change, not a reason the records give. So CP-577 contradicts the record that Gap 7 itself names as binding.

### 7. "No other object moves" against the scene's recurring motion

`change_spec.md` L73–74: "only that stone moves, and its ball moves with it, stays on it and keeps hopping as CP-549 says; no other object moves, and CP-554 still holds every object's place"
`change_spec.md` L241–242: "With motion running, the stone moves once and stands still within 240 ms. No other scene object moves"
`DESIGN.md` L524–525: "Seed ring | 4.4s ease-in-out, 9px bob" and "Lanterns | 3.4s ease-in-out, 5 degrees each way"
`DESIGN.md` L545–546: "Other recurring animations continue at the quieter amplitudes; waiting alone never pauses them."

While motion runs, the design language keeps the scene's recurring motions going: the seed rings bob, the lanterns swing, the sun swells and the running ball hops. CP-571 itself says the ball "keeps hopping". As written, "no other object moves" and CP-585's test clause "No other scene object moves" are false whenever motion runs, so the test would fail on a correct build or would have to stop the recurring motion. The rule means that no other object takes part in this movement or leaves its place, but it does not say that.

### 8. "Names a change … walk" against saying which reading it is about

`change_spec.md` L151–152: "Each line says which reading it is about: whether a change is in flight (`read_change_step`), or which walks are running (`read_walk_states`)."
`change_spec.md` L154: "No line names a change, step, run, walk, station, seed or file."
`change_spec.md` L321: "None names a change, step, run, walk, station, seed or file."

The rule does not say whether "names a change … walk" means a particular change's or walk's name, or the word for the kind. Under the second reading, the bullet that requires a line to say "whether a change is in flight" or "which walks are running" breaks the bullet that forbids naming a change or a walk. A content run or a test could hold the lines to either reading, and the two readings give opposite verdicts on the same words.

## Not checkable

### 9. "Where a bare age would read as …"

`change_spec.md` L157–159: "Where a bare age would read as when the server stopped or started offering the reading, the words say it is when ka-desk first showed it (`docs/CONTENT.md` § *Grammar and mechanics*, the line on an item-update mark's age)."
`CONTENT.md` L82: "qualify it as when the update was first shown wherever a bare age would imply when the event happened"

Whether a bare age "would read as" the time the server stopped offering a reading is a judgement with no measure. The clause names no words, no case and no result a test could observe. Gap 8, `change_spec.md` L448–456, turns the request's unmeasured clause into tests that can be applied to the words, but this bullet was left as a judgement. It matters most in the recovery case of the spec's own example, `change_spec.md` L315: "on the first listing after, the change-step withdrawal line ending "· just now"". There the age is first shown after a loss and the withdrawal may be older. The content standard says such a case must not read as having happened just now, `CONTENT.md` L215.

## Rests on rules that no file read holds

### 10. Sixteen outside rule numbers that the spec does not locate

`change_spec.md` L35–36: "*The three readings*, *a change of state*, *a mark* and *motion runs* / *motion is stopped* are as CP-502, CP-503 and CP-483 to CP-486 define them."
`change_spec.md` L72: "then the stone stands still at the place CP-554 gives it"
`change_spec.md` L92–93: "CP-554, CP-560 and CP-561 hold as they stand."
`docs/` and `docs/adr/`: no line names a CP number.

The spec's defined terms, and clauses of CP-570 to CP-573, CP-577, CP-579 to CP-581, rest on CP-439, CP-481, CP-483 to CP-486, CP-489, CP-502 to CP-506, CP-508, CP-509, CP-511, CP-512, CP-549, CP-554, CP-560 and CP-561. None is defined in this spec, and none appears in any product record. The spec names no document that holds them. A reader with this folder and the product's records cannot resolve what "a mark" is, where CP-554 places a stone, or what CP-561 forbids. So that reader cannot check CP-571's resting place, CP-573's held rules, or CP-580's contrast measure "as CP-489 measures".
