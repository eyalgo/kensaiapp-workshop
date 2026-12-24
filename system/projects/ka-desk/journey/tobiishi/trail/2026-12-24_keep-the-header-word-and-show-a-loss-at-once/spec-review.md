# Spec review: 2026-12-24_keep-the-header-word-and-show-a-loss-at-once

Read at a5273f01.

**Read:** `change_request.md`, `change_spec.md`, `project.md`, `docs/CONTENT.md`, `docs/DESIGN.md`, `docs/PRD.md`, `docs/SDD.md`, `docs/SRS.md`, `docs/UXD.md`, `docs/architecture_decisions.md`, `docs/code-quality.md`, `docs/fdr.md`, `docs/fdr_decisions.md`, `docs/nfdr.md`, `docs/threats.md`, `docs/adr/0001-build-a-rust-core-and-a-web-surface-in-a-tauri-window.md`, `docs/adr/0002-reach-kensaiapp-only-as-a-client-of-the-journey-server.md`, `docs/adr/0003-run-one-journey-server-for-each-kensaiapp-core-in-use.md`, `docs/adr/0004-keep-every-rule-in-the-core-and-let-the-surface-only-draw.md`, `docs/adr/0005-follow-the-journey-by-asking-the-server-again-on-a-short-interval.md`, `docs/adr/0006-draw-the-scene-and-its-motion-in-the-page-with-css.md`, `docs/adr/0007-write-the-surface-in-typescript-with-no-component-framework.md`, `docs/adr/0008-split-the-code-into-two-rust-crates-and-one-web-package.md`, `docs/adr/0009-reach-the-real-core-in-tests-through-a-bridge-built-only-for-tests.md`, `docs/adr/0010-find-each-instances-core-in-kensaiapps-own-order.md`, `docs/adr/README.md`

**Spec digest:** 0b814dd5b0c7b008

**Findings:** 3

## Coverage map

### The request

