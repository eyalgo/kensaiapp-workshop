# Spec review: 2026-12-26_keep-finished-steps-as-blue-stones

Read at 38e34cc0.

**Read:** `change_request.md`, `change_spec.md`, `deferred_decisions.md`, `project.md`, `docs/CONTENT.md`, `docs/DESIGN.md`, `docs/PRD.md`, `docs/SDD.md`, `docs/SRS.md`, `docs/UXD.md`, `docs/architecture_decisions.md`, `docs/code-quality.md`, `docs/fdr.md`, `docs/fdr_decisions.md`, `docs/nfdr.md`, `docs/threats.md`, `docs/adr/0001-build-a-rust-core-and-a-web-surface-in-a-tauri-window.md`, `docs/adr/0002-reach-kensaiapp-only-as-a-client-of-the-journey-server.md`, `docs/adr/0003-run-one-journey-server-for-each-kensaiapp-core-in-use.md`, `docs/adr/0004-keep-every-rule-in-the-core-and-let-the-surface-only-draw.md`, `docs/adr/0005-follow-the-journey-by-asking-the-server-again-on-a-short-interval.md`, `docs/adr/0006-draw-the-scene-and-its-motion-in-the-page-with-css.md`, `docs/adr/0007-write-the-surface-in-typescript-with-no-component-framework.md`, `docs/adr/0008-split-the-code-into-two-rust-crates-and-one-web-package.md`, `docs/adr/0009-reach-the-real-core-in-tests-through-a-bridge-built-only-for-tests.md`, `docs/adr/0010-find-each-instances-core-in-kensaiapps-own-order.md`, `docs/adr/README.md`

**Spec digest:** 18ba1792559e78de

**Findings:** 4

## Coverage map

### The request

