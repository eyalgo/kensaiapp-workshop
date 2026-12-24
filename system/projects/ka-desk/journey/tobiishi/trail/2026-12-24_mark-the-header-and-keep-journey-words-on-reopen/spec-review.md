# Spec review: 2026-12-24_mark-the-header-and-keep-journey-words-on-reopen

Read at 17936bcf.

**Read:** `change_request.md`, `change_spec.md`, `project.md`, `docs/CONTENT.md`, `docs/DESIGN.md`, `docs/PRD.md`, `docs/SDD.md`, `docs/SRS.md`, `docs/UXD.md`, `docs/architecture_decisions.md`, `docs/code-quality.md`, `docs/fdr.md`, `docs/fdr_decisions.md`, `docs/nfdr.md`, `docs/threats.md`, `docs/adr/0001-build-a-rust-core-and-a-web-surface-in-a-tauri-window.md`, `docs/adr/0002-reach-kensaiapp-only-as-a-client-of-the-journey-server.md`, `docs/adr/0003-run-one-journey-server-for-each-kensaiapp-core-in-use.md`, `docs/adr/0004-keep-every-rule-in-the-core-and-let-the-surface-only-draw.md`, `docs/adr/0005-follow-the-journey-by-asking-the-server-again-on-a-short-interval.md`, `docs/adr/0006-draw-the-scene-and-its-motion-in-the-page-with-css.md`, `docs/adr/0007-write-the-surface-in-typescript-with-no-component-framework.md`, `docs/adr/0008-split-the-code-into-two-rust-crates-and-one-web-package.md`, `docs/adr/0009-reach-the-real-core-in-tests-through-a-bridge-built-only-for-tests.md`, `docs/adr/0010-find-each-instances-core-in-kensaiapps-own-order.md`, `docs/adr/README.md`

**Spec digest:** 025d7fcbeb249c54

**Findings:** 4

## Coverage map

### The request