- `change_request.md` L12: "Neither adds a word: both use words the screen already has." → Out of Scope, `change_spec.md` L288: "**New words.** The request adds none, and every word this change shows is on the screen today."
- `change_request.md` L14: "The header and the window title keep "State cannot be shown yet" when the server is lost after `read_walk_states` was withdrawn." → CP-612, `change_spec.md` L71–L72: "the listing in force did not name `read_walk_states`, because it was withdrawn or was never listed since the project opened"; CP-613, `change_spec.md` L77–L78: "Throughout a loss, the window's title names the project and the words of CP-612 with the old mark"
- `change_request.md` L14: "a loss alone draws the held walk-states answer again, though it was not on screen just before the loss" (the defect to remove) → CP-612, `change_spec.md` L75–L76: "An answer of `read_walk_states` held from before a withdrawal is never drawn again in the header by the loss alone"
- `change_request.md` L14: "It must instead keep the words the header and the title showed when the server was lost, marked "Old"" → CP-612, `change_spec.md` L66–L67: "Throughout a loss, the header's state words are the words it read just before the loss began, with "Old" beside them"; CP-613, `change_spec.md` L77–L78 (as above). See finding 3 for the cases CP-612's list then rewrites.
- `change_request.md` L14: ""State cannot be shown yet" when `read_walk_states` was not offered at that moment" → CP-612, `change_spec.md` L71–L72 (as above)
- `change_request.md` L14: "the held answer's words ("Walk running" or "State cannot be shown yet") when it was" → CP-612, `change_spec.md` L69–L70: ""Walk running"** where, at that moment, the listing in force named `read_walk_states` and its held answer read at least one walk as running"; `change_spec.md` L73: "it was named and had not answered; or its held answer reads no walk as running"
- `change_request.md` L14: "When the server answers again the header follows the readings as it does today." → CP-614, `change_spec.md` L83–L84: "When the server answers again, the header and the title follow the readings and the listing as today."
- `change_request.md` L14: "*Running now* keeps its sealed rule (CP-114 of `2026-12-09_keep-the-project-view-truthful`, CP-91) and is not changed, even where it then reads differently from the header in the same view." → CP-619, `change_spec.md` L126–L129: "*Running now*, *Where the project stands* and *What was walked* keep their held readings while lost, marked "Old" with the time read … This holds even where *Running now* then reads a walk as running beside a header reading "State cannot be shown yet""; Out of Scope, `change_spec.md` L286: "**Making *Running now* agree with the header while lost.**"
- `change_request.md` L15: "When the lost core is the open project's core, the open project must be marked lost in the same step, so the view drawn right after it shows every held reading marked old and the lost line, exactly as a loss found by the follow loop does (CP-91)." → CP-616, `change_spec.md` L93–L96: "When an opening's `read_journey` meets the server lost, and a project is open whose core is the core that opening reads, the open project counts as lost in that same step. … The first view drawn after the step shows everything CP-91 lists for a loss, with no tick of the follow loop between"
- `change_request.md` L15: "A loss of another instance's core leaves the open project as it is." Two readings: (a) a loss on a core other than the open project's core; (b) a loss met by an opening of another instance, whatever its core. The spec carries (a): CP-617, `change_spec.md` L108: "An opening whose reading is lost on any other core leaves the open project as it is", and `change_spec.md` L106–L107: "including where the opening names a project of another instance that reads the same core"
- `change_request.md` L15: "Losing the server during an opening still opens nothing" → CP-618, `change_spec.md` L113: "it opens nothing;"
- `change_request.md` L15: "and keeps the opening's own refusal and retry behaviour as it is." → CP-618, `change_spec.md` L115: ""Open the project" is withdrawn with today's words" and `change_spec.md` L119: "ka-desk tries the server again as it does today."
- `change_request.md` L17: "core unit tests over fake ports for both" → CP-621, `change_spec.md` L148: "Unit tests under `cargo test -p ka-desk-core` cover CP-612 to CP-618 over the core's fake ports."
- `change_request.md` L17: "each red on `main`". Two readings: (a) one red case for each part, as L29 reads "the two red unit cases above (one per part)"; (b) every case named. The spec carries (a): CP-621, `change_spec.md` L151–L152: "each of the first four is red at the base"
- `change_request.md` L17: "(1) running walk held, `read_walk_states` withdrawn, then lost: header and title read "State cannot be shown yet" with "Old"" → CP-621, `change_spec.md` L153–L155: "A walk is held as running, `read_walk_states` is withdrawn, then the server is lost. The header reads "State cannot be shown yet" with "Old", and the title reads "tracker18 — State cannot be shown yet · Old"."
- `change_request.md` L17: "and the same with `read_walk_states` still offered at the loss: "Walk running" with "Old"" → CP-621, `change_spec.md` L164–L166: "With `read_walk_states` still listed at the loss and a walk held as running, the header reads "Walk running" with "Old""
- `change_request.md` L17: "(2) an open project, an opening of a project on the same core whose read is lost: right after that step, with no tick, the open project's view carries "Old" and the lost line" → CP-621, `change_spec.md` L156–L158: "A project is open, and an opening of a project on the same core has its `read_journey` lost. In the view drawn right after that step, with no tick, the open project carries the "Old" mark and the lost line."
- `change_request.md` L17: "with the opening on another instance's core, it does not." → CP-621, `change_spec.md` L172–L173: "An opening lost on another core leaves the open project with no "Old" and no lost line." (reading (a) above)
- `change_request.md` L17: "A Behave scenario through the test build for (1)" → CP-622, `change_spec.md` L176–L177: "A Behave scenario through the test build covers CP-612 and CP-613 as the owner sees them."
- `change_request.md` L19: "the standing mark keys and their independent ages" → CP-619, `change_spec.md` L133: "The standing marks keep their keys and their independent ages."
- `change_request.md` L19: "the header's withdraw/return mark the last unit added" → CP-619, `change_spec.md` L130–L132: "No header mark is drawn while lost (CP-509, CP-595). A mark still standing is drawn again with its age when the server answers again."
- `change_request.md` L19: "nothing on the screen asks for a move or sends an answer" → CP-619, `change_spec.md` L137–L138: "Nothing on the screen asks for a move or sends an answer"
- `change_request.md` L19: "the app writes no journey file" → CP-619, `change_spec.md` L138: "ka-desk writes no file inside a journey folder"
- `change_request.md` L19: "what the server does not give is never shown as empty or as a guess" → CP-615, `change_spec.md` L88–L89: "They never come from a reading the listing in force did not name then"; CP-616, `change_spec.md` L99–L100: "every part that never had a reading saying the journey server cannot be reached"
- `change_request.md` L19: "a reading's change appears within 2 seconds" → CP-626, `change_spec.md` L207: "The committed timing tests at both sizes that NFDR QC-32 names pass with every assertion unchanged."
- `change_request.md` L19: "with no reload" → CP-626, `change_spec.md` L207 (as above), through the tests of NFDR QC-32, whose obligation reads "with no reload" (`nfdr.md` L435)
- `change_request.md` L19: "no focus moved" → not carried (finding 1)
- `change_request.md` L19: "the header and title never read "Resting" or "Not read yet" here." → CP-615, `change_spec.md` L86–L87: "Throughout a loss the header and the title never read "Resting", "Not read yet", "No journey yet" or "<n> waiting on you"". See finding 3 for the two words it adds.
- `change_request.md` L21: "Out of this change, and still the station's own: item 8's narrow and 200% reflow and offline typefaces, the rule-discrimination evidence for the ledger and line-rise rules, QC-36's warn lines, the motion assembly in `web/src/motion/index.ts`, the two motion-rule tests, the owner's panel remarks and the real-Mac sign-off." → Out of Scope, `change_spec.md` L292–L296: "**The station's other work.** This covers each item the request names: item 8's narrow and 200% reflow and offline typefaces, the rule-discrimination evidence for the ledger and line-rise rules, QC-36's warn lines, the motion assembly in `web/src/motion/index.ts`, the two motion-rule tests, the owner's panel remarks and the real-Mac sign-off."
- `change_request.md` L25–L26: "**Category:** bug" and "**Behaviour:** changing" → `change_spec.md` L4–L5: "**Category:** bug" and "**Behaviour:** changing"

