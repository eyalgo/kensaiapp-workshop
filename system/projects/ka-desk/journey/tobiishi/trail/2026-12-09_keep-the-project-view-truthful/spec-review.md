# Spec review: 2026-12-09_keep-the-project-view-truthful

Read at fc614c98.

**Read:** `change_request.md`, `change_spec.md`, `project.md`, `docs/CONTENT.md`, `docs/DESIGN.md`, `docs/PRD.md`, `docs/SDD.md`, `docs/SRS.md`, `docs/UXD.md`, `docs/architecture_decisions.md`, `docs/code-quality.md`, `docs/fdr.md`, `docs/fdr_decisions.md`, `docs/nfdr.md`, `docs/adr/0001-build-a-rust-core-and-a-web-surface-in-a-tauri-window.md`, `docs/adr/0002-reach-kensaiapp-only-as-a-client-of-the-journey-server.md`, `docs/adr/0003-run-one-journey-server-for-each-kensaiapp-core-in-use.md`, `docs/adr/0004-keep-every-rule-in-the-core-and-let-the-surface-only-draw.md`, `docs/adr/0005-follow-the-journey-by-asking-the-server-again-on-a-short-interval.md`, `docs/adr/0006-draw-the-scene-and-its-motion-in-the-page-with-css.md`, `docs/adr/0007-write-the-surface-in-typescript-with-no-component-framework.md`, `docs/adr/0008-split-the-code-into-two-rust-crates-and-one-web-package.md`, `docs/adr/0009-reach-the-real-core-in-tests-through-a-bridge-built-only-for-tests.md`, `docs/adr/0010-find-each-instances-core-in-kensaiapps-own-order.md`, `docs/adr/README.md`

**Spec digest:** 6e14097d5a95e3f9

**Findings:** 4

## Coverage map

### The request