- `change_request.md` L12: "so no change of state on the project view is a silent redraw" → CP-592 and CP-599, `change_spec.md` L71–72: "The header carries a mark for each withdrawal of `read_walk_states` and each return of it", L157: "While motion runs, each mark of CP-592 that a view first gives rises once". Carried for a withdrawal and a return; one header change is left with no mark and no movement (finding 3).
- `change_request.md` L12: "no word ends before its item changes again or the owner switches project" → CP-595, `change_spec.md` L102–103: "A mark of CP-592 stays, with its age moving on, until CP-593 replaces it or the owner switches project"; CP-596, L118–120: "A line still ends when the same part's next withdrawal or return replaces it, as today, and when the owner switches project"
- `change_request.md` L14: "That switch must carry a word" → CP-592, `change_spec.md` L73–74: "the header carries the withdrawal mark beside its state words, whatever those words read", L75–77: "the header carries the return mark in the first view whose state words are drawn from a `read_walk_states` answer". The spec marks every withdrawal and return, not only a switch of the words, and records why under Locked Answers, Gap 1 (L392–401).
- `change_request.md` L14: "with its age" → CP-594, `change_spec.md` L95–96: "It is its words, then ` · `, then the age. The age counts from the view that first showed that withdrawal or return"
- `change_request.md` L14: "beside the header, as the header's answer-to-answer change already does" → CP-594, `change_spec.md` L93–94: "A mark of CP-592 stands beside the header's state words, where CP-505's mark stands today"
- `change_request.md` L14: "and with motion on a movement" → CP-599, `change_spec.md` L157–159: "rises once as the DESIGN row for *Live state change* sets … and then stands still"
- `change_request.md` L14: "with pause or macOS reduced motion on, the word and no movement" → CP-599, `change_spec.md` L169–170: "While motion is stopped, a mark of CP-592 appears at once at its resting place with its words, and nothing moves or fades"
- `change_request.md` L14: "The word says the state cannot be shown or is shown again" → CP-598, `change_spec.md` L136–139: "The withdrawal mark says that which walks are running, the reading the header's state is drawn from, is no longer given … The return mark says that it is given again. It holds no whole word "state"". The spec departs from the request's wording and records why under Locked Answers, Gap 4 (L414–421). The reason holds against FDR R-104 (L141), under which the header can read "State cannot be shown yet" beside a return.
- `change_request.md` L14: "it never claims the walk itself started or stopped" → CP-598, `change_spec.md` L140–142: "Neither mark holds any of the whole words "started", "stopped", "ended", "finished", "done", "new", "updated" or "changed" … So neither claims that a walk started or stopped"
- `change_request.md` L15: "The journey reading's change must be kept through an opening of the same project in the same instance" → CP-596, `change_spec.md` L115: "CP-439's lines stay through the same project opened again". For the withdrawal line, no view in which it is kept can be observed (finding 4).
- `change_request.md` L15: "with its age unchanged" → CP-596, `change_spec.md` L117–118: "Its age is still counted from the same moment as before the opening, and is not restarted"
- `change_request.md` L15: "exactly as `read_change_step` and `read_walk_states` already are" → reads two ways. (a) The journey reading's lines are kept through an opening, with their age, as the two newer readings' lines are. (b) The journey reading's lines behave as the two newer readings' lines do in every respect, which would keep them drawn while the server is lost, as the spec says those lines are (L428: "*Running now*'s lines stay drawn while lost (CP-577)"). The spec carries (a), `change_spec.md` L121–123: "While the journey server is lost, CP-439's lines are not drawn, as today".
- `change_request.md` L15: "and must end when another project opens" → CP-596, `change_spec.md` L119–120: "when the owner switches project: neither the other project's view nor a later opening of the first project shows it"
- `change_request.md` L17: "the standing mark keys and their independent ages … stay as they are" → CP-601, `change_spec.md` L190–191: "The standing marks keep their keys and their independent ages. A withdrawal or return of any reading gives no mark of CP-503 or CP-504 and ends none."
- `change_request.md` L17: "nothing on the screen asks for a move or sends an answer" → Out of Scope, `change_spec.md` L385–386: "Move controls, answer fields, project lists worked out from folders, state judged from a folder's files, and any journey file written. This change adds none."
- `change_request.md` L17: "the app writes no journey file" → Out of Scope, `change_spec.md` L385–386: "and any journey file written. This change adds none."
- `change_request.md` L17: "what the server does not give is never shown as empty or as a guess" → not carried (finding 1)
- `change_request.md` L17: "the change appears within 2 seconds" → reads two ways. (a) The existing bar, that a change to the journey on disk appears within 2 seconds, is not weakened. (b) The new header marks and the kept lines also appear within 2 seconds. The spec carries (a), CP-608, `change_spec.md` L275–276: "The committed timing tests at both sizes NFDR QC-32 names pass with every assertion unchanged". It states no time bound for (b).
- `change_request.md` L17: "with no reload" → CP-600, `change_spec.md` L173–174: "it moves no keyboard focus, clears no field, drops the text the owner is typing, scrolls or reloads the page"
- `change_request.md` L17: "and no focus moved" → CP-600, `change_spec.md` L173: "it moves no keyboard focus"
- `change_request.md` L17: "The words are the content seat's, against `products/ka-desk/docs/CONTENT.md`" → CP-598, `change_spec.md` L133–134: "The words of the withdrawal mark and of the return mark come from the change's `change_text.md`, written to `docs/CONTENT.md` and the writing bar", L152: "The words themselves are the content seat's"
- `change_request.md` L19: "item 8's narrow and 200% reflow and offline typefaces, the rule-discrimination evidence for the ledger and line-rise rules, QC-36's warn lines, the motion assembly in `web/src/motion/index.ts`, the two motion-rule tests, the owner's panel remarks and the real-Mac sign-off" → Out of Scope, `change_spec.md` L380–383: "The station's other work. This covers each item the request names: item 8's narrow and 200% reflow and offline typefaces, … the owner's panel remarks and the real-Mac sign-off."

### The records