### The records

- `fdr.md` L139: "With an old reading of the project on screen (R-50), the header must keep that reading's state words, marked as old. It must not fall back to "Not read yet"." → CP-612, `change_spec.md` L66–L67 (as above), for the walk-states words; contradicted for "No journey yet" and "<n> waiting on you" (finding 3)
- `srs.md`'s FR-32, `SRS.md` L131: "With an old reading of the project on screen (FR-53), the header keeps that reading's word, marked old, and never falls back to "Not read yet"." → as the row above (finding 3)
- `SRS.md` L297 (AC-21): "With the server stopped after a reading, it keeps that reading's word marked old and does not read "Not read yet"." → as the row above (finding 3)
- `UXD.md` L412 (UX-S2): "The reading is old: the state words keep their value with "old" beside them." → as the row above (finding 3)
- `UXD.md` L456 (UX-I17): "If the server then stops, the header keeps that word marked old, as for every word (UX-S2), and never falls back to "Not read yet"" → CP-612, `change_spec.md` L66–L68, which cites it; contradicted for the words outside the walk-states case (finding 3)
- `fdr.md` L141 (R-104): "While the journey server does not give one or more of the kinds of waiting item R-27 counts, the header must never read "Resting"." → CP-615, `change_spec.md` L86–L87 (as above)
- `UXD.md` L457 (UX-I18): "Its state takes the header's words in every case UX-I17 names" → CP-613, `change_spec.md` L77–L80: "the window's title names the project and the words of CP-612 with the old mark, in today's two forms"
- `fdr.md` L193 (R-50): "When the journey server cannot be reached, the screen must say so and keep the last reading visible, marked as old." → CP-616, `change_spec.md` L97–L100: "the lost line under the header, naming the open project's instance and when the screen was last read; every held reading marked "Old" with the time it was read"
- `UXD.md` L389–L391 (UX-F9 steps 1–2): "A line under the header says ka-desk cannot reach KensaiApp's journey server for this instance, and shows when the screen was last read." and "Every part keeps the last reading, and each carries the word "old" with that time." → CP-616, `change_spec.md` L97–L100 (as above)
- `UXD.md` L397–L398 (UX-F9 step 5): "When the server answers again, the line goes with a movement and the words "Reading again"" → CP-616, `change_spec.md` L104–L105: "That loss ends the same way a loss found by the follow loop ends: at the first usable answer, with "Reading again" shown"
- `UXD.md` L473 (UX-A9): "losing and regaining the journey server" (announced) → CP-616, `change_spec.md` L103–L104: "The lost line's appearance is announced to assistive technology as it is for any loss", and L104 "the same way a loss found by the follow loop ends"
- `PRD.md` L390–L391: "the screen says so, keeps the last reading visible and marked as old, and offers no move and no answer until the server answers again" → CP-616, `change_spec.md` L96–L100; CP-619, `change_spec.md` L137–L138
- `fdr.md` L194 (R-51): "While the journey server cannot be reached, no move and no answer may be offered." → CP-618, `change_spec.md` L115: ""Open the project" is withdrawn with today's words"; CP-619, `change_spec.md` L137
- `UXD.md` L295–L296 (UX-F5): "The server cannot be reached: "Open the project" is withdrawn with the reason, and the text stays (UX-I9)." → CP-618, `change_spec.md` L114–L117: "the "Project name" field keeps the typed name; "Open the project" is withdrawn with today's words"
- `fdr.md` L185 (R-49): "ka-desk must never write a file inside a journey folder." → CP-619, `change_spec.md` L138 (as above)
- `UXD.md` L445 (UX-I11): "A new reading never moves keyboard focus, never clears an answer field, and never scrolls the screen." → not carried (finding 1)
- `fdr.md` L187 (R-123): "A late server reply must never replace a different project's display or restore an action that a later reading withdrew." → not carried (finding 2)
- `SDD.md` L163: "Tag requests with connection and project generations; late responses cannot repaint a different project or revive withdrawn actions." → not carried (finding 2)
- `SDD.md` L167: "On process loss, mark its projects' retained readings old, withdraw actions and keep the window responsive." → CP-616, `change_spec.md` L93–L95; CP-617, `change_spec.md` L106–L107
- `nfdr.md` L447–L451 (QC-33): "the core keeps the last reading of each instance on that core, marks it old … Instances on another core are not touched." → CP-617, `change_spec.md` L106–L111: "The open project counts as lost by CP-616 wherever its core is the core the opening reads … An opening whose reading is lost on any other core leaves the open project as it is"
- `nfdr.md` L452–L453 (QC-33, verified by): "test layer 1, the domain's tests of the old-reading state" → CP-621, `change_spec.md` L148–L151
- `nfdr.md` L647 (§ 9, layer 1): "every rule of the screen — waiting order, header words, move offers and marks, answer states, the instance list, the order of finding a core, the missing state, the old-reading state" → CP-621, `change_spec.md` L148–L150
- `adr/0004-keep-every-rule-in-the-core-and-let-the-surface-only-draw.md` L35: "The FDR's rules are tested in the core, in Rust, at layer 1, without a page." → CP-621, `change_spec.md` L150–L151: "ADR-0004 says "The FDR's rules are tested in the core""
- `adr/0004-keep-every-rule-in-the-core-and-let-the-surface-only-draw.md` L19–L20: "The web surface draws that view as given, in the order given" → CP-620, `change_spec.md` L142–L144: "The view the core sends gives the header's words, its "Old" mark, the window's title and the lost line, and the page draws them as given. The page works none of CP-612 to CP-617 out for itself"
- `nfdr.md` L72–L73 (QC-2): "named review gate at `development-design`, for every change that touches `web/src/view/`" → CP-625, `change_spec.md` L198–L199: "QC-2, where the change touches `web/src/view/`: the surface derives no journey state, CP-620 included"
- `nfdr.md` L653 (§ 9, layer 7): "the FDR's rules as Behave scenarios" → CP-622, `change_spec.md` L176–L183; CP-627, `change_spec.md` L215–L216
- `nfdr.md` L610–L611 (QC-45): "including Behave scenarios and `pnpm --dir web exec playwright test tests/e2e/look-and-read.spec.ts`" → CP-627, `change_spec.md` L214–L216: "each command of SDD § 6 S-1's machine bar that runs from the product's location; `behave .behave`, run from the product's location"
- `SDD.md` L329 (S-1): "**Machine bar:** `cargo test -p ka-desk-core`, `cargo test -p ka-desk-app`, `cargo test -p ka-desk-app --test architecture`, `cargo clippy --workspace --all-targets -- -D warnings`, `pnpm --dir web exec vitest run` and `pnpm --dir web exec playwright test tests/e2e/look-and-read.spec.ts` pass" → CP-627, `change_spec.md` L214 (as above)
- `nfdr.md` L527–L528 (QC-49): "The complete Rust and TypeScript suite named by the project card's `Test command:` runs in the macOS guest" → CP-627, `change_spec.md` L212: "the project card's `Test command:`, whole, in the macOS guest, as the close runs it (NFDR QC-49)"
- `nfdr.md` L115–L116 (QC-5): "`cargo test -p ka-desk-core --test architecture`, which fails when a file under `crates/ka-desk-core/src/ports/` names a `domain` item" → CP-623, `change_spec.md` L185–L187: "`cargo test -p ka-desk-core --test architecture` and `cargo test -p ka-desk-app --test architecture`, holding QC-5's one-way edge from `ports` to `domain`, and QC-47's crawk run"
- `nfdr.md` L162–L163 (QC-47): "`cargo test -p ka-desk-core --test architecture` runs `crawk -p <crate root> check -c <crate root>/crawk.toml`" → CP-623, `change_spec.md` L185–L187 (as above)
- `nfdr.md` L136 (QC-8, and QC-4, QC-9, QC-10, QC-18, QC-48 by the same command): "`pnpm --dir web exec vitest run tests/architecture`" → CP-623, `change_spec.md` L188–L189: "`pnpm --dir web exec vitest run tests/architecture`, holding QC-4, QC-8 to QC-10, QC-18, QC-47 and QC-48"
- `nfdr.md` L189 (QC-11): "`cargo clippy --workspace --all-targets -- -D warnings`" → CP-623, `change_spec.md` L190–L191: "`cargo clippy --workspace --all-targets -- -D warnings`, so the core still reaches no clock (QC-11)"
- `nfdr.md` L427–L429 (QC-31): "named review gate at `development-specs` and `development-design`, re-reviewed whenever a change adds a field to the settings file or to the view" → CP-624, `change_spec.md` L192–L194: "No field this change adds holds personal data. … NFDR QC-31 is reviewed here and re-reviewed at `development-design`."
- `nfdr.md` L434–L435 (QC-32): "A change to a journey file appears on the screen within 2 seconds of the file changing, with no reload" → CP-626, `change_spec.md` L207 (as above)
- `nfdr.md` L320 (QC-22, verified by): "the secrets scan `development-security` runs over the change's diff" → CP-625, `change_spec.md` L204–L205: "The change's `development-security` step runs the secrets scan over the change's diff (NFDR QC-22"
- `nfdr.md` L326–L327 (QC-23): "Every change's `development-security` step screens ka-desk's dependencies" → CP-625, `change_spec.md` L205–L206: "and screens the dependencies as QC-23 states"
- `nfdr.md` L334–L335 (QC-24): "a change that adds a crate to a `Cargo.toml` or a package to `web/package.json` names it and why in its design" → CP-625, `change_spec.md` L200–L201: "QC-24: any crate added to a `Cargo.toml`, or package added to `web/package.json`, is named with its reason"
- `nfdr.md` L350–L351 (QC-25): "named review gate at `development-design`, triggered by a change that adds an entry point" → CP-625, `change_spec.md` L202: "QC-25: any point where data enters ka-desk that the change adds is reviewed against its set"
- `nfdr.md` L478 (QC-36): "Each failure the core meets writes one line to the system log and to standard error" → CP-618, `change_spec.md` L118: "the failure is logged as today, with the same lines and no new one (NFDR QC-36)"
- `SRS.md` L195 (NFR-4): "A failure that reaches one instance, such as its core not being found or its journey server failing, must not stop the owner using another instance." → CP-617, `change_spec.md` L108–L111
- `code-quality.md` L76: "`"size_budget": "fail"` — a production file over its size budget fails the measurement, and so does a production file whose size was not measured." → CP-628, `change_spec.md` L220–L225: "No production file this change adds or alters fails the product's code-quality measurement"