- `change_request.md` L12: "ka-desk keeps the steps of the change in flight that it has seen running" → CP-676, `change_spec.md` L40: "ka-desk keeps the steps of one named change, for the open project, in memory only."
- `change_request.md` L12: "a blue stone on the path in the scene" → CP-678, `change_spec.md` L50: "Each done step is **one stone** on the path, however many runs it had. A done stone is blue, in the design language's colour for completed steps"
- `change_request.md` L12: "and the word `done` beside that step in the parts" → CP-684, `change_spec.md` L67: "The line reads `Step: {step name}`, with the word `done` beside it as that line's state word"
- `change_request.md` L12: "Follow that rule as written, all of it: a step is `done` only when an answer since the project was opened gave it running, and a later answer for the same change gives a step that was not given beside it and gives no entry for the first step." → CP-672, `change_spec.md` L24–L25: "an answer taken since this project was opened gave an entry for the step, for that change; and" / "a later answer for the same change gives no entry for the step, and gives at least one step that was not given in the most recent answer that gave the step an entry." "Beside it" reads two ways: given in the same answer as the step, or given in any answer that gave the step. The spec carries the first, against the most recent such answer (Locked Answers Gap 1, L194–L197). "A later answer" also reads two ways: the next answer, or any later answer. The spec carries the second (L27). See findings 1 and 2.
- `change_request.md` L12: "A step that is given again is running again." → CP-673, `change_spec.md` L30: "An answer that gives an entry for a done step makes it running again: it loses `done`, and is drawn and listed as a running step (CP-679)."
- `change_request.md` L12: "One of several parallel runs leaving while another is still given leaves the step running." → CP-673, `change_spec.md` L31: "While any entry for the step is given, the step is running, however many of its runs have left."
- `change_request.md` L12: "A walk that halted or ended with no step taking its place says only that the information is no longer given." → CP-673, `change_spec.md` L29: "That covers an answer with no steps at all, and an answer whose change has halted or ended. The step's stone and its line leave at once, and *Running now* says only that something shown there is no longer given". See finding 1.
- `change_request.md` L12: "A step from before the project was opened, or still to come, is neither drawn nor given a word" → CP-674, `change_spec.md` L32: "ka-desk shows no stone and no line for a step that no answer since this project was opened has given an entry for, whether it ran before the project was opened or is still to come." See finding 2.
- `change_request.md` L12: "and the last step of a change is never called done." → CP-674, `change_spec.md` L32: "As a result, the last step a change gives is never called done"; Out of Scope, `change_spec.md` L184: "The last step of a change is never called done (CP-674)."
- `change_request.md` L12: "The running step's stone stays white with its hopping ball." → CP-679, `change_spec.md` L51: "A running step's stone stays as it is today: one stone for each entry the answer gives, light (`{colors.paper}`) with an ink ring, and a ball that hops on it." The request's "white" is read as "as it is today".
- `change_request.md` L12: "The kept stones go when the change in flight is another one" → CP-676, `change_spec.md` L41: "**They go when:** an answer names a different change as running; another project is opened; or ka-desk quits."
- `change_request.md` L12: "and nothing is kept between launches." → CP-676, `change_spec.md` L43: "keeps nothing of them between launches"; Out of Scope, `change_spec.md` L187: "Nothing is saved to the settings file".
- `change_request.md` L12: "What the scene shows, the parts say in words too (UX-A12)." → CP-685, `change_spec.md` L71: "*Running now* lists the change's step lines in the order of its stones, nearest first (CP-680), so the parts say what the scene shows (UX-A12)."; CP-683, `change_spec.md` L62: "The word `done` for it is in *Running now* (CP-684)".
- `change_request.md` L14: "Nothing on the screen asks for a move or sends an answer" → CP-690, `change_spec.md` L86: "nothing this change draws asks for a move or sends an answer;" See finding 4.
- `change_request.md` L14: "and the app writes no journey file." → CP-690, `change_spec.md` L87: "ka-desk writes no journey file;"
- `change_request.md` L14: "No state is judged from a folder's files." → CP-690, `change_spec.md` L88: "no state is judged from a folder's files (`fdr.md` R-41, R-49, PD-1, PD-3);"
- `change_request.md` L14: "What the server does not give is never shown as empty or as a guess" → CP-675, `change_spec.md` L33: "Nothing but an answer that meets CP-672 turns a step done, and nothing else counts as evidence for it"; CP-677, `change_spec.md` L46: "Kept steps are drawn only while the answer held now gives the same named change as running."
- `change_request.md` L14: "an old reading kept after the server is lost never turns a step done" → CP-675, `change_spec.md` L34: "an old reading kept after the journey server is lost"; CP-689, `change_spec.md` L81: "No step turns done until an answer comes again (CP-675)."
- `change_request.md` L14: "and the step's place in the chain still says it cannot be shown yet" → CP-684, `change_spec.md` L69: "It keeps the line `Its place in the chain can't be shown yet.` under it, as every step line does (SDD RN-21)."; CP-690, `change_spec.md` L89.
- `change_request.md` L14: "Both panel columns stay straight" → CP-690, `change_spec.md` L90: "both panel columns still stand straight."
- `change_request.md` L14: "and the scene keeps covering every edge of the window." → CP-690, `change_spec.md` L90: "the scene still covers every edge of the window"
- `change_request.md` L14: "Pause and macOS reduced motion still stop all motion with every word kept." → CP-688, `change_spec.md` L80: "With "Pause motion" on, or with macOS's reduced-motion setting on, no stone moves and no animation runs. A step that turns done still turns blue in the scene, and its line still shows `done` and its mark, both with no movement"; CP-693, `change_spec.md` L96.
- `change_request.md` L14: "Every committed Behave scenario still passes at the close." → CP-699, `change_spec.md` L105: "At the close, every committed Behave scenario passes ... No scenario is deleted or skipped, and no clause is loosened (NFDR QC-45)." The sentence reads two ways: every scenario committed when the change opens passes unchanged, or every scenario committed at the close passes. The spec carries the second, and replaces five clauses with assertions it calls at least as strict (Locked Answers Gap 11, L227–L235).
- `change_request.md` L16: "the acceptance boundary is UX-F2 steps 3 and 4 for steps ka-desk saw, under `CONTENT.md`'s *A kept step* rule" → CP-698, `change_spec.md` L104: "**Layer 7** (Behave, `.behave/`): UX-F2 steps 3 and 4 for kept steps, through the browser way in."
- `change_request.md` L16: "drawn in the scene and said in the parts together" → CP-678, CP-684, and CP-696, `change_spec.md` L99: "A done stone and its line appear in the same view as the answer that makes the step done."
- `change_request.md` L16: "The owner's real-Mac sign-off stays with the station after it." → Out of Scope, `change_spec.md` L188: "The owner's real-Mac visual sign-off stays with the station after this one, not this change".
- `change_request.md` L22: "the scene keeps a blue stone for each step of the change in flight that ka-desk saw running and the walk has gone past, and the parts show `done` beside that step" → CP-672, CP-678, CP-684 (as above).
- `change_request.md` L22: "The spec names the exact ones." → Locked Answers Gap 11, `change_spec.md` L230–L251: five Behave clauses, twelve Rust tests by name, and "Not changed by this" for the scene, running-part and web tests the request named.