- `docs/fdr.md` L211: "With motion on, a change of state must be shown as a movement, never as a silent redraw." → CP-599, `change_spec.md` L157: "each mark of CP-592 that a view first gives rises once". One header change goes unmarked and unmoved (finding 3).
- `docs/fdr.md` L216: "With motion stopped by either R-59 or R-60, a change of state must still be marked, without movement and with its word beside it." → CP-599, `change_spec.md` L169–170: "a mark of CP-592 appears at once at its resting place with its words, and nothing moves or fades"
- `docs/fdr.md` L214–215: "One control must pause all motion. With it on, nothing on the screen moves on its own." / "With the operating system's reduced-motion setting on, nothing on the screen moves on its own." → CP-599, `change_spec.md` L169–170; CP-604, L241–242: "With the "Pause motion" control on, and again with reduced motion on, a view that gives the withdrawal mark or the return mark starts no animation"
- `docs/fdr.md` L217: "Motion must never delay an action or hide focus." → CP-604, `change_spec.md` L247–248: "While a mark rises, a control acts at the press, the focused control's whole focus ring stays visible"
- `docs/fdr.md` L221: "A colour must never carry a meaning alone." → CP-600, `change_spec.md` L176: "Each carries its meaning in words, never in colour, motion or shape alone"
- `docs/fdr.md` L222: "Text must keep a contrast of at least 4.5 to 1 against what is behind it." → CP-600, `change_spec.md` L177–178: "Its words hold a contrast of at least 4.5 to 1 against what is behind them, measured against the lightest and the darkest colour behind them at any moment"
- `docs/fdr.md` L188: "Live updates must preserve text the owner is entering and focus on a control that remains available." → CP-600, `change_spec.md` L173–174
- `docs/fdr.md` L130: "A part the journey server does not give yet must keep its place and say that it cannot be shown yet. It must never show as empty." → not carried (finding 1)
- `docs/fdr.md` L83: "ka-desk must keep exactly these things between runs, on the owner's computer: the list of instances and which project was open last." → CP-606, `change_spec.md` L265–266: "The settings file gains no field, and no mark or line is kept between launches"
- `docs/fdr.md` L185: "ka-desk must never write a file inside a journey folder." → Out of Scope, `change_spec.md` L385–386
- `docs/UXD.md` L442: "The word stays after the movement ends, until that item changes again or the owner switches project." → CP-595, `change_spec.md` L102–103; CP-596, L118–120
- `docs/UXD.md` L442: "A clock that counts ("4 min ago") is not a change of state: it updates without moving." → CP-594, `change_spec.md` L99–100: "A change in the age words alone gives no new mark and moves nothing"
- `docs/UXD.md` L445: "A new reading never moves keyboard focus, never clears an answer field, and never scrolls the screen." → CP-600, `change_spec.md` L173–174
- `docs/UXD.md` L457: "Its state takes the header's words in every case UX-I17 names" → CP-594, `change_spec.md` L100–101: "The window title carries no mark and keeps exactly the words it carries today"
- `docs/UXD.md` L466: "Text over the scene holds these ratios against the lightest and the darkest colour the scene reaches behind it, at any moment" → CP-600, `change_spec.md` L177–178
- `docs/UXD.md` L467: "No state is shown by motion, glow or light alone, and its word stays after the effect ends" → CP-599, `change_spec.md` L161: "Its words are on screen from the first frame it is drawn, fully opaque, and stay after the rise"
- `docs/UXD.md` L471: "A change of state then uses at most a fade, with its word beside it" → CP-599, `change_spec.md` L169–170
- `docs/UXD.md` L473: "Status changes are announced to assistive technology without moving focus … Announced: a new waiting item, a move's outcome …" → CP-600, `change_spec.md` L174–175: "Neither is announced to assistive technology, because UXD UX-A9's list of what is announced holds neither"
- `docs/CONTENT.md` L80: "Relative event times must use `just now` below one minute, then completed whole minutes, hours or days" → CP-594, `change_spec.md` L96–98: "reads as every age on the project view reads: "just now" below one minute, then "{n} min ago", "{n} hr ago", "1 day ago" and "{n} days ago", in completed whole units and never rounded up"
- `docs/CONTENT.md` L82: "qualify it as when the update was first shown wherever a bare age would imply when the event happened" → CP-598, `change_spec.md` L145–146: "The words before ` · ` say that the age is when ka-desk first showed the withdrawal or return"
- `docs/CONTENT.md` L215: "Recovery may reveal an older event for the first time: never say that event happened just now." → CP-598, `change_spec.md` L146–149
- `docs/CONTENT.md` L214: "A first reading establishes a baseline. An unavailable reading alone is not a new item or an update" → CP-592, `change_spec.md` L78–79: "A reading that was not listed when the project opened, with no withdrawal of its own standing, gives no mark when it is later listed and answers". The spec does not cite this line as its ground (finding 3).
- `docs/DESIGN.md` L527: "Live state change | 240ms, 8px rise of the changed mark, then still" → CP-599, `change_spec.md` L157–159
- `docs/DESIGN.md` L538: "A state change finishes within its duration even if later readings arrive" → CP-599, `change_spec.md` L162–164
- `docs/DESIGN.md` L550: "Paused or reduced motion is static, with no entrance, hop, ripple, pointer turn or transition." → CP-599, `change_spec.md` L169–170
- `docs/adr/0004-keep-every-rule-in-the-core-and-let-the-surface-only-draw.md` L17–19: "Every rule about what ka-desk shows lives in the Rust core. … The web surface draws that view as given" → CP-602, `change_spec.md` L204–205: "The view the core sends gives every one of these, and the page draws them as given. It works none of them out by comparing views itself"
- `docs/nfdr.md` L69: "The web surface holds no journey rule. … verified by: named review gate at `development-design`, for every change that touches `web/src/view/`" → CP-607, `change_spec.md` L268: "QC-2, where the change touches `web/src/view/`: the surface derives no journey state"
- `docs/adr/0006-draw-the-scene-and-its-motion-in-the-page-with-css.md` L21–22: "Every animation runs under one motion module" and `docs/nfdr.md` L214: "every animation is started through `web/src/motion/`" → CP-602, `change_spec.md` L211: "The rise of CP-599 is started only through `web/src/motion/`"
- `docs/nfdr.md` L220–224: "the motion tests, which turn each on in turn and assert no animation runs … and exercise controls and visible focus during effects" → CP-604, `change_spec.md` L239–240: "The motion tests NFDR QC-13 names in `web/tests/ui/` pass under `pnpm --dir web exec vitest run tests/ui`"
- `docs/nfdr.md` L93, L130, L138, L142, L175, L279: QC-4, QC-8, QC-9, QC-10, QC-48 and QC-18, each verified by `pnpm --dir web exec vitest run tests/architecture` → CP-605, `change_spec.md` L251–257
- `docs/nfdr.md` L103, L149: QC-5 and QC-47, verified by `cargo test -p ka-desk-core --test architecture` and `cargo test -p ka-desk-app --test architecture` → CP-605, `change_spec.md` L258–260
- `docs/nfdr.md` L185–189: "`ka-desk-core` reaches no process, network, file, environment variable or clock … verified by: `cargo clippy --workspace --all-targets -- -D warnings`" → CP-605, `change_spec.md` L261–262
- `docs/nfdr.md` L320: "verified by: the secrets scan `development-security` runs over the change's diff" → not carried (finding 2)
- `docs/nfdr.md` L326: "Every change's `development-security` step screens ka-desk's dependencies with `cargo audit` and `pnpm --dir web audit --audit-level critical`." → CP-607, `change_spec.md` L274: "The change's `development-security` step screens the dependencies as QC-23 states."
- `docs/nfdr.md` L334: "a change that adds a crate to a `Cargo.toml` or a package to `web/package.json` names it and why in its design" → CP-607, `change_spec.md` L270–271
- `docs/nfdr.md` L350–351: "named review gate at `development-design`, triggered by a change that adds an entry point" → CP-607, `change_spec.md` L272
- `docs/nfdr.md` L403–406: "ka-desk keeps between runs one settings file … It keeps no core it found from an instance, no started-move mark, no log file and nothing else." → CP-606, `change_spec.md` L265–266
- `docs/nfdr.md` L427–428: "ka-desk holds no personal data. — verified by: named review gate at `development-specs` and `development-design`, re-reviewed whenever a change adds a field … to the view" → CP-606, `change_spec.md` L263–265: "No field this change adds to the view holds personal data. … NFDR QC-31 is reviewed here and re-reviewed at `development-design`."
- `docs/nfdr.md` L434: "A change to a journey file appears on the screen within 2 seconds of the file changing … on a project of 28 seeds not yet picked and 79 stations in its trail as well as on one of tracker18's size" → CP-608, `change_spec.md` L275–278
- `docs/nfdr.md` L527–528: "The complete Rust and TypeScript suite named by the project card's `Test command:` runs in the macOS guest" → CP-609, `change_spec.md` L280: "the project card's `Test command:`, whole, in the macOS guest, as the close runs it (NFDR QC-49)"
- `docs/nfdr.md` L647: "`ka-desk-core`: every rule of the screen — waiting order, header words, … the old-reading state" → CP-603, `change_spec.md` L217–218: "Unit tests under `cargo test -p ka-desk-core` cover the core's rules of CP-592 to CP-598 and CP-601"
- `docs/nfdr.md` L653: "the FDR's rules as Behave scenarios" → CP-609, `change_spec.md` L282–283: "`behave .behave`, run from the product's location"
- `docs/SDD.md` L329: "**Machine bar:** `cargo test -p ka-desk-core`, `cargo test -p ka-desk-app`, `cargo test -p ka-desk-app --test architecture`, `cargo clippy --workspace --all-targets -- -D warnings`, `pnpm --dir web exec vitest run` and `pnpm --dir web exec playwright test tests/e2e/look-and-read.spec.ts` pass." → CP-609, `change_spec.md` L281: "each command of SDD § 6 S-1's machine bar that runs from the product's location"
- `docs/SDD.md` L106, L116, L117: `project-view` owns "header priority … and renderable view records"; `view-renderer` must not own "Guessing state … or starting an animation"; `motion-controller` owns "state transitions" → CP-602, `change_spec.md` L205–213
- `docs/code-quality.md` L76: "`"size_budget": "fail"` — a production file over its size budget fails the measurement, and so does a production file whose size was not measured." → CP-610, `change_spec.md` L288–292

