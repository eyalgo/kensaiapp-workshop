# Spec review: 2026-12-10_set-the-scene-moving-and-let-it-stop

Read at e8f7063c.

**Read:** `change_request.md`, `change_spec.md`, `deferred_decisions.md`, `project.md`, `docs/CONTENT.md`, `docs/DESIGN.md`, `docs/PRD.md`, `docs/SDD.md`, `docs/SRS.md`, `docs/UXD.md`, `docs/architecture_decisions.md`, `docs/code-quality.md`, `docs/fdr.md`, `docs/fdr_decisions.md`, `docs/nfdr.md`, `docs/threats.md`, `docs/adr/0001-build-a-rust-core-and-a-web-surface-in-a-tauri-window.md`, `docs/adr/0002-reach-kensaiapp-only-as-a-client-of-the-journey-server.md`, `docs/adr/0003-run-one-journey-server-for-each-kensaiapp-core-in-use.md`, `docs/adr/0004-keep-every-rule-in-the-core-and-let-the-surface-only-draw.md`, `docs/adr/0005-follow-the-journey-by-asking-the-server-again-on-a-short-interval.md`, `docs/adr/0006-draw-the-scene-and-its-motion-in-the-page-with-css.md`, `docs/adr/0007-write-the-surface-in-typescript-with-no-component-framework.md`, `docs/adr/0008-split-the-code-into-two-rust-crates-and-one-web-package.md`, `docs/adr/0009-reach-the-real-core-in-tests-through-a-bridge-built-only-for-tests.md`, `docs/adr/0010-find-each-instances-core-in-kensaiapps-own-order.md`, `docs/adr/README.md`

**Spec digest:** 35c942c86ff8a785

**Findings:** 9

## Coverage map

### The request