### The records

- `docs/CONTENT.md` L227: "ka-desk received an answer, since this project was opened, that gave the step as running." → CP-672, `change_spec.md` L24: "an answer taken since this project was opened gave an entry for the step, for that change". See finding 2.
- `docs/CONTENT.md` L228: "A later answer for the same change gives a step that was not given beside it, and gives no entry for the first step." → CP-672, `change_spec.md` L25 (as above).
- `docs/CONTENT.md` L229: "Never say passed, approved, succeeded, merged, or when the step ended. Any age on it counts from when ka-desk first showed the step as done" → CP-684, `change_spec.md` L68: "No line says the step passed, was approved, succeeded or merged, or when it ended"; CP-685, `change_spec.md` L74: "Each age counts from the view that first showed that difference".
- `docs/CONTENT.md` L230: "An old reading kept after the server is lost never turns a step done." → CP-675, `change_spec.md` L34.
- `docs/CONTENT.md` L234: "The walk halted or ended and no step takes its place: say only that the information is no longer given." → CP-673, `change_spec.md` L29. See finding 1.
- `docs/CONTENT.md` L235–L237: given again, parallel runs, before opening or still to come → CP-673, `change_spec.md` L30–L31; CP-674, `change_spec.md` L32.
- `docs/CONTENT.md` L239: "Named limit: this rule never calls the last step of a change done" → CP-674, `change_spec.md` L32.
- `docs/CONTENT.md` L225: "A running change's earlier steps keep a word beside their stone (`UXD.md` UX-F2 step 3, UX-A12)." → CP-683, `change_spec.md` L62: "It carries no word for a done stone. The word `done` for it is in *Running now* (CP-684)". "Beside their stone" reads two ways: a word drawn next to the stone in the scene, or a word that goes with the stone, said in the parts. The spec carries the second, as the request does ("the word `done` beside that step in the parts", `change_request.md` L12), and the line itself cites UX-F2 step 3, a list in a part, and UX-A12, which puts the scene's words in the parts (Locked Answers Gap 7, L216–L218).
- `docs/UXD.md` L174: "Each step carries its state as a word: done, running, waiting on you, or not reached." → `done` carried by CP-684; the other words and the step list's part parked, Out of Scope, `change_spec.md` L181–L182, and `deferred_decisions.md`.
- `docs/UXD.md` L175: "The done ones are blue, the running one carries a hopping ball, and the rest are not reached yet." → CP-678, CP-679, `change_spec.md` L50–L51; steps not reached, Out of Scope, `change_spec.md` L183.
- `docs/UXD.md` L176: "When the run moves to the next step, the step's state changes with a movement in the list and in the scene." → CP-681, `change_spec.md` L60: "The movement that marks the change is its line's mark in *Running now* ... a newly given step's stone, and a step given again, move once". The movement in the scene reads two ways: the stone of the step that turned done moves, or the scene moves by the new step's stone. The spec carries the second (Locked Answers Gap 6, L212–L215).
- `docs/UXD.md` L442 (UX-I8): "It is also marked in words beside the item, such as "Done 2 min ago" or "New · just now". The word stays after the movement ends, until that item changes again or the owner switches project." → CP-685, `change_spec.md` L72–L74. See finding 3.
- `docs/UXD.md` L466 (UX-A2): "the shapes that carry a step's state hold 3 to 1 (1.4.11)" → CP-682, `change_spec.md` L61.
- `docs/UXD.md` L467 (UX-A3): "A colour never carries a meaning alone; its word is beside it (1.4.1). This covers ... the blue of done and running" → CP-683, CP-684, `change_spec.md` L62, L67.
- `docs/UXD.md` L473 (UX-A9): "Not announced: a running step's progress" → CP-686, `change_spec.md` L75.
- `docs/UXD.md` L476 (UX-A12): "The scene is hidden from assistive technology, and it is not focusable. Everything it shows is also said in the parts." → CP-683, `change_spec.md` L62; CP-685, `change_spec.md` L71.
- `docs/DESIGN.md` L285: "Ordinary work | {colors.primary} | Running and completed steps" → CP-678, `change_spec.md` L50.
- `docs/DESIGN.md` L187–L189: "chip-done: backgroundColor: "{colors.white}" textColor: "{colors.primary}"" → CP-684, `change_spec.md` L67: "on the design language's done state chip (`DESIGN.md` § Components, *State chip*, `{components.chip-done}`".
- `docs/DESIGN.md` L560: "Required state information is also in the reading panels." → CP-683, `change_spec.md` L62.
- `docs/fdr.md` L211 (R-57): "With motion on, a change of state must be shown as a movement, never as a silent redraw." → CP-681, `change_spec.md` L60.
- `docs/fdr.md` L214–L216 (R-59 to R-61) → CP-688, `change_spec.md` L80.
- `docs/fdr.md` L222 (R-63): "Text must keep a contrast of at least 4.5 to 1 against what is behind it." → CP-687, `change_spec.md` L76.
- `docs/fdr.md` L193 (R-50): "keep the last reading visible, marked as old" → CP-689, `change_spec.md` L81.
- `docs/fdr.md` L186 (R-111) and L187 (R-123) → CP-675, `change_spec.md` L35–L36.
- `docs/fdr.md` L83 (R-13), L185 (R-49), L173 (R-90); `docs/SDD.md` L147: "Persist only instance folder entries, optional chosen cores and last-open instance/project." → CP-676, `change_spec.md` L43.
- `docs/fdr.md` L240 (PD-1), L242 (PD-3), L166 (R-41) → CP-690, `change_spec.md` L88.
- `docs/fdr.md` L246 (PD-7), the owner's visual sign-off → Out of Scope, `change_spec.md` L188.
- `docs/SDD.md` L550 (RN-21): "S-1 asks only that the step's place in the chain says it cannot be shown yet, until the journey server gives a chain" → CP-684, CP-690, `change_spec.md` L69, L89.
- `docs/nfdr.md` L69 (QC-2): "the surface draws them in the order given, without sorting, filtering or deriving" → CP-691, `change_spec.md` L94.
- `docs/adr/0004-keep-every-rule-in-the-core-and-let-the-surface-only-draw.md` L17: "Every rule about what ka-desk shows lives in the Rust core." → CP-691, `change_spec.md` L94.
- `docs/nfdr.md` L185 (QC-11): "`ka-desk-core` reaches no process, network, file, environment variable or clock" → CP-692, `change_spec.md` L95.
- `docs/nfdr.md` L214 (QC-13): "every animation is started through `web/src/motion/` ... With either on, no animation runs" → CP-693, `change_spec.md` L96.
- `docs/nfdr.md` L279 (QC-18): "reaches the page as text only. No module in `web/src/` uses `innerHTML`" → CP-694, `change_spec.md` L97.
- `docs/nfdr.md` L427 (QC-31): "ka-desk holds no personal data. — *verified by:* named review gate at `development-specs` and `development-design`" → CP-695, `change_spec.md` L98.
- `docs/nfdr.md` L434 (QC-32): "A change to a journey file appears on the screen within 2 seconds of the file changing" → CP-696, `change_spec.md` L99.
- `docs/nfdr.md` L149 (QC-47): "each such unit's public items are held in a list its architecture test keeps" → CP-697, `change_spec.md` L100.
- `docs/nfdr.md` L609 (QC-45): "runs the applicable automated test layers in § 9 ... including Behave scenarios and `pnpm --dir web exec playwright test tests/e2e/look-and-read.spec.ts`" → CP-699, `change_spec.md` L105.
- `docs/nfdr.md` L638 (§ 9, Test strategy) → CP-698, `change_spec.md` L101–L104.