- `change_request.md` L12: "This change fixes both, so the parts the next unit dresses in the approved look already say only what the server gives." → CP-110 and CP-111, `change_spec.md` L35: "Under these conditions, *Where the project stands* shows nothing drawn from a `read_journey` answer." and L36: "Under these conditions, *What was walked* shows no station count drawn from a `read_journey` answer."
- `change_request.md` L14: "once `read_journey` is no longer offered, the open stations and the seed are not shown as the project's state" → CP-110, `change_spec.md` L35: "No open station, no \"Reached when\" text, no seed, none of the seed's stations and no count of ticked stations is shown, and neither are their paths or their \"Copy path\" controls."
- `change_request.md` L14: "their place says they cannot be shown yet" → CP-110, `change_spec.md` L35: "In their place, the part says in words that the open stations and the seed being worked cannot be shown yet, and the words name both". The part reads two ways: one place for both (the request's singular "their place"), or a line in each item's own place (UXD UX-S5 L416, "Each fills its own place"). The spec carries the first: `change_spec.md` L69, "One place in the part says the open stations and the seed cannot be shown yet".
- `change_request.md` L14: "and nothing stands in for it" → CP-110, `change_spec.md` L35: "The part never says \"No station is open\" or \"No seed is picked\" under these conditions"
- `change_request.md` L14: "When the server offers `read_journey` again, the reading returns on its own." → CP-112, `change_spec.md` L37: "When the server offers `read_journey` again, both parts show what that reading gives, as CP-83 and CP-85 say, within 2 seconds of the server first offering it again."
- `change_request.md` L14: "The line's words are the content seat's to write into `change_text.md`, to `products/ka-desk/docs/CONTENT.md` and the writing bar" → CP-117, `change_spec.md` L48: "The words of the lines CP-110, CP-111 and CP-116 call for come from this change's `change_text.md`, written under `docs/CONTENT.md` and the writing bar."
- `change_request.md` L14: "the code must not make one up" → CP-117, `change_spec.md` L48: "Each rule above pins what its line must say, and the exact sentence is the change text's"
- `change_request.md` L15: "After this change that line no longer says \"run\"" → CP-116, `change_spec.md` L44: "The line's own words, meaning everything on it except the server's value, hold no form of the word \"run\""
- `change_request.md` L15: "it still tells two steps of the same name apart by the server's run name, as given" → CP-116, `change_spec.md` L44: "the line under each one still shows the server's run name for that step, exactly as given and drawn as text only (CP-86)"
- `change_request.md` L15: "Its new words are the content seat's, in `change_text.md`." → CP-117, `change_spec.md` L48 (as above).
- `change_request.md` L17: "so that line is not this change's" → Out of Scope, `change_spec.md` L117: "`words.rs` line 209 already says the place cannot be shown yet, as SDD RN-21 asks."
- `change_request.md` L17: "this change may settle it in `change_text.md` but is not reached by it" → Out of Scope, `change_spec.md` L117: "Whether \"chain\" is a word the owner is told may be settled in `change_text.md`, as the request allows, and no rule here depends on it." Contradicted by CP-117 (finding 3).
- `change_request.md` L19: "nothing on the screen asks for a move or sends an answer" → not carried (finding 1).
- `change_request.md` L19: "the app writes no journey file" → not carried (finding 1).
- `change_request.md` L19: "no project list is ever worked out from folders" → not carried (finding 1).
- `change_request.md` L19: "no state is judged from a folder's files" → not carried (finding 1).
- `change_request.md` L19: "what the server does not give is never shown as empty or as a guess" → CP-110 and CP-111, `change_spec.md` L35: "The part never says \"No station is open\" or \"No seed is picked\" under these conditions, because each claims an absence the server did not report" and L36: "The part never shows \"0 stations\" or \"Nothing has been walked yet\" under these conditions."
- `change_request.md` L19: "the change's close runs every committed Behave scenario through the test build, the earlier units' included, and they must still pass" → CP-121, `change_spec.md` L55: "Every committed Behave scenario under the product's `.behave` passes when `uv run --locked behave` runs in that folder, through the test build's browser way in. That includes every scenario the earlier units committed"
- `change_request.md` L19: "Every other part of the project view keeps the behaviour the sealed unit gave it" → CP-113, `change_spec.md` L38: "*What is running now*, *What waits on you* and *What comes next* show what they show now." The part reads two ways: every other part keeps all of its behaviour, or every other part keeps the two behaviours the clause names after its colon. The spec carries the second, and on it brings *What was walked* under CP-111 (`change_spec.md` L126, Locked Answers Gap 1: "the two behaviours it names are the lost server and the failed answer. CP-114 keeps both."). The reason holds against the request's aim (L12) and the records (`fdr.md` L129 R-21; `nfdr.md` L478 QC-39), so it is not a finding.
- `change_request.md` L19: "a lost server still leaves every part's reading marked old" → CP-114, `change_spec.md` L39: "While the server of the open project is lost (CP-91), *Where the project stands* and *What was walked* keep their last `read_journey` reading, marked \"old\" in words with the time it was read." The part reads two ways after a withdrawal: the part shows its last `read_journey` reading again, marked old, or the part keeps what it showed just before the loss, the line saying it cannot be shown yet. The spec carries the first (`change_spec.md` L73; Locked Answers Gap 3, L128), and its reason rests on UXD UX-I9 (`UXD.md` L443, "keeps the last reading, marks every part \"old\" with the time it was read").
- `change_request.md` L19: "a part whose answer fails validation still keeps its previous value marked old" → CP-114, `change_spec.md` L39: "An answer to `read_journey` that fails CP-77's check keeps the previous value, marked old, as CP-77 says."
- `change_request.md` L21: "the scene with its depth and the approved look's dressing of the parts" → Out of Scope, `change_spec.md` L115: "The approved look and its dressing of the parts"
- `change_request.md` L21: "the `motion-controller`" → Out of Scope, `change_spec.md` L115: "the `motion-controller`"
- `change_request.md` L21: "pause and macOS reduced motion" → Out of Scope, `change_spec.md` L115: "pause and macOS reduced motion"
- `change_request.md` L21: "visible focus starting on the leading line" → Out of Scope, `change_spec.md` L115: "visible focus starting on the leading line"
- `change_request.md` L21: "reflow in a narrow window and at 200% text" → Out of Scope, `change_spec.md` L115: "reflow in a narrow window and at 200% text"
- `change_request.md` L21: "offline fallback typefaces" → Out of Scope, `change_spec.md` L115: "offline fallback typefaces as a design choice"
- `change_request.md` L21: "the `web/tests/e2e/look-and-read.spec.ts` browser check" → Out of Scope, `change_spec.md` L115: "the `web/tests/e2e/look-and-read.spec.ts` browser check"
- `change_request.md` L21: "the warn lines the first unit's adapters still owe under NFDR QC-36" → Out of Scope, `change_spec.md` L116: "**The warn lines under NFDR QC-36.**" Contradicted in its reason (finding 4).
- `change_request.md` L21: "the owner's sign-off on a real Mac" → Out of Scope, `change_spec.md` L115: "the owner's sign-off on a real Mac"
- `change_request.md` L23: "No case is red when this change opens, and it leaves none red: every check in the project card's test command passes today and must pass after it." → CP-124, `change_spec.md` L61: "The project card's `Test command:` passes after the change, run from the instance's root, as it passes before it."

### The records

- `fdr.md` L129: "A part the journey server does not give yet must keep its place and say that it cannot be shown yet. It must never show as empty." → CP-110 and CP-111, `change_spec.md` L35: "In their place, the part says in words that the open stations and the seed being worked cannot be shown yet" and L36: "a line says in words that the number of stations walked cannot be shown yet"
- `fdr.md` L234: "A part of the project view, or a move, that needs something the journey server does not give must not be offered." → CP-110, `change_spec.md` L35: "*Where the project stands* shows nothing drawn from a `read_journey` answer."
- `SRS.md` L128: "A part the journey server cannot give yet must keep its place and say it cannot be shown yet; it must never read as empty." → CP-110 and CP-111, `change_spec.md` L35 and L36 (as above).
- `UXD.md` L444: "It says, in words, that it cannot be shown yet. It never reads as empty, and the rest of the screen works without it." → CP-110 and CP-113, `change_spec.md` L35 and L38: "Withdrawing `read_journey` closes nothing and changes no other part."
- `CONTENT.md` L106: "cannot be shown yet | empty, none: claim an observed absence | Name the missing kind or part" → CP-110, `change_spec.md` L35: "and the words name both"; CP-111, `change_spec.md` L36: "the number of stations walked cannot be shown yet"
- `SRS.md` L220: "A server that gains a capability on the PRD's gate list must light up the part or move that needs it without a new ka-desk installer." and `nfdr.md` L478–L479: "A missing capability leaves its part unavailable, without deriving a local substitute; a newly available compatible capability becomes usable without an app restart or installer." → CP-112, `change_spec.md` L37: "This takes no press from the owner, no restart of ka-desk and no new installer"
- `nfdr.md` L481: "scripted-server tests for absent and added capabilities" → CP-119, `change_spec.md` L53: "In that test `read_journey` is listed when the project opens, then no longer listed, then listed again."
- `UXD.md` L445: "when a reading removes the control that has focus, focus goes to what takes its place, and nowhere else" and `fdr.md` L188: "When a focused control disappears, focus must move to a reachable replacement." → CP-115, `change_spec.md` L40: "focus moves to what takes its place in that part, an element the keyboard can reach. It never falls to the page itself."
- `UXD.md` L445: "A new reading never moves keyboard focus, never clears an answer field, and never scrolls the screen." → CP-115, `change_spec.md` L40: "The withdrawal clears or changes no text in any field, and it never scrolls the screen"
- `UXD.md` L443: "the screen keeps the last reading, marks every part \"old\" with the time it was read" and `fdr.md` L193: "keep the last reading visible, marked as old" and `nfdr.md` L383–L384: "the core keeps the last reading of each instance on that core, marks it old" → CP-114, `change_spec.md` L39 (as above).
- `fdr.md` L186: "The part it would fill shows as old (R-50) or as not shown yet (R-21), never as empty and never as a guess." and `SRS.md` L259 (DR-8, the same) → CP-114, `change_spec.md` L39: "An answer to `read_journey` that fails CP-77's check keeps the previous value, marked old"
- `CONTENT.md` L99: "task, run: confuse work with its execution" → CP-116, `change_spec.md` L44: "hold no form of the word \"run\" (\"run\", \"runs\", \"running\" or \"ran\") in any letter case"
- `CONTENT.md` L89: "They must not be used to rewrite text quoted from another source." and L244: "Names, paths, server reasons and owner-entered text must remain as given." → CP-116, `change_spec.md` L44: "The server's value is never changed, even where it holds \"run\" itself, because it is the server's text"
- `SRS.md` L203: "Text that comes from the journey, such as a name, a question, a reason or a path, must be shown as text only." → CP-116, `change_spec.md` L44: "exactly as given and drawn as text only (CP-86)"
- `UXD.md` L442: "It is also marked in words beside the item, such as \"Done 2 min ago\" or \"New · just now\"." → not carried (finding 2).
- `CONTENT.md` L192: "**Formula:** name what is available again; state the resumed action only when the reading establishes it." → not carried (finding 2).
- `nfdr.md` L574: "every rule of the screen — waiting order, header words, move offers and marks, answer states, the instance list, the order of finding a core, the missing state, the old-reading state" → CP-118, `change_spec.md` L52: "Its new or changed tests cover, over fake ports, each part's lines under CP-110 to CP-114"
- `nfdr.md` L578 (layer 5) with QC-27, QC-30, QC-32 and QC-35 gated at `development-implementation` (`nfdr.md` L651, L654, L655, L658) → CP-120, `change_spec.md` L54: "`pnpm --dir web exec playwright test` (layer 5) passes, the runs for NFDR QC-27, QC-30, QC-32 and QC-35 included"
- `nfdr.md` L580: "the FDR's rules as Behave scenarios" and L611: "**Behave:** behave" and L616: "**Behave way in:** browser" → CP-121, `change_spec.md` L55 (as above).
- `nfdr.md` L264–L265: "Every change's `development-security` step screens ka-desk's dependencies with `cargo audit` and `pnpm --dir web audit --audit-level critical`." and L258: "the secrets scan `development-security` runs over the change's diff" → CP-122, `change_spec.md` L56: "The change's `development-security` step runs `cargo audit` and `pnpm --dir web audit --audit-level critical` under NFDR QC-23's policy. Its secrets scan finds no secret in the change's diff"
- `adr/0004-keep-every-rule-in-the-core-and-let-the-surface-only-draw.md` L17: "Every rule about what ka-desk shows lives in the Rust core." → CP-123, `change_spec.md` L58: "what each part shows while `read_journey` is not offered is decided in the core, and the surface draws the view it is given (fixed by ADR-0004);"
- `nfdr.md` L62–L63: "named review gate at `development-design`, for every change that touches `web/src/view/`" → CP-123, `change_spec.md` L59: "the surface holds no journey rule, where the design touches `web/src/view/` (NFDR QC-2);"
- `nfdr.md` L364–L366: "ka-desk holds no personal data. — *verified by:* named review gate at `development-specs` and `development-design`, re-reviewed whenever a change adds a field to the settings file or to the view" → CP-123, `change_spec.md` L60: "no field the view or the setting gains holds personal data, where the design adds a field to either (NFDR QC-31; Locked Answers, Gap 7)."
- `SDD.md` L326: "Where the project stands shows the open station and the seed being worked with its stations" and "the trail band shows its counts" → CP-112, `change_spec.md` L37: "both parts show what that reading gives, as CP-83 and CP-85 say"
- `UXD.md` L473: "Announced: a new waiting item, a move's outcome (started, done, refused, run ended), an answer's outcome, losing and regaining the journey server, and a copied path." → Out of Scope, `change_spec.md` L120: "No reading's withdrawal is announced at the base, and the request asks for none. A lost server is still announced (CP-91)." UX-A9 names no withdrawal of a reading among what is announced, so no requirement goes uncarried.
- `nfdr.md` L422–L424: "Each failure an adapter of `ka-desk-app` continues past writes one line too, at `warn`" → Out of Scope, `change_spec.md` L116 (see finding 4).

## Not carried

### 1. Four of the guardrail's clauses are named nowhere in the spec

`change_request.md` L19: "What must not be weakened, from the station's guardrail: nothing on the screen asks for a move or sends an answer, and the app writes no journey file; no project list is ever worked out from folders, and no state is judged from a folder's files"
`change_spec.md` L25: "Each of those rules stands unless a rule below names it and says what changes."

The request lists five things that must not be weakened. The spec carries one, that what the server does not give is never shown as empty or as a guess (CP-110, CP-111). The other four (no control that asks for a move or sends an answer, no journey file written, no project list worked out from folders, no state judged from a folder's files) appear in no rule, invariant or Out of Scope line. The nearest words are the Change Summary's general sentence that the sealed unit's rules stand, which names none of the four and sits in a summary. CP-120's layer-5 run includes QC-27, which checks the files ka-desk writes, but no rule says that this change must keep the four clauses true.

### 2. The change of state when the reading goes and comes back carries no word

`UXD.md` L442: "A change of state is shown as a movement, never a silent redraw. It is also marked in words beside the item, such as \"Done 2 min ago\" or \"New · just now\". The word stays after the movement ends, until that item changes again or the owner switches project. With motion paused or reduced, the word is there and the movement is not."
`CONTENT.md` L192: "**Formula:** name what is available again; state the resumed action only when the reading establishes it."
`change_spec.md` L37: "The lines of CP-110 and CP-111 then go."

Withdrawing `read_journey` and offering it again each change the state of *Where the project stands* and *What was walked*. UX-I8 asks that each such change be marked in words beside the item, apart from any movement, and CONTENT's Recovered pattern asks that a part available again name what is available again. The spec says only that the earlier lines go and the parts show the reading. It does not carry a word for either change. It does not fence the word either: its Out of Scope puts out the `motion-controller` and pause and reduced motion (L115), which cover the movement, not the word.

## Contradicted

### 3. CP-117 forbids the rewording that the Out of Scope line allows

`change_spec.md` L48: "No other line of the product changes its words in this change."
`change_spec.md` L117: "Whether \"chain\" is a word the owner is told may be settled in `change_text.md`, as the request allows, and no rule here depends on it."
`change_request.md` L17: "Whether \"chain\" is a word the owner is told is a content finding the sealed unit left non-blocking; this change may settle it in `change_text.md` but is not reached by it."

The request allows this change to settle the word "chain" in `change_text.md`, and the spec's Out of Scope line repeats that allowance. Settling it can only mean changing the words of the place line, "Its place in the chain can't be shown yet." (`words.rs` line 209, which the request and spec both name). CP-117 says no line of the product other than the lines of CP-110, CP-111 and CP-116 changes its words. If the content seat settles "chain" by rewording that line, CP-117 is broken. If it does not, the request's allowance cannot be used. The spec states both.

### 4. The spec says the QC-36 warn lines are written; the request says they are still owed

`change_spec.md` L116: "The request lists \"the warn lines the first unit's adapters still owe under NFDR QC-36\" as not in this change. The sealed unit's CP-94 already wrote them, and they are on disk at the base (Verified Claims)."
`change_spec.md` L104: "The warn lines the request lists as not in this change are already written at the base (Out of Scope)"
`change_request.md` L21: "Not in this change, and left for the next units on the same station: … the warn lines the first unit's adapters still owe under NFDR QC-36"

Both documents put the warn lines out of this change, so the scope agrees. The spec's reason contradicts the request. The request says the lines are still owed and leaves them to a later unit on the station. The spec says they are already on disk, which says that no later unit owes them. A reader of the spec would treat the station's QC-36 work as done, and a reader of the request would not. This review does not open the code, so it does not judge which statement is true.

## Not checkable

None.