## Not carried

### 1. A reading's change, and the new loss shown during an opening, move no focus

`change_request.md` L19: "a reading's change appears within 2 seconds with no reload and no focus moved"
`UXD.md` L445: "A new reading never moves keyboard focus, never clears an answer field, and never scrolls the screen."
`change_spec.md` L207: "The committed timing tests at both sizes that NFDR QC-32 names pass with every assertion unchanged."

The request lists "no focus moved" among what must not be weakened, and UX-I11 places the same rule on every new reading. No rule of the spec names focus. The nearest words, CP-626, hold the timing tests unchanged, and those tests assert time to the screen, not focus. CP-619's list of what stays as it is names the parts, the marks, the header while reachable, the scene and the no-move rule, and not focus. CP-616 adds a view drawn at a moment the old code drew none: the step that ends an opening, when the project list may be open with focus in the "Project name" field (UXD UX-F5). Nothing in the spec says that view leaves focus where it was.

### 2. A loss that arrives after a later usable answer on the same core

`fdr.md` L187: "A late server reply must never replace a different project's display or restore an action that a later reading withdrew."
`SDD.md` L163: "Tag requests with connection and project generations; late responses cannot repaint a different project or revive withdrawn actions."
`change_spec.md` L93–L95: "When an opening's `read_journey` meets the server lost, and a project is open whose core is the core that opening reads, the open project counts as lost in that same step."