- `change_request.md` L8: "creates `web/src/motion/` as the one place every animation starts" → CP-491, `change_spec.md` L154: "Every animation on the page is started through `web/src/motion/`"
- `change_request.md` L8: "the clouds in the sky (... the renderer draws them as static sky objects, and motion moves them; they are not drawn today)" → CP-472 and CP-476, `change_spec.md` L42: "While the scene is drawn (CP-441), it draws clouds in its sky", L64: "each cloud drifts as the DESIGN row for *Clouds* sets"; with CP-491, L156: "The view starts no animation"
- `change_request.md` L8: "the rays and sun ring" → two readings. Read as motion for rays and a sun ring the slice must also draw, the spec does not carry it. Read under the sentence's own "for what this slice draws", where the slice draws no sun, it has nothing to move. The spec carries the second reading: CP-474, `change_spec.md` L54: "The scene still draws no sun, no rays, no sun ring", and Locked Answers Gap 2, L299–L304
- `change_request.md` L8: "the water lines" → CP-475, `change_spec.md` L62–L63: "the water lines travel as the DESIGN row for *Water lines* sets, without end"
- `change_request.md` L8: "the running ball's hop" → CP-473 and CP-477, `change_spec.md` L66: "the running ball hops as the DESIGN row for *Running ball* sets" (see finding 8)
- `change_request.md` L8: "the lanterns at the open station" → CP-473 and CP-477, `change_spec.md` L48: "While the scene draws a gate (an open station), it draws lanterns at that gate", L67: "the lanterns swing as the DESIGN row for *Lanterns* sets"
- `change_request.md` L8: "the scene's turn toward the pointer" → CP-478, `change_spec.md` L69: "the scene turns toward the pointer as DESIGN.md § Elevation & Depth, *Pointer turn* sets"
- `change_request.md` L8: "the panel entrance (staggered, capped" → CP-479, `change_spec.md` L74–L76: "its reading panels enter as the DESIGN row for *Panel entrance* sets, staggered in reading order with the stagger and its cap the paragraph under that table gives"
- `change_request.md` L8: "run only on opening a screen" → CP-479, `change_spec.md` L79–L80: "A newer view of the same screen and project never runs the entrance"
- `change_request.md` L8: "finished at once by the first input" → CP-480, `change_spec.md` L84–L85: "A key press, a pointer press or a scroll during the entrance finishes it at once" (Locked Answers Gap 5, L313–L316)
- `change_request.md` L8: "the live state change's short rise of the changed mark" → CP-481, `change_spec.md` L89–L91: "that line rises as the DESIGN row for *Live state change* sets, then stands still"
- `change_request.md` L8: "the one "Pause motion" control, visible and usable in every screen and layer" → CP-482, `change_spec.md` L99–L103: "Every screen's header carries one control whose visible label is "Pause motion" ... while the project list's layer or a confirmation is open over the project view, where it stays visible and usable"
- `change_request.md` L8: "reads macOS's reduced-motion setting live through `native-services`" → "live": CP-486, `change_spec.md` L125: "ka-desk follows the setting while it runs"; "through `native-services`": not carried (finding 1)
- `change_request.md` L8: "pause and reduced motion each stop all motion" → CP-483 and CP-485, `change_spec.md` L108: "With the control on, nothing on the screen moves on its own", L122: "With macOS's reduced-motion setting on, nothing on the screen moves on its own"
- `change_request.md` L8: "reduced motion keeps overriding the toggle when pause is turned off" → CP-486, `change_spec.md` L128–L129: "turning it off starts no motion, and "Motion reduced by macOS" stays beside it"
- `change_request.md` L8: "every state's word stays on screen" → CP-487, `change_spec.md` L135–L137: "the words, lines, controls and their order on screen are the same with motion running as with motion stopped"
- `change_request.md` L8: "the scene sits in its unturned resting pose" → CP-483, `change_spec.md` L110: "the scene is in its unturned pose"
- `change_request.md` L8: "with every element at its readable resting geometry" → partly carried: CP-483, `change_spec.md` L110–L111: "every panel and change line is at its resting place and fully opaque"; the scene's moving objects are not carried (finding 2)
- `change_request.md` L8: "new states appear at once with their words" → CP-487, `change_spec.md` L138–L139: "With motion stopped, a change line appears at once at its resting place with its words, and nothing fades in"
- `change_request.md` L8: "The pause state is not saved: the one setting keeps only what SDD § 3 lets it keep" → CP-484, `change_spec.md` L116–L118: "The pause state is not kept between launches ... and no pause state (SDD § 3, the `local-settings` row"
- `change_request.md` L8: "Its tests are the motion tests QC-13 names in `web/tests/ui/` (each of pause and reduced motion turned on in turn with no animation running" → CP-492 (a), `change_spec.md` L160: "(a) with the control on, and separately with reduced motion on, no animation runs on each screen"
- `change_request.md` L8: "reduced motion toggled while running" → CP-492 (b), `change_spec.md` L160–L161: "(b) reduced motion turned on and off while motion runs stops and restarts motion as CP-486 states"
- `change_request.md` L8: "controls and visible focus working during effects" → CP-492 (d), `change_spec.md` L166–L167: "(d) controls work and the focus ring stays visible during the entrance, a rise and the turn"
- `change_request.md` L8: "with `web/src/motion/`'s state covered in `web/tests/unit/`" → CP-492, `change_spec.md` L167–L168: "`web/src/motion/`'s state is covered by unit tests in `web/tests/unit/`"
- `change_request.md` L10: "nothing on the screen asks for a move or sends an answer, and the app writes no journey file" → Out of Scope, `change_spec.md` L283–L284: "Move controls, answer fields, project lists worked out from folders, and any journey file written. This change adds none"
- `change_request.md` L10: "no project list is worked out from folders" → Out of Scope, `change_spec.md` L283: "project lists worked out from folders"
- `change_request.md` L10: "no state is judged from a folder's files" → not carried (finding 6)
- `change_request.md` L10: "what the server does not give is never shown as empty or as a guess, so motion never stands for a finish line, a waiting item or a seed the three readings do not give" → CP-474, `change_spec.md` L57–L58: "No moving thing stands for a fact the parts do not show at that moment"
- `change_request.md` L10: "the renderer still draws and never animates" → CP-491, `change_spec.md` L156–L157: "The view starts no animation (SDD § 3, the `view-renderer` row)"
- `change_request.md` L10: "motion never carries journey state or decides completion" → CP-487, `change_spec.md` L135: "Motion carries no state"; Out of Scope, L284–L285: "motion never decides what is shown or when a thing is done"
- `change_request.md` L10: "motion never delays an action or hides focus" → CP-488, `change_spec.md` L140: "Motion never delays an action or hides focus"
- `change_request.md` L10: "every committed Behave scenario still passes through the test build at the close" → not carried (finding 7)
- `change_request.md` L12: "Out of this unit ... focus starting on the leading line (item 8), the narrow and 200% reflow and offline fallback typefaces (item 8), the timing proof with its scripted servers, the "shown again" wording ..., the QC-36 warn lines (item 10), and the owner's sign-off" → Out of Scope, `change_spec.md` L277–L280: "**Station item 8** (focus starting on the leading line; the narrow and 200% reflow; offline fallback typefaces), **the timing proof**, **the "shown again" wording**, **the QC-36 warn lines of the adapters that exist today** (item 10) ... and **the owner's sign-off**"
- `change_request.md` L12: "Also out: the waiting animations and the quieter background motion while something waits (FDR R-58, R-127)" → Out of Scope, `change_spec.md` L257: "The waiting animations and the quieter background motion while something waits"; parked in `deferred_decisions.md` L14
- `change_request.md` L12: "`ka-desk-core`'s QC-47 architecture test with RN-31's three cycles" → Out of Scope, `change_spec.md` L279: "**`ka-desk-core`'s QC-47 test and RN-31's three cycles**"
- `change_request.md` L12: "Motion and its stopping are one capability ... so neither ships alone" → CP-475 to CP-486 in one spec, `change_spec.md` L60–L131