## Not carried

None.

## Contradicted

### 1. A done step that an answer with nothing new follows is both done and not done

`change_spec.md` L25–L27: "a later answer for the same change gives no entry for the step, and gives at least one step that was not given in the most recent answer that gave the step an entry." / ""A later answer" means any later answer while the kept steps last (CP-676), not only the next one."
`change_spec.md` L29: "A later answer gives no entry for the step, and every step it gives was in the most recent answer that gave the step an entry. That covers an answer with no steps at all, and an answer whose change has halted or ended. The step's stone and its line leave at once"
`docs/CONTENT.md` L234: "The walk halted or ended and no step takes its place: say only that the information is no longer given."

Take `{plan}`, then `{review}`, then `{}`. At the second answer, CP-672 makes `plan` done. At the third answer, CP-672 still holds, because it asks only that some later answer met item 2, and the second answer did. CP-673 also holds at the third answer, because `{}` gives no entry for `plan` and every step it gives (none) was in `{plan}`, so `plan` is "not done" and its stone and line leave. The spec states both outcomes for the same step after the same answers, and says nothing about which one governs once a step has turned done. The same clash runs the other way in the Example row at L120: at the second answer `review` meets CP-673 and its stone leaves, and at the third it meets CP-672 and comes back done. The row shows that a later CP-672 answer overrides an earlier CP-673 one, but no rule says whether a later CP-673 answer overrides an earlier CP-672 one. A build could keep `plan` blue or remove it, and both would follow a rule of the spec.