## Not carried

### 1. What the server does not give is never shown as empty or as a guess

`change_request.md` L17: "what the server does not give is never shown as empty or as a guess"
`docs/fdr.md` L130: "A part the journey server does not give yet must keep its place and say that it cannot be shown yet. It must never show as empty."
`change_spec.md` L195–197: "The header carries no mark when `read_change_step` or `read_journey` is withdrawn or comes back. The header's state words read as today in every case (FDR R-26, R-102, R-104; CP-113)."

The request lists this clause among what the change must not weaken, and R-21 places it on every part. The nearest words in the spec keep the header's state words as they are today. They do not say that a part, or a line the change keeps through an opening, is never shown as empty or as a guess when the server does not give it. CP-601's list of what the change alters none of (L182–200) does not hold this clause either. No rule, Invariant or Out of Scope line carries it, and the folder holds no `deferred_decisions.md` that parks it.

### 2. The secrets scan over the change's diff

`docs/nfdr.md` L320: "verified by: the secrets scan `development-security` runs over the change's diff"
`change_spec.md` L274: "The change's `development-security` step screens the dependencies as QC-23 states."

QC-22's check runs over each change's diff at `development-security`, and the verification map gates it there for "the change" (`docs/nfdr.md` L728). So it binds this change. The spec names the security step only for QC-23's dependency screen. The list of checks the records require under Locked Answers, Gap 9 (L439–447) names QC-23 and not QC-22. No line of the spec carries the secrets scan.