CP-616 makes the reply to one reading, an opening's, change the display of the open project, which can be a different project. R-123 and SDD § 3 bind every such reply against arriving late, and SDD § 3 names the connection generation as what tells a late reply apart. The spec states no rule for an opening whose lost answer comes after the open project's core has already given a usable answer again. CP-616 as written marks the open project lost in that case too, though the current connection answers. No line of the spec names a generation, a late reply or R-123.

## Contradicted

### 3. The loss rewrites header words other than the walk-states words to "State cannot be shown yet"

`change_spec.md` L71: ""State cannot be shown yet"** in every other case."
`change_spec.md` L86–L87: "Throughout a loss the header and the title never read "Resting", "Not read yet", "No journey yet" or "<n> waiting on you" (FDR R-102, R-104; the request)."
`fdr.md` L139: "With an old reading of the project on screen (R-50), the header must keep that reading's state words, marked as old."
`UXD.md` L412: "The reading is old: the state words keep their value with "old" beside them."
`change_request.md` L19: "the header and title never read "Resting" or "Not read yet" here."

CP-612 opens by keeping "the words it read just before the loss began" (L66–L67), then lists only two words a loss may show, with "State cannot be shown yet" for every other case. A header that read "No journey yet" or "<n> waiting on you" just before the loss would therefore turn to "State cannot be shown yet · Old". That contradicts R-102, SRS FR-32 and AC-21 (L131, L297), UX-S2 and UX-I17 (L456, "as for every word"), which all keep the reading's own word, marked old. It also contradicts CP-612's own first sentence. CP-615 bars "No journey yet" and "<n> waiting on you" throughout a loss and cites R-102, R-104 and the request for it. R-102 says the opposite, R-104 bars only "Resting", and the request bars only "Resting" and "Not read yet", and only "here", in the two states it names.

## Not checkable

None.
