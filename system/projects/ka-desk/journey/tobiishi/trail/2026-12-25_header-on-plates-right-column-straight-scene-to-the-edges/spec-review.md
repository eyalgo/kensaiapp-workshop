# Spec review: 2026-12-25_header-on-plates-right-column-straight-scene-to-the-edges

Read at 9aeffb9b.

**Read:** `change_request.md`, `change_spec.md`, `project.md`, `docs/CONTENT.md`, `docs/DESIGN.md`, `docs/PRD.md`, `docs/SDD.md`, `docs/SRS.md`, `docs/UXD.md`, `docs/architecture_decisions.md`, `docs/code-quality.md`, `docs/fdr.md`, `docs/fdr_decisions.md`, `docs/nfdr.md`, `docs/threats.md`, `docs/adr/0001-build-a-rust-core-and-a-web-surface-in-a-tauri-window.md`, `docs/adr/0002-reach-kensaiapp-only-as-a-client-of-the-journey-server.md`, `docs/adr/0003-run-one-journey-server-for-each-kensaiapp-core-in-use.md`, `docs/adr/0004-keep-every-rule-in-the-core-and-let-the-surface-only-draw.md`, `docs/adr/0005-follow-the-journey-by-asking-the-server-again-on-a-short-interval.md`, `docs/adr/0006-draw-the-scene-and-its-motion-in-the-page-with-css.md`, `docs/adr/0007-write-the-surface-in-typescript-with-no-component-framework.md`, `docs/adr/0008-split-the-code-into-two-rust-crates-and-one-web-package.md`, `docs/adr/0009-reach-the-real-core-in-tests-through-a-bridge-built-only-for-tests.md`, `docs/adr/0010-find-each-instances-core-in-kensaiapps-own-order.md`, `docs/adr/README.md`

**Spec digest:** 75b889d9ea338193

**Findings:** 3

## Coverage map

### The request