### 2. "Since this project was opened" excludes the steps the spec keeps through a reopening

`change_spec.md` L32: "ka-desk shows no stone and no line for a step that no answer since this project was opened has given an entry for"
`change_spec.md` L42: "**They stay through:** the same project opened again with no other project opened in between"
`change_spec.md` L130: "`plan` is done, and the owner opens the same project again from the header | `plan`'s blue stone and its `done` line are still drawn"
`docs/CONTENT.md` L227: "ka-desk received an answer, since this project was opened, that gave the step as running."

When the owner opens the same project again, the answer that gave `plan` came before that opening. CP-674 then forbids a stone and a line for `plan`, and CP-672 item 1 (L24, "an answer taken since this project was opened") no longer holds for it. CP-676 and the row at L130 keep `plan` drawn as done. The spec never says that opening the same project again leaves "this project was opened" at the earlier opening, and its own CP-675 (L36) counts "an earlier opening" as a separate opening whose answers are not evidence. The reason Locked Answers Gap 2 gives (L200, "ka-desk did take those answers while this project was open, so `CONTENT.md`'s evidence holds") reads "since this project was opened" as "while this project was open", which is not what `CONTENT.md` L227 or the spec's L24 and L32 say. So the spec's rules disagree about every step kept through a reopening.

### 3. The spec narrows the screen-wide promise that nothing asks for a move

`change_spec.md` L86: "nothing this change draws asks for a move or sends an answer;"
`change_request.md` L14: "These must not be weakened. Nothing on the screen asks for a move or sends an answer, and the app writes no journey file."

The request lists this among what must not be weakened, and its scope is the whole screen. The spec's statement covers only what this change draws. As written, the spec does not keep the request's promise for anything else on the screen. That is the request's sentence with its own scope dropped.

## Not checkable

### 4. The mark on a step line that left and comes back as done is not decided

`change_spec.md` L72–L73: "A step line shown for the first time carries the mark `New · {age}`." / "A step line already shown whose step turns done, or turns running again, carries the mark `Updated · {age}`."
`change_spec.md` L120: "Opened on `{plan, review}`, then `{plan}`, then `{close}` | At the third answer `plan` is done. `review` is done too"
`docs/UXD.md` L442: "It is also marked in words beside the item, such as "Done 2 min ago" or "New · just now"."

In the row at L120, `review`'s line is shown at the first answer and leaves at the second, under CP-673 (L29, "The step's stone and its line leave at once"). At the third answer it comes back as a done line. It is not shown for the first time, so `New` does not plainly apply. It is not an "already shown" line in the view before, because it had left, so `Updated` does not plainly apply either. The row names no mark for it. A test of that view cannot be held to either mark, because neither clause of CP-685 decides which one the line carries.