## Contradicted

### 3. A header change left with no mark and no movement

`change_spec.md` L78–79: "A reading that was not listed when the project opened, with no withdrawal of its own standing, gives no mark when it is later listed and answers (as CP-574 draws no line for it)."
`change_spec.md` L306: "CP-592 — the project opens while `read_walk_states` is not listed; later it is listed and answers | No header mark."
`change_request.md` L12: "so no change of state on the project view is a silent redraw"
`docs/fdr.md` L211: "With motion on, a change of state must be shown as a movement, never as a silent redraw."

The spec's own terms say the header reads "State cannot be shown yet" while `read_walk_states` is not offered (L49–50, L348). When that reading is later listed and answers that a walk runs, the header's words change to "Walk running". CP-592 gives no mark for that change. CP-601 (L187–189) gives a CP-505 mark only between two views that both draw the words from an answer. CP-599 moves only a mark that a view gives. So the header's state words change with no word and no movement, which the request's opening sentence and R-57 both rule out. The only reason the spec gives is CP-574's line for *Running now*, which concerns a part's line, not the header's state. `docs/CONTENT.md` L214 ("A first reading establishes a baseline. An unavailable reading alone is not a new item or an update") may be the ground, but the spec neither cites it nor records this case under Locked Answers.

## Not checkable

### 4. A kept withdrawal line has no view in which it can be seen

`change_spec.md` L233–235: "A withdrawal line and a return line each stay through the same project opened again, with the same key and the age still counted from before. A withdrawal line kept through an opening gives way to the return lines at the opening's answer."
`change_spec.md` L126–128: "An opening reads the journey only while the server names `read_journey`, so a withdrawal line kept through the same project opened again gives way to the two return lines in the view that shows the opening's answer."
`change_spec.md` L315: "nothing opens, because "Open the project" is not offered while `read_journey` is not listed."
`change_request.md` L15: "The journey reading's change must be kept through an opening of the same project in the same instance, with its age unchanged"

CP-596 says a withdrawal line is drawn again after an opening with its age still counted (L116–118). But an opening cannot start while `read_journey` is not listed (L315), and CP-597 replaces a kept withdrawal line with the return lines in the view that shows the opening's answer. The spec names no view of the reopened project, before that answer, in which the withdrawal line is drawn. It does not say whether the parts of that project show CP-439's lines while its first reading is in flight. So CP-603's case that a withdrawal line "stays through the same project opened again, with the same key and the age still counted from before" names no result a test could observe. For the withdrawal line, the request's "kept … with its age unchanged" is carried in words that no view bears out.