### The records

- `docs/DESIGN.md` L515–L527: the *Motion* table's rows for clouds, water lines, running ball, lanterns, panel entrance and live state change → CP-475 to CP-481, `change_spec.md` L28–L30: "*The DESIGN row for X* means the row for X in the table under DESIGN.md § Components, *Motion*"
- `docs/DESIGN.md` L522: "Running ball | 1.1s ease-in-out, 36px hop when nothing waits | Locates running work" → CP-473 and CP-477, `change_spec.md` L49–L51: "While the scene draws at least one stone ... it draws the running ball on a stone it draws" (finding 8)
- `docs/DESIGN.md` L529–L531: "The entrance uses the reference's 60ms staggering, in reading order, capped at 300ms total. It runs only on opening a screen, never on a poll. First input finishes the entrance immediately (UX-I19)" → CP-479 and CP-480, `change_spec.md` L74–L86
- `docs/DESIGN.md` L531–L532: "A state change finishes within its duration even if later readings arrive; clocks update without motion (UX-I8)" → CP-481, `change_spec.md` L92–L94: "The rise ends within its duration even when a later view arrives during it. A change of the line's age words alone ("just now" → "1 min ago") does not move"
- `docs/DESIGN.md` L543–L545: "Set the scene to its unturned resting pose and every element to its readable resting geometry; no partly transparent entrance is frozen halfway" → partly carried by CP-483, `change_spec.md` L110–L113 (finding 2)
- `docs/DESIGN.md` L547–L548: "Pause remains visible and usable in every screen and layer; macOS's reduced-motion setting continues to override the toggle (UX-I16)" → CP-482 and CP-486, `change_spec.md` L102–L103, L128–L129
- `docs/DESIGN.md` L548–L549 and `docs/UXD.md` L472 (UX-A8): "Nothing flashes more than three times in any second" → not carried (finding 5)
- `docs/DESIGN.md` L351–L352: "The pause control remains reachable without covering the project's state. No fixed header overlaps focus." → not carried (finding 3)
- `docs/DESIGN.md` L386, L391–L392: "Pointer turn | Maximum 7 degrees on either axis; 300ms ease-out following"; "Keep the foreground panels stationary under pointer movement; only the scene turns" → CP-478, `change_spec.md` L69–L72: "never more than its maximum angle on either axis ... Only the scene turns"
- `docs/DESIGN.md` L440–L443: "Every actionable target is at least 44px high and 44px wide ... No icon-only copy, close or pause control" → CP-482, `change_spec.md` L106–L107: "Its accessible name holds its visible label, its focus ring is DESIGN.md's *Focus* treatment and its target meets DESIGN.md's *Action* minimum"
- `docs/DESIGN.md` L556 and `docs/UXD.md` L466 (UX-A2): "Controls, focus indicators and the shapes that carry a step's state hold 3 to 1" → not carried (finding 4)
- `docs/UXD.md` L466 (UX-A2): "Text over the scene holds these ratios against the lightest and the darkest colour the scene reaches behind it, at any moment" → CP-489, `change_spec.md` L146–L147 (finding 9)
- `docs/UXD.md` L75–L77: "At its right end is the control that pauses motion" → CP-482, `change_spec.md` L99–L100: "at the header's right end"
- `docs/UXD.md` L455 (UX-I16): "While on, it reads as pressed, the word "Motion paused" stands beside it ... its word reads "Motion reduced by macOS" ... Each launch starts with the control off" → CP-482, CP-484, CP-485, CP-486, `change_spec.md` L103–L105, L116–L117, L122–L124, L125–L131
- `docs/UXD.md` L458 (UX-I19): "Focus is placed before it starts" → CP-480, `change_spec.md` L82–L83: "Focus lands on the same element, at the same moment, as it does with motion stopped"
- `docs/UXD.md` L474 (UX-A10): "states its role and its state, such as the pause control's pressed state" → CP-482, `change_spec.md` L104: "it reads as pressed to assistive technology"
- `docs/UXD.md` L476 (UX-A12): "The scene is hidden from assistive technology, and it is not focusable" → CP-490, `change_spec.md` L148–L150
- `docs/UXD.md` L477 (UX-A13): "No effect covers, blurs or moves a control or a line of text out of reach once a transition ends, including the scene's turn toward the pointer ... No control waits for an effect to finish" → CP-488, `change_spec.md` L140–L145
- `docs/fdr.md` L214 (R-59), L215 (R-60), L217 (R-126) → CP-483, CP-485, CP-486, CP-488
- `docs/fdr.md` L216 (R-61): "a change of state must still be marked, without movement and with its word beside it" → CP-487, `change_spec.md` L138–L139, for the change lines the view gives; the rest parked in `deferred_decisions.md` L21
- `docs/fdr.md` L211 (R-57): "With motion on, a change of state must be shown as a movement" → CP-481 for change lines; the rest parked in `deferred_decisions.md` L21
- `docs/fdr.md` L212–L213 (R-58, R-127) → parked in `deferred_decisions.md` L14
- `docs/fdr.md` L83 (R-13) and `docs/nfdr.md` L377–L380 (QC-29) → CP-484, `change_spec.md` L117–L118: "the settings file holds exactly what FDR R-13 and NFDR QC-29 name, and no pause state"
- `docs/SRS.md` L288 (AC-12): "Check each case both while something needs attention and while nothing does" → CP-492 (a) and (c), `change_spec.md` L160–L166
- `docs/nfdr.md` L190–L191 (QC-13): "every animation is started through `web/src/motion/`, which owns the pause control's state and the reduced-motion setting" → first half CP-491, `change_spec.md` L154; "which owns the pause control's state and the reduced-motion setting": not carried (finding 1)
- `docs/nfdr.md` L196–L200 (QC-13's check): "turn each on in turn and assert no animation runs, toggle reduced motion while running, assert continuing background motion for each waiting kind with motion enabled, and exercise controls and visible focus during effects; and ... `animate(` and `console.` appear only in `web/src/motion/` and `web/src/logger.ts`" → CP-491 and CP-492, `change_spec.md` L154–L168
- `docs/nfdr.md` L115–L159 (QC-8, QC-9, QC-47, QC-48), L87–L90 (QC-4), L255 (QC-18) → CP-493, `change_spec.md` L169–L175
- `docs/nfdr.md` L343–L345 (QC-26): "set motion paused" among the page's commands → CP-494, `change_spec.md` L176–L177
- `docs/nfdr.md` L169–L177 (QC-12) and L459–L462 (QC-36): "a new port's adapter joins it"; "Each failure an adapter of `ka-desk-app` continues past writes one line too, at `warn`" → CP-495, `change_spec.md` L178–L182, conditional on an adapter being added (finding 1)
- `docs/nfdr.md` L435–L442 (QC-35): "each control it offers works" → CP-496, `change_spec.md` L183–L185
- `docs/nfdr.md` L401–L403 (QC-31): "re-reviewed whenever a change adds a field to the settings file or to the view" → CP-497, `change_spec.md` L186–L189
- `docs/nfdr.md` L63–L69 (QC-2), L301–L327 (QC-23, QC-24, QC-25) → CP-498, `change_spec.md` L190–L195
- `docs/SDD.md` L110: "`local-settings` ... Saving readings, requests, typed text, window size or pause state" → CP-484, `change_spec.md` L117–L118
- `docs/SDD.md` L112: "`native-services` | crates/ka-desk-app | Folder chooser, clipboard, narrow help link, window state, reduced motion and system logging" and L139: "Core ↔ `native-services` | ... motion preference" → not carried (finding 1)
- `docs/SDD.md` L116: "`motion-controller` | web | The scene's effects, its turn toward the pointer, state transitions and pause/reduced-motion cancellation | Journey state" → CP-491 and CP-487, `change_spec.md` L154, L135
- `docs/adr/0006-draw-the-scene-and-its-motion-in-the-page-with-css.md` L19–L22: "CSS animations and the Web Animations API for the motion. It uses no WebGL canvas and no 3D engine. Every animation runs under one motion module, which the pause control and the reduced-motion setting stop together" → CP-491 and CP-493, `change_spec.md` L154, L173–L174: "it depends on no component framework or 3D engine and asks no canvas for a WebGL context"
- `docs/CONTENT.md` L221: "Every state carried by colour or motion must also have words saying the same thing. Those words must remain after the effect ends" → CP-487, `change_spec.md` L135–L137

## Not carried

### 1. Where the reduced-motion setting is read, and which part owns it and the pause state

`change_request.md` L8: "reads macOS's reduced-motion setting live through `native-services`"
`docs/SDD.md` L112: "`native-services` | crates/ka-desk-app | Folder chooser, clipboard, narrow help link, window state, reduced motion and system logging"
`docs/nfdr.md` L190–L191: "every animation is started through `web/src/motion/`, which owns the pause control's state and the reduced-motion setting"
`change_spec.md` L178: "Where this change adds an adapter to `ka-desk-app`, the adapter joins NFDR QC-12's"
`change_spec.md` L194: "such as macOS's reduced-motion setting read by an adapter"
`change_spec.md` L354–L355: "The rules pin what the owner sees; where each lives is the design's, within those records."

The request names the route the setting is read by, and two records fix who owns it: `native-services` reads it and `web/src/motion/` owns it with the pause state. No rule of the spec states either. Locked Answers Gap 12 leaves both to the design "within those records", but those records leave no choice to make. The spec's own rules then treat an adapter as optional. CP-495 opens with "Where this change adds an adapter", and CP-498 gives it only as an example. A design that read the setting some other way, with no adapter, would meet every rule of the spec. It would also break the request and SDD § 3. So Gap 12's reason fails.

### 2. The scene's moving objects at their resting geometry when motion stops

`change_request.md` L8: "Under either, the scene sits in its unturned resting pose with every element at its readable resting geometry"
`docs/DESIGN.md` L543–L545: "Paused or reduced motion is static, with no entrance, hop, ripple, drift, pointer turn or transition. Set the scene to its unturned resting pose and every element to its readable resting geometry"
`change_spec.md` L110–L113: "the scene is in its unturned pose, every panel and change line is at its resting place and fully opaque ... an entrance, a rise or a turn under way ends at once at its resting state, never frozen part way"

The request and DESIGN.md put every element at its resting geometry when motion stops. CP-483 does this for the scene's pose, the panels and the change lines only. For the recurring motions it adds, the clouds' drift, the ball's hop, the lanterns' swing and the water lines' travel, it requires only that no animation is running. A cloud held 90px from its place, a ball held at the top of its hop or a lantern held at 5 degrees would meet CP-483 as written. CP-486 says the same of reduced motion through CP-483.

### 3. The pause control not covering the project's state

`docs/DESIGN.md` L351–L352: "Keep the header in the page layout above the open layer. It may wrap. The pause control remains reachable without covering the project's state. No fixed header overlaps focus."
`change_spec.md` L99–L100: "Every screen's header carries one control whose visible label is "Pause motion", at the header's right end and as the header's last keyboard stop"

This change adds the pause control to the header, with "Motion paused" and "Motion reduced by macOS" beside it. Both words can stand together, by CP-486. DESIGN.md requires that the control stays reachable without covering the project's state, and that no fixed header overlaps focus. The spec places the control but states neither requirement. CP-488's "no control or line of text is out of the window or under another element because of it" applies only to an effect, not to the control and its words.

### 4. Contrast of controls and focus marks while the scene moves behind them

`docs/UXD.md` L466: "Controls, focus indicators and the shapes that carry a step's state hold 3 to 1 (1.4.11). Text over the scene holds these ratios against the lightest and the darkest colour the scene reaches behind it, at any moment"
`docs/DESIGN.md` L556: "Do hold text to 4.5:1 on its actual ground, and required outlines and focus marks to 3:1."
`change_spec.md` L146–L147: "Every line of text keeps a contrast of at least 4.5 to 1 against what is behind it at every moment of every effect, clouds and turn included"

This change puts clouds behind the header and every layer (CP-472) and turns the scene behind the controls (CP-478). UX-A2 holds controls and focus indicators to 3 to 1 against the scene "at any moment", and so do DESIGN.md's required outlines and focus marks. CP-489 states the bar for text alone. No rule states it for a control's outline, the focus ring or a step's state shape while the scene moves behind them.

### 5. The flash limit on the motion this change adds

`docs/UXD.md` L472: "Nothing flashes more than three times in any second (2.3.1; fence, `flashing-under-threshold`)."
`docs/DESIGN.md` L548–L549: "No animation of luminance flashes or alternating full-panel colour is used (UX-A8)."
`change_spec.md`: no line names it

This change adds the product's first animations, and both records bind every animation. No rule of the spec states the three-flashes limit or rules out luminance flashes. The DESIGN rows the spec cites set durations and geometry, and none of them states a flash limit.

### 6. No state judged from a folder's files

`change_request.md` L10: "no project list is worked out from folders and no state is judged from a folder's files"
`change_spec.md` L283–L285: "Move controls, answer fields, project lists worked out from folders, and any journey file written. This change adds none, and motion never decides what is shown or when a thing is done"

The Out of Scope line carries the first half of the clause and not the second. No rule, Invariant or Out of Scope line says that no state is judged from a folder's files. The spec's other words about state ("Motion carries no state", L135) say what motion carries, not where a state comes from.

### 7. Every committed Behave scenario passing at the close

`change_request.md` L10: "every committed Behave scenario still passes through the test build at the close"
`change_spec.md` L339–L340: "three committed steps assert what this change makes false"

The request lists this as something that must not be weakened. No rule states that every committed Behave scenario passes through the test build at the close. The spec names Behave only in its Verified Claims and in Locked Answers Gap 11. Gap 11 says which committed steps change and what each keeps asserting. It does not state the passing bar, and it does not record that changing a committed step departs from "still passes".

## Contradicted

### 8. The running ball tied to any stone, not to running work

`change_spec.md` L49–L53: "While the scene draws at least one stone (a step of the change in flight), it draws the running ball on a stone it draws, and draws no ball while it draws no stone. Both are marks CP-442 already admits: each marks a stone or gate drawn, and stands for a fact a part shows at that moment."
`docs/DESIGN.md` L522: "Running ball | 1.1s ease-in-out, 36px hop when nothing waits | Locates running work, with its step name in the panel."
`docs/UXD.md` L476: "Everything it shows is also said in the parts."
`change_request.md` L10: "what the server does not give is never shown as empty or as a guess"

DESIGN.md gives the running ball one duty, to locate running work. CP-473 draws the ball whenever a stone is drawn, whether or not anything is running. SDD § 6 S-1 admits a header that does not read "Walk running" (`docs/SDD.md` L326: "The header and the window title read "Walk running" or "State cannot be shown yet""). A stone may then be drawn with no step running, and a hopping ball on it would show running work the parts do not say. That breaks UX-A12 and the request's guardrail. Gap 1's reason (L293–L298) says the ball "stands for a fact a part shows". That holds only when the ball's stone is a running step, and CP-473 does not require it.

## Not checkable

### 9. Text contrast "at every moment of every effect"

`change_spec.md` L146–L147: "Every line of text keeps a contrast of at least 4.5 to 1 against what is behind it at every moment of every effect, clouds and turn included"
`docs/UXD.md` L466: "Text over the scene holds these ratios against the lightest and the darkest colour the scene reaches behind it, at any moment"

As written, CP-489 asks for a measurement at every moment of motions that last up to 60 seconds and never end. No test can sample every moment, and the rule names nothing it measures against except "what is behind it" at that moment. UXD's own wording gives a measure a test can take, the lightest and the darkest colour the scene reaches behind the text. CP-489 leaves that out, so the rule names no observable result that shows it met or broken.