- `change_request.md` L5: "Make the project view's frame look the way the owner's trial of 2026-12-25 asked for, as the design language now rules it." → Change Summary and Rules preamble, `change_spec.md` L35: "The design language this change builds to is `docs/DESIGN.md` version 10, which reads **Status: Draft**. It is built as it stands"
- `change_request.md` L7: "Take the opaque paper off `.header` and `.banner`" → CP-631, `change_spec.md` L39: "The header element and every element in it that is not a plate draw a fully transparent background."
- `change_request.md` L7: "The scene (sky, sun and turning rays) runs to the window's top edge behind the header." → CP-631, `change_spec.md` L39: "Where the screen draws the scene, the scene shows behind the header up to the window's top edge: its sky, and wherever they reach there, the sun and the turning rays." This part reads two ways: that the sun and the rays are to reach the top edge, or that whatever of the scene lies there shows to the edge. The spec carries the second, and CP-649, `change_spec.md` L71, keeps every object's place: "Its objects, their places relative to the window and their motion stay as `DESIGN.md` gives them". The request's own guardrail, `change_request.md` L13, also keeps "The scene's objects, their places and their motion".
- `change_request.md` L7: "On a screen with no scene, the window's sky ground does." → CP-631, `change_spec.md` L39: "Where the screen draws no scene, the window's sky ground (#DCE5FB) shows behind it."
- `change_request.md` L7: "Every word and control in the header stands on an opaque plate of its own with the 1.5px ink outline." → CP-632, `change_spec.md` L40: "Every header text, and every control in the header, stands on a plate inside the header."; plate defined at `change_spec.md` L35: "A **plate** is an element with a fully opaque background and a 1.5px solid ink border on all four sides."
- `change_request.md` L7: "The product name "KensaiApp" goes on the paper header-mark plate." → CP-633, `change_spec.md` L41: "The product name "KensaiApp" stands on the product-name plate, on every screen. As `DESIGN.md`'s `header-mark` component gives it: paper ground (#FBFBF6), ink words"
- `change_request.md` L7: "The instance and the project stay ordinary buttons, and the open project keeps the main control's 3px shadow." → CP-634, `change_spec.md` L42: "The instance button, the project button and the pause control are ordinary buttons." and "The open project's button keeps that 3px shadow, which is the main control's shadow". Whether the instance button keeps the 3px shadow too reads two ways (an ordinary button as today, or a button without the main control's shadow); the spec carries the first and records it as Locked Answers Gap 1, `change_spec.md` L178.
- `change_request.md` L7: "The state goes on a state chip: chip-waiting for a waiting count, chip-progress for "Walk running", and chip-ink for "Resting", "No journey yet", "Not read yet" and "State cannot be shown yet"." → CP-635, `change_spec.md` L43–L48: "The state stands on a state chip." and "Which kind a state is, is the core's to say."
- `change_request.md` L7: "The change mark with its age goes on a chip of its own, and that chip rises with the mark, so the words never leave their ground during the rise." → CP-637, `change_spec.md` L50: "When the mark is newly shown and rises (240ms, an 8px rise, then still), its chip rises with it, ground and outline included. At every moment of the rise the mark's words lie inside the chip's box."
- `change_request.md` L7: "The old mark goes on a chip of its own." → CP-638, `change_spec.md` L51: "The old mark ("Old") stands on a chip of its own, the plain chip of CP-637, after the change mark as today."
- `change_request.md` L7: "The pause control stays an ordinary button, and "Motion paused" and "Motion reduced by macOS" each go on a chip." → CP-634, `change_spec.md` L42, and CP-639, `change_spec.md` L52: ""Motion paused" and "Motion reduced by macOS" each stand on a chip of their own"
- `change_request.md` L7: "No separator character is drawn between plates." → CP-632, `change_spec.md` L40: "No character is drawn between plates: no "/", no "·", no other separator."
- `change_request.md` L7: "When the header wraps, each plate wraps whole, a long state wraps inside its own chip, and the ground shows only in the gaps." → CP-640, `change_spec.md` L53: "every plate in the header is drawn as one box and is never split across two rows. Inside the header, the ground shows only in the gaps between plates."; CP-636, `change_spec.md` L49: "A long state wraps inside its own chip."
- `change_request.md` L7: "The header stays above an open layer on every screen." → CP-642, `change_spec.md` L58: "The header stays above an open layer on every screen."
- `change_request.md` L7: "UX-A2's contrast holds at every moment" → CP-641, `change_spec.md` L54: "Every header text has a contrast of at least 4.5 to 1 against its own plate's ground." Carried for text only; the 3 to 1 bar UX-A2 sets for controls is finding 1.
- `change_request.md` L7: "No colour token is added." → CP-641, `change_spec.md` L54: "no colour is added to the palette"; Out of Scope, `change_spec.md` L170: "Any new colour or token in the palette."
- `change_request.md` L7: "If the tokens `header-mark` and `chip-ink` are not in the web build yet, take their values from `DESIGN.md`." → CP-633, `change_spec.md` L41: "As `DESIGN.md`'s `header-mark` component gives it"; CP-635, `change_spec.md` L46: "the ink chip, with a white (#FFFFFF) ground and ink words at weight 400"
- `change_request.md` L8: "Take the `rotateY(-5deg)` off `.part[data-part="stands"]`" → CP-645, `change_spec.md` L64: "At every window width, the right column's part, "Where it stands", has no turn."
- `change_request.md` L8: "The left column keeps its turn exactly as it is" → CP-646, `change_spec.md` L65: "The left column keeps its turn exactly as it is today."
- `change_request.md` L8: "This change must not decide that question." → CP-646, `change_spec.md` L65: "This change does not decide whether the left column stands straight."; Out of Scope, `change_spec.md` L165.
- `change_request.md` L9: "at any pointer position and the full 7-degree turn on either axis, at 1440 by 900 and at the narrow width, the scene covers the whole window, with no gap at any edge." → CP-647, `change_spec.md` L69: "The scene covers the whole window for every turn it can take toward the pointer." The narrow width reads as any narrow size; the spec carries 320 by 700 and records it as Locked Answers Gap 2, `change_spec.md` L179.
- `change_request.md` L9: "The scene still turns toward the pointer within DESIGN's bounds (line 399: at most 7 degrees on either axis, 300ms ease-out)" → CP-648, `change_spec.md` L70: "It follows the pointer, with at most 7 degrees on either axis and a 300ms ease-out."
- `change_request.md` L9: "the panels stay still under the pointer" → CP-648, `change_spec.md` L70: "The parts, the header, the header's buttons and the trail band do not move under the pointer."
- `change_request.md` L9: "pause and reduced motion still stop the turn" → CP-648, `change_spec.md` L70: "No turn starts while pause or macOS reduced motion is on, and either one cancels a turn under way"
- `change_request.md` L9: "That is one way to meet the rule, and the design step picks the way." → CP-649, `change_spec.md` L71: "This change does not fix which layers of the scene turn, or how the window stays covered while they do."; Out of Scope, `change_spec.md` L171.
- `change_request.md` L11: "They change to pin the left column turned toward the centre and the right column facing straight" → CP-656, `change_spec.md` L88–L89: "changes to pin the three left parts facing toward the centre, as today, and "Where it stands" facing straight, within 0.001 of zero across"
- `change_request.md` L11: "It changes to pin the header having no ground of its own while every word and control in it stands on an opaque, outlined plate." → CP-656, `change_spec.md` L90: "every header text stands on an opaque plate with the 1.5px ink outline"
- `change_request.md` L11: "Add a test that fails today and passes after part 3: the full turn toward a corner leaves no gap at any edge of the window." → CP-656, `change_spec.md` L92: "One new test fails at the base commit and passes after this change."
- `change_request.md` L11: "Measure it in the browser the e2e suite already runs, because jsdom lays nothing out." → CP-656, `change_spec.md` L92: "It runs in Chromium, the browser both the layer-4 and the layer-5 suites run." This reads two ways: the e2e suite itself, or the same browser at any layer that lays the page out. The spec carries the second and records it as Locked Answers Gap 5, `change_spec.md` L182.
- `change_request.md` L13: "nothing on the screen asks for a move or sends an answer, and the app writes no journey file" → CP-655, `change_spec.md` L83: "This change adds no control that asks for a move and no field that sends an answer. It writes no journey file"
- `change_request.md` L13: "no project list is worked out from folders, and no state is judged from a folder's files" → CP-655, `change_spec.md` L83: "works out no project list from folders, judges no state from a folder's files"
- `change_request.md` L13: "what the server does not give is never shown as empty or as a guess" → CP-655, `change_spec.md` L83: "shows nothing the journey server does not give as empty or as a guess"
- `change_request.md` L13: "the Behave layer stays in, so the close runs every committed Behave scenario through the test build" → CP-654, `change_spec.md` L79: "The Behave layer stays." and "the close runs every one of them through the test build"
- `change_request.md` L13: "The header's words (S-1's "Walk running" and "State cannot be shown yet", never "Resting" on the project view)" → CP-655, `change_spec.md` L83: "It changes none of the header's words" and "On the project view the header still reads "Walk running" or "State cannot be shown yet", and never "Resting" or "Not read yet""
- `change_request.md` L13: "the change marks and their ages, the old mark" → CP-655, `change_spec.md` L83: "the change marks and their ages, or the old mark"
- `change_request.md` L13: "focus order and the focus ring above depth (RN-13)" → CP-643, `change_spec.md` L59: "The header's controls keep their keyboard order and their focus ring."
- `change_request.md` L13: "pause and macOS reduced motion stopping every motion with every word kept" → CP-655, `change_spec.md` L83: "Pause and macOS reduced motion still stop every motion with every word kept"; CP-650, `change_spec.md` L75.
- `change_request.md` L13: "the reflow in a narrow window and at 200% text all stay as they are" → CP-644, `change_spec.md` L60: "At 320 CSS pixels wide and at 200% text, the header reflows with every plate"
- `change_request.md` L13: "The scene's objects, their places and their motion stay as `DESIGN.md` gives them." → CP-649, `change_spec.md` L71: "Its objects, their places relative to the window and their motion stay as `DESIGN.md` gives them"
- `change_request.md` L15: "the finished steps' blue stones" → Out of Scope, `change_spec.md` L166: "The finished steps' blue stones (UXD UX-F2 step 4)"
- `change_request.md` L15: "whether the left column stands straight, which waits on the owner" → Out of Scope, `change_spec.md` L165: "Whether the left panel column stands straight."
- `change_request.md` L15: "the owner's real-Mac sign-off" → Out of Scope, `change_spec.md` L167: "The owner's real-Mac sign-off of the look"

### The records

- `docs/DESIGN.md` L523: "**Header.** {components.header} has padding only, and no ground of its own" → CP-631, `change_spec.md` L39: "On every screen, the header has no ground of its own."
- `docs/DESIGN.md` L524: "Every word and control on it stands on an opaque" → CP-632, `change_spec.md` L40: "Every header text, and every control in the header, stands on a plate inside the header."
- `docs/DESIGN.md` L528: ""KensaiApp" on {components.header-mark}: a paper plate with control" → CP-633, `change_spec.md` L41: "9px corners, 9px padding above and below and 14px padding left and right, and the 1.5px ink outline"
- `docs/DESIGN.md` L530: "**The instance and the project.** Ordinary {components.button}s. The open project keeps the" → CP-634, `change_spec.md` L42: "The open project's button keeps that 3px shadow"
- `docs/DESIGN.md` L532: "**The state.** A state chip with an ink outline: {components.chip-waiting} for" → CP-635, `change_spec.md` L43: "The state stands on a state chip."
- `docs/DESIGN.md` L536: "**The marks beside the state.** The change mark with its age sits on a {components.chip} of its" → CP-637, `change_spec.md` L50; CP-638, `change_spec.md` L51
- `docs/DESIGN.md` L539: "**The pause control.** An ordinary {components.button}. "Motion paused" and "Motion reduced by" → CP-634, `change_spec.md` L42; CP-639, `change_spec.md` L52
- `docs/DESIGN.md` L542: "No separator character is drawn between plates; the gap between them separates them." → CP-632, `change_spec.md` L40: "The space between plates separates them."
- `docs/DESIGN.md` L544: "The header stays above an open layer (*Layer order*), on every screen (RN-15)." → CP-642, `change_spec.md` L58
- `docs/DESIGN.md` L403: "| Layer order | Scene, reading panels, open body layer, header, focus ring |" → CP-642, `change_spec.md` L58: "The layer order stays: scene, reading panels, open layer, header, focus ring"
- `docs/DESIGN.md` L399: "| Pointer turn | Maximum 7 degrees on either axis; 300ms ease-out following |" → CP-648, `change_spec.md` L70
- `docs/DESIGN.md` L400: "| Left panel column | Turn 5 degrees inward, at 1400px perspective, anchored to its outer edge |" → CP-646, `change_spec.md` L65: "turn 5 degrees inward toward the centre in 1400px perspective, anchored to their outer (left) edge"
- `docs/DESIGN.md` L401: "| Right panel column | No turn, at any window width |" → CP-645, `change_spec.md` L64: "At every window width, the right column's part, "Where it stands", has no turn."
- `docs/DESIGN.md` L405–L407: "Keep the foreground" / "panels stationary under pointer movement; only the scene turns. Clamp pointer turn before a" → CP-648, `change_spec.md` L70; CP-649, `change_spec.md` L71: "a scene label is still clamped before it could overlap a reading panel"
- `docs/DESIGN.md` L834: "Rendered contrast at the extremes remains required; palette arithmetic alone is not that check." → CP-641, `change_spec.md` L54, for text against its plate; not carried for control edges over the scene (finding 1)
- `docs/UXD.md` L466: "Text holds a contrast of at least 4.5 to 1, and large text at least 3 to 1 (WCAG 2.2, 1.4.3)." → CP-641, `change_spec.md` L54: "Every header text has a contrast of at least 4.5 to 1 against its own plate's ground."
- `docs/UXD.md` L466: "Controls, focus indicators and the shapes that carry a step's state hold 3 to 1 (1.4.11)." → not carried (finding 1)
- `docs/UXD.md` L412: ""KensaiApp / <instance> / <project>", then "<n> waiting on you", else "Walk running", else "Resting"" → contradicted by CP-632, `change_spec.md` L40 (finding 3)
- `docs/fdr.md` L246: "The UXD states the experience and the design language records the visual call, both from that baseline; neither departs from it without the owner's word." → contradicted by CP-645, `change_spec.md` L64 (finding 2)
- `docs/fdr.md` L378: "Any owner-approved departure from the approved look must enter the PRD before an FDR change is derived from it." → `change_spec.md`: no line names it (finding 2)
- `docs/nfdr.md` L214: "In the web surface, every animation is started through `web/src/motion/`" → CP-650, `change_spec.md` L75: "Every animation this change adds or alters is started through `web/src/motion/`"
- `docs/nfdr.md` L93: "The web package depends on no component framework and no 3D engine, and no module asks a" → CP-651, `change_spec.md` L76: "The web package gains no component framework and no 3D engine"
- `docs/nfdr.md` L279: "Text that comes from the journey — names, questions, reasons, paths, a launcher's output —" → CP-652, `change_spec.md` L77: "The header's text from the journey reaches the page as text only"
- `docs/nfdr.md` L461: "With no network, every part of the screen works, drawn in fallback typefaces" → CP-653, `change_spec.md` L78: "every screen the delivered workflows have is drawn in a typeface on the computer, with its header on plates"
- `docs/nfdr.md` L692: "**Behave:** behave" → CP-654, `change_spec.md` L79
- `docs/SDD.md` L210: "Keep the specification layer through Behave and the test bridge" → CP-654, `change_spec.md` L79
- `docs/SDD.md` L220: "Check the real initial window, large text and narrow reflow" → CP-644, `change_spec.md` L60
- `docs/adr/0004-keep-every-rule-in-the-core-and-let-the-surface-only-draw.md` L17: "Every rule about what ka-desk shows lives in the Rust core." → CP-635, `change_spec.md` L48: "Which kind a state is, is the core's to say."
- `docs/adr/0006-draw-the-scene-and-its-motion-in-the-page-with-css.md` L19: "The web surface draws the scene, its depth and its motion as page elements" → CP-651, `change_spec.md` L76: "The scene, the way it covers the window and its turn are drawn as page elements with CSS and the Web Animations API."

## Not carried

### 1. The 3 to 1 bar for the header's controls and plate edges over the moving scene

`change_request.md` L7: "UX-A2's contrast holds at every moment"
`docs/UXD.md` L466: "Controls, focus indicators and the shapes that carry a step's state hold 3 to 1 (1.4.11). Text over the scene holds these ratios against the lightest and the darkest colour the scene reaches behind it, at any moment"
`docs/DESIGN.md` L834: "Rendered contrast at the extremes remains required; palette arithmetic alone is not that check."
`change_spec.md` L54: "Every header text has a contrast of at least 4.5 to 1 against its own plate's ground." and "Every plate's outline is ink."

The request asks for UX-A2's contrast as a whole, at every moment. UX-A2 has two bars, and this change moves the header's controls off their paper strip and onto the moving scene. CP-641 states only the text bar, measured against the text's own plate, which the scene never reaches. For the controls and the plates, whose boundary now stands against the sky, the sun and the turning rays, the spec says only what colour their outline is. It sets no 3 to 1 bar for those edges against the scene, and DESIGN says the palette arithmetic behind "ink" is not the check. The nearest test words, Locked Answers Gap 9, `change_spec.md` L188, keep "3:1 for large text and control edges on every body" only if that test changes, and read a control's ground from its parent, not from the scene at its lightest and darkest. No rule says the header's control and plate edges hold 3 to 1 over the scene at every moment, so nothing stops a build that meets every CP rule and fails that bar.

## Contradicted

### 2. The right column's departure from the reference, against the FDR's bar on departures

`change_spec.md` L64: "At every window width, the right column's part, "Where it stands", has no turn."
`docs/fdr.md` L246: "The UXD states the experience and the design language records the visual call, both from that baseline; neither departs from it without the owner's word."
`docs/fdr.md` L378: "Any owner-approved departure from the approved look must enter the PRD before an FDR change is derived from it."
`docs/DESIGN.md` L803: "design language is the stand-in's answer, not the owner's"
`docs/DESIGN.md` L811: "on it. This departs from the approved reference screens and `tokens.css:43`, which turn both"

CP-645 builds a departure from the reference screens, which DESIGN itself names as one. The FDR fences the design language from departing from that baseline without the owner's word, and requires an owner-approved departure to enter the PRD first. DESIGN records the ruling behind RN-16 as the stand-in's answer, not the owner's, though its table row at L401 calls it "the owner's ruling", and no PRD line the spec cites carries it. The spec's check that no records defect exists, `change_spec.md` L158, read only UXD L57 and UX-A11 against RN-16: "Read UXD line 57 (the VARIANCE dial: "two columns of panels that turn toward the centre") and UX-A11 (line 475) against `DESIGN.md` RN-16". It did not hold RN-16 against FDR PD-7 or RN-33. So the spec builds a rule the FDR bars unless the owner's word stands behind it, without saying whether it does.

### 3. The "/" between the product name, the instance and the project, against UX-S2

`change_spec.md` L40: "No character is drawn between plates: no "/", no "·", no other separator."
`docs/UXD.md` L412: ""KensaiApp / <instance> / <project>", then "<n> waiting on you", else "Walk running", else "Resting""
`change_spec.md` L83: "It changes none of the header's words"

UX-S2 is the settled experience record of what the header shows on success, and it shows "/" between the product name, the instance and the project. CP-632 removes that "/" by name. DESIGN RN-15, `docs/DESIGN.md` L794–L797, reads the "/" as not one of the header's words and says those words (UX-S2) are unchanged, and the request's "No separator character is drawn between plates" follows DESIGN. But the UXD is unchanged, so after this change the header no longer shows what UX-S2 writes. CP-655 says the change alters none of the header's words while CP-632 takes out characters UX-S2 puts among them. The spec's records check at `change_spec.md` L158 did not read UX-S2, and the spec does not say which record governs.

## Not checkable

None.
