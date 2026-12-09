# Spec review: 2026-12-09_open-a-named-project-and-read-it-live

Read at bbdade20.

**Read:** `change_request.md`, `change_spec.md`, `deferred_decisions.md`, `project.md`, `docs/CONTENT.md`, `docs/DESIGN.md`, `docs/PRD.md`, `docs/SDD.md`, `docs/SRS.md`, `docs/UXD.md`, `docs/architecture_decisions.md`, `docs/code-quality.md`, `docs/fdr.md`, `docs/fdr_decisions.md`, `docs/nfdr.md`, `docs/adr/0001-build-a-rust-core-and-a-web-surface-in-a-tauri-window.md`, `docs/adr/0002-reach-kensaiapp-only-as-a-client-of-the-journey-server.md`, `docs/adr/0003-run-one-journey-server-for-each-kensaiapp-core-in-use.md`, `docs/adr/0004-keep-every-rule-in-the-core-and-let-the-surface-only-draw.md`, `docs/adr/0005-follow-the-journey-by-asking-the-server-again-on-a-short-interval.md`, `docs/adr/0006-draw-the-scene-and-its-motion-in-the-page-with-css.md`, `docs/adr/0007-write-the-surface-in-typescript-with-no-component-framework.md`, `docs/adr/0008-split-the-code-into-two-rust-crates-and-one-web-package.md`, `docs/adr/0009-reach-the-real-core-in-tests-through-a-bridge-built-only-for-tests.md`, `docs/adr/0010-find-each-instances-core-in-kensaiapps-own-order.md`, `docs/adr/README.md`

**Spec digest:** a0457c3daad2315b

**Findings:** 12

## Coverage map

### The request

- `change_request.md` L12: "let the owner name one project of that instance, open it, and keep seeing its journey as it changes on disk" → CP-67, CP-74, CP-79, `change_spec.md` L50: "A project opens on `read_journey`'s answer for the typed name, once the answer passes CP-77's check, and on nothing else."
- `change_request.md` L12: "`instance-session` (the typed project name and the last-open selection)" → CP-67, CP-69, `change_spec.md` L50: "The typed name is the project of every later reading, of the header and of the window title"; L52: "Opening a project sets the setting's last-open selection to that instance's folder and the typed name". The part names themselves are the design's to place; the spec carries the behaviour each part is named for.
- `change_request.md` L12: "`native-services` for the window title and the copy control" → CP-90, CP-87, `change_spec.md` L99: "On the project view, the window's title names the project and its state, in the header's words"; L93: "Every path the project view shows has \"Copy path\" beside it"
- `change_request.md` L16: "ka-desk starts the instance's journey server through the chosen core's own entrypoint" → CP-72, `change_spec.md` L61: "It starts it through that core's own start contract, `<core>/tools/locked_python.sh <core>/mcp/kensaiapp_server.py`"
- `change_request.md` L16: "one child server per core path" → CP-72, `change_spec.md` L61: "ka-desk starts one journey server for each distinct canonical core path in use."
- `change_request.md` L16: "`instance_root` named on every call" → CP-73, `change_spec.md` L62: "Every call names `instance_root` as the instance's folder, an absolute path"
- `change_request.md` L16: "no role option and no seat stamp" → CP-72, `change_spec.md` L61: "It passes no `--role`. It neither sets nor removes `KENSAIAPP_SEAT`."
- `change_request.md` L16: "no local copy of the server" → CP-72, `change_spec.md` L61: "ka-desk never runs a copy of the server of its own"
- `change_request.md` L17: "a line says its projects cannot be listed yet, beside a labelled \"Project name\" field" → CP-61, `change_spec.md` L44: "They sit beside the line saying the instance's projects cannot be listed yet (CP-25). The field is a text field with the visible label \"Project name\""
- `change_request.md` L17: "\"Open the project\", or Enter, opens the named project" → CP-62, CP-65, `change_spec.md` L45: "Enter in the field opens the project exactly as the control does, while the control is offered."
- `change_request.md` L17: "The control is offered only once the field holds text" → CP-62, `change_spec.md` L45: "\"Open the project\" is offered only while the field holds a character other than a space."
- `change_request.md` L17: "is withdrawn with the reason while the server cannot be reached, the text kept" → CP-63, `change_spec.md` L46: "A line beside the field then says that ka-desk cannot reach KensaiApp's journey server for this instance." and "the text in the field stays as typed"
- `change_request.md` L17: "Focus is in the field when the list opens with no project open for that instance" → CP-64, `change_spec.md` L47: "When it opens with no project open, focus is in the field of the first instance that shows one."
- `change_request.md` L17: "Escape closes the list" → reads two ways. Read alone, Escape closes the list wherever it is open, the body included, and the clause sits beside the case of a list opened with no project open, which on one instance is the list as the body. Read with UXD UX-F5 ("Escape closes the list and returns focus to the control that opened it", `UXD.md` L301-302), it is the layer a control opened. The spec carries the second reading: CP-60, `change_spec.md` L40: "Escape closes that layer and returns focus to the header control that opened it" and "While the project list is the body, Escape does nothing (Locked Answers, Gap 9)."
- `change_request.md` L18: "The project opens on `read_journey`'s answer for the typed name, and on nothing else." → CP-67, `change_spec.md` L50: "A project opens on `read_journey`'s answer for the typed name, once the answer passes CP-77's check, and on nothing else."
- `change_request.md` L18: "the server's answer shows under the instance in its words, with the typed name kept and focus in the field" → CP-68, `change_spec.md` L51: "the server's refusal shows under the instance, in its words exactly as given" and "The typed name stays in the field, and focus is in the field."
- `change_request.md` L18: "the instance is not marked missing, and the refusal is not read as \"has no journey yet\"" → CP-68, `change_spec.md` L51: "The instance is not marked \"Missing\". ka-desk never words the refusal as \"has no journey yet\""
- `change_request.md` L18: "An answer from `read_change_step` or `read_walk_states` alone opens nothing, and is not shown as the project's state while `read_journey` is refused." → CP-66, `change_spec.md` L49: "An answer from `read_change_step` or `read_walk_states` never opens a project. While `read_journey` refuses a name, nothing either of them answers for that name is shown anywhere on the screen"
- `change_request.md` L19: "The project view shows the parts S-1 names, from the three readings and nothing else" → CP-80, `change_spec.md` L78: "The view shows nothing but what the three readings give"
- `change_request.md` L19: "what is running now, naming the running step and its place in the chain, with no role" → CP-82, `change_spec.md` L81: "the part names each step the walk waits on, by the step's name" and "For each step, the part says that its place in the chain cannot be shown yet. It names no role". The place itself is not named; Locked Answers Gap 1 (L268) records why and `deferred_decisions.md` L35-40 parks it. The request asks for the place "from the three readings and nothing else", and the spec reads that no reading gives a place; the reason holds against FDR R-68 (`fdr.md` L234).
- `change_request.md` L19: "where the project stands, with the open station and the seed being worked with its stations" → CP-83, `change_spec.md` L87: "It shows each open station the server gives, in the server's order, by its name, with its path and \"Copy path\""; L88: "then its stations in the server's order, each by its name, each saying in words whether it is ticked"
- `change_request.md` L19: "the finish line's place and the seeds not yet picked, each saying they cannot be shown yet" → CP-83, CP-84, `change_spec.md` L89: "Its place says the finish line cannot be shown yet"; L90: "*What comes next* says the seeds not yet picked cannot be shown yet"
- `change_request.md` L19: "the trail's counts, showing the station trail count `read_journey` gives and saying, for each kind the readings do not give, that it cannot be shown yet" → CP-85, `change_spec.md` L91: "*What was walked* shows the number of trail entries `read_journey` gives, as a count of stations, zero included. Beside the count, one line says the trail's seeds cannot be shown yet, and another says its changes cannot be shown yet."
- `change_request.md` L19: "what waits, leading with \"Nothing waits on you that ka-desk can show\" above one line for each kind the server cannot give" → CP-81, `change_spec.md` L79: "*What waits on you* leads with the words \"Nothing waits on you that ka-desk can show\". Below them is one line for each of the four kinds of waiting item"
- `change_request.md` L19: "The header and the window title read \"Walk running\" or \"State cannot be shown yet\", never \"Resting\"." → CP-88, CP-90, `change_spec.md` L97: "Otherwise it reads \"State cannot be shown yet\"." and "The state never reads \"Resting\""; L99: "the window's title names the project and its state, in the header's words"
- `change_request.md` L19: "Each shown path has its copy control." → CP-87, `change_spec.md` L93: "Every path the project view shows has \"Copy path\" beside it"
- `change_request.md` L19: "No move control and no answer field is shown." → CP-96, `change_spec.md` L120: "No screen offers a move control or an answer field"
- `change_request.md` L20: "A change on disk appears within 2 seconds, with no reload and no focus moved." → CP-79, `change_spec.md` L74: "A change to the open project's journey on disk shows on the screen within 2 seconds of the file changing, with no reload" and "A new reading never moves keyboard focus."
- `change_request.md` L20: "Committed scripted servers answer the three readings at tracker18's size and with 79 trail stations, and a committed timing test shows a changed answer on screen within 2 seconds at both." → CP-105, `change_spec.md` L149: "**NFDR QC-32's timing test.** It runs at two sizes. One is tracker18's size" and "The other is a project with 79 stations in its trail"
- `change_request.md` L21: "When the server is lost, every part keeps its reading marked old" → CP-91, `change_spec.md` L105: "Every part keeps its last reading, marked \"old\" in words with the time it was read."
- `change_request.md` L21: "the window stays responsive" → CP-75, CP-91, `change_spec.md` L64: "While a server is slow or never answers, the window stays responsive."; L108: "The window stays responsive (CP-75)."
- `change_request.md` L21: "the reading returns on its own once the child server is restarted" → CP-92, `change_spec.md` L110: "ka-desk starts a new server process for that core at the next reading, with no press from the owner and no restart of ka-desk."
- `change_request.md` L21: "A part whose answer fails validation keeps its previous value marked old, or stays unavailable; it never becomes empty." → CP-77, `change_spec.md` L69: "The part it would fill keeps its previous value, marked old as CP-82 marks it. With no previous value, the part says it cannot be shown yet. The part never shows as empty" (see finding 10 on the rule it points at)
- `change_request.md` L22: "On reopening, ka-desk returns to the same project from its one setting." → CP-71, `change_spec.md` L57: "When the answer passes CP-77's check, the project view opens on it, as CP-67 says (FDR R-2)."
- `change_request.md` L22: "When the server refuses that project, the project list is the body, with the refusal under its instance and the field empty." → CP-71, `change_spec.md` L57: "When `read_journey` refuses it, the project list stays the body. The refusal shows under the instance as CP-68 shows it, the field is empty, and focus is in it"
- `change_request.md` L23: "The new connection writes its failure and request records to the OS log with readable fields" → reads two ways: "request records" as a line for each reading ka-desk asks the server for, or as the request records of NFDR QC-37, which are moves, launcher starts and stops, and answers (`nfdr.md` L439-445; SDD L198 uses "Failure and request records" in that sense). The spec carries the second: CP-93, `change_spec.md` L114: "Each failure the journey connection meets writes one line to the macOS system log" and "no line is written for a request, because this change asks for no move and sends no answer"; Locked Answers Gap 6 (L273).
- `change_request.md` L23: "each failure it continues past gets its warn line through the Log port (NFDR QC-36 as v8 words it)" → CP-94, `change_spec.md` L115: "Each failure that an adapter of `ka-desk-app` continues past writes one line at `warn`" and "The adapter writes it through the one log, the `Log` port"
- `change_request.md` L23: "It opens no listening socket in a production build" → CP-96, `change_spec.md` L120: "A release build holds no listening socket"
- `change_request.md` L23: "uses no network beyond the font service" → CP-96, `change_spec.md` L120: "The core opens no network connection, and it reaches each journey server only through that server's standard input and output."
- `change_request.md` L25: "nothing on the screen asks for a move or sends an answer" → CP-96, `change_spec.md` L120: "No screen offers a move control or an answer field"
- `change_request.md` L25: "the app writes no journey file" → CP-96, `change_spec.md` L120: "ka-desk writes no file inside any journey folder, instance folder or core folder."
- `change_request.md` L25: "no project list is ever worked out from folders" → CP-61, CP-76, `change_spec.md` L44: "ka-desk never works a list of projects out from folders"
- `change_request.md` L25: "no state is judged from a folder's files" → CP-76, `change_spec.md` L65: "It works out no project list, no state and no step from any file"
- `change_request.md` L25: "what the server does not give is never shown as empty or as a guess" → CP-77, CP-80 to CP-85, `change_spec.md` L69: "The part never shows as empty and never shows a guess". CP-82's fallback breaks it before the running part's readings first answer (finding 3).
- `change_request.md` L25: "the change's close runs every committed Behave scenario through the test build, the first unit's included, and they must still pass" → CP-106, `change_spec.md` L151: "Every committed Behave scenario under the product's `.behave` passes when `uv run --locked behave` runs in that folder, through the test build's browser way in. That includes the first unit's 53 scenarios"
- `change_request.md` L27: "the scene with its depth and the approved look's dressing of these parts, the `motion-controller`, pause and macOS reduced motion" → Out of Scope, `change_spec.md` L250: "**The scene, motion and the approved look's dressing.**"
- `change_request.md` L27: "visible focus starting on the leading line" → Out of Scope, `change_spec.md` L251: "**Where focus starts on the project view, and its visibility there.**"
- `change_request.md` L27: "reflow in a narrow window and at 200% text" → Out of Scope, `change_spec.md` L252: "**Reflow of the project view.**"
- `change_request.md` L27: "offline fallback typefaces" → Out of Scope, `change_spec.md` L258: "**Offline fallback typefaces as a design choice.**", which keeps QC-35's run over every screen of the change because the NFDR gates it over the tree (`nfdr.md` L658).
- `change_request.md` L27: "the `web/tests/e2e/look-and-read.spec.ts` browser check" → Out of Scope, `change_spec.md` L259: "**`web/tests/e2e/look-and-read.spec.ts`, CI and the installer.**"
- `change_request.md` L27: "the warn lines the first unit's adapters still owe under QC-36" → built against the clause: CP-94, `change_spec.md` L115: "This covers every such failure in every adapter: the journey server adapter this change adds, every adapter the first unit added, and the test build's bridge." Locked Answers Gap 7 (L274) records why. The reason holds: QC-36 requires the line of every adapter (`nfdr.md` L422-427), and § 10 runs its check over the tree, gated at `development-implementation` (`nfdr.md` L659).
- `change_request.md` L27: "the owner's sign-off on a real Mac" → Out of Scope, `change_spec.md` L262: "**The owner's sign-off on a real Mac.** This is the station's, not a change's."
- `change_request.md` L29: "every check in the project card's test command passes today and must pass after it" → CP-109, `change_spec.md` L161: "The project card's `Test command:` passes after the change, run from the instance's root, as it passes before it"

### The records

- `SDD.md` L154: "Use one child server per canonical core path, with explicit `instance_root` on every call." and "Do not pass a role option or manufacture or remove a seat stamp" → CP-72, CP-73, `change_spec.md` L61: "Instances whose cores share a canonical path share one server, and different cores get different servers."
- `SDD.md` L156: "Do not make a local copy of the server." → CP-72, `change_spec.md` L61: "ka-desk never runs a copy of the server of its own"
- `SDD.md` L158: "no overlapping backlog of reads is allowed. Re-check capabilities on connection and while connected" → CP-74, CP-73, `change_spec.md` L63: "It starts no reading of a project while the same reading of that project is still in flight"; L62: "It reads what the server offers when it connects and again while it stays connected." (see finding 7)
- `SDD.md` L160: "Validate a whole tool response before using any part of it." and "late responses cannot repaint a different project" → CP-77, CP-78, `change_spec.md` L69: "Each answer of the three readings is checked whole against the output shape the server declares"; L73: "A reply for a project that is no longer open never changes the screen."
- `SDD.md` L162: "Open a project view only on `read_journey`'s answer for the typed name." → CP-67, CP-66, `change_spec.md` L50: "and on nothing else"
- `SDD.md` L164: "On process loss, mark its projects' retained readings old, withdraw actions and keep the window responsive. Restart only the affected child" → CP-91, CP-92, `change_spec.md` L110: "An instance on another core is not touched (NFDR QC-33)."
- `SDD.md` L198: "Failure and request records use the OS log with readable fields" → CP-93, `change_spec.md` L114: "Every field a line names reads as written in the system log"
- `SDD.md` L199 and L200: "Production listens on no socket" and "Network is limited to the font service" → CP-96, `change_spec.md` L120: "A release build holds no listening socket"
- `SDD.md` L207: "Tests use committed fixtures, scripted servers and isolated settings directories." → CP-102, `change_spec.md` L102: "Each test below runs against scripted MCP stdio servers the tests commit, and no test starts the real core's server"
- `SDD.md` L326, S-1's machine bar: "`pnpm --dir web exec vitest run` and `pnpm --dir web exec playwright test tests/e2e/look-and-read.spec.ts` pass" → CP-109 for the whole Vitest run through the card's test command, `change_spec.md` L161; the named browser check is in Out of Scope, L259, as the request fences it out.
- `SRS.md` L93, FR-6: "On start, ka-desk must open on the project that was open when it last closed. If that project is gone, it must open on the list of projects instead." → CP-71, `change_spec.md` L57: "When `read_journey` refuses it, the project list stays the body."
- `SRS.md` L128, FR-29: "A part the journey server cannot give yet must keep its place and say it cannot be shown yet; it must never read as empty." → CP-80 to CP-85, `change_spec.md` L78: "In every state of this change each part keeps its place, and none is hidden." (see finding 3)
- `SRS.md` L131, FR-32: "it reads \"Walk running\" when a walk runs, and otherwise says in words that the project's state cannot be shown yet" → CP-88, `change_spec.md` L97
- `SRS.md` L164, FR-53: "When the journey server cannot be reached, the screen must say so, keep the last reading visible and marked as old" → CP-91, `change_spec.md` L104: "A line under the header says that ka-desk cannot reach KensaiApp's journey server for this instance, and when the screen was last read."
- `SRS.md` L189, NFR-1: "A change to a journey file must appear on the screen within 2 seconds" → CP-79, CP-105, `change_spec.md` L74
- `SRS.md` L190, NFR-2: "A journey server that is slow or does not answer must never freeze the window." → CP-75, `change_spec.md` L64: "The project list opens and closes, paths copy, the field takes text, and removal works."
- `SRS.md` L194, NFR-3: "It keeps the last reading marked as old, tries the server again, and clears the mark with the next reading the server gives." → CP-92, `change_spec.md` L110: "The first answer from it that passes CP-77 clears the line, and clears the old mark of each part it fills."
- `SRS.md` L203, NFR-8: "Text that comes from the journey ... must be shown as text only." → CP-86, `change_spec.md` L92: "Everything the readings and the server give is drawn as text only"
- `SRS.md` L215, NFR-14: "each failure it meets must be written to the operating system's own log" → CP-93, `change_spec.md` L114
- `SRS.md` L220, NFR-16: "A server that gains a capability on the PRD's gate list must light up the part or move that needs it without a new ka-desk installer." → CP-73, `change_spec.md` L62: "A reading the server starts to offer is used with no restart of ka-desk and no new installer" (see finding 7)
- `SRS.md` L250, DR-2: "The instance and project open when ka-desk last closed" → CP-69, `change_spec.md` L52
- `SRS.md` L259, DR-8: "An answer that fails this is not used. The part it would fill shows as old or as not shown yet, never as empty or as a guess" → CP-77, `change_spec.md` L69
- `UXD.md` L258-274, UX-F5 while the server cannot list projects → CP-61 to CP-70, `change_spec.md` L44-L53
- `UXD.md` L289-295, UX-F5 Failure/recovery: "Any project open before stays open behind the list." → CP-68, `change_spec.md` L51: "A project open before stays open behind the list."
- `UXD.md` L195-196, UX-F3 step 2: "The open station is marked \"open\" in words" → not done; Locked Answers Gap 2, `change_spec.md` L269 (finding 4)
- `UXD.md` L389-398, UX-F9 → CP-91, CP-92; its words "Reading again" are not carried (finding 2)
- `UXD.md` L415, UX-S4 Loading: "Says the journey is being read." → not carried for the time before the running part's readings first answer (finding 3)
- `UXD.md` L420, UX-S9 → CP-65, CP-68, CP-63, CP-70, `change_spec.md` L48: "a line under the instance says that the named project is being read, with the name"
- `UXD.md` L439, UX-I5: "a control named \"Copy path\". After a copy, the control reads \"Copied\"" → CP-87, `change_spec.md` L93: "the label, \"Copied\", and the copy announced without moving focus"
- `UXD.md` L445, UX-I11: "A new reading never moves keyboard focus, never clears an answer field, and never scrolls the screen." → CP-79, `change_spec.md` L74: "It never clears or changes the text in a field, and it never scrolls the screen."
- `UXD.md` L452, UX-I15 after removal: "A named project's reading still in flight for a removed instance never opens over the screen" → not carried (finding 1)
- `UXD.md` L456, UX-I17 → CP-88, `change_spec.md` L97
- `UXD.md` L457, UX-I18: "The window's title names the project and its state" → CP-90, `change_spec.md` L99
- `UXD.md` L468, UX-A4: "the \"Project name\" field and \"Open the project\"" by keyboard alone → CP-97, `change_spec.md` L124
- `UXD.md` L473, UX-A9: "losing and regaining the journey server, and a copied path" and "the server's refusal of a named project" → CP-91, CP-92, CP-87, CP-68, `change_spec.md` L109: "Losing the server is announced to assistive technology (UXD UX-A9)."
- `DESIGN.md` L469-470: the "Project name" field "stays editable while its named project is being read, because a second name replaces the first" → CP-65, `change_spec.md` L48: "Opening a second name while a reading is in flight replaces the first, under any instance."
- `DESIGN.md` L474-475: "While the journey server cannot be reached, \"Open the project\" is replaced by its reason ... and the field keeps its text" → CP-63, `change_spec.md` L46
- `CONTENT.md` L13: the rules for everything ka-desk says → Locked Answers Gap 15, `change_spec.md` L282: "The exact sentences are the change text's, under `docs/CONTENT.md`"
- `fdr.md` L64-65, R-2 and R-3 → CP-71, `change_spec.md` L57
- `fdr.md` L74, R-8: "The switcher must be reachable from the header of the project view." → CP-60, `change_spec.md` L40: "On the project view, the header's instance and project are controls."
- `fdr.md` L129, R-21 → CP-81 to CP-85
- `fdr.md` L184, R-48 → CP-79
- `fdr.md` L186, R-111 → CP-77
- `fdr.md` L187, R-123: "A late server reply must never replace a different project's display" → CP-78, CP-65, `change_spec.md` L73
- `fdr.md` L188, R-124: "When a focused control disappears, focus must move to a reachable replacement." → CP-79, CP-67, `change_spec.md` L74: "When a reading removes the control that has focus, focus goes to what takes its place, and nowhere else"
- `fdr.md` L193, R-50 → CP-91
- `fdr.md` L201-202, R-53 and R-54 → CP-87, `change_spec.md` L93: "ka-desk never opens a file or shows what is in it"
- `nfdr.md` L49-57, QC-1 → CP-99, `change_spec.md` L130
- `nfdr.md` L135-147, QC-12 → CP-99, `change_spec.md` L132
- `nfdr.md` L212-216, QC-17 → CP-77, CP-102, `change_spec.md` L138
- `nfdr.md` L218-223, QC-18 → CP-86, CP-104, `change_spec.md` L146
- `nfdr.md` L306-319, QC-26 → CP-95, CP-102 (finding 5)
- `nfdr.md` L320-330, QC-27 → CP-105, `change_spec.md` L148
- `nfdr.md` L364-367, QC-31 → Locked Answers Gap 14 and CP-108, `change_spec.md` L159
- `nfdr.md` L371-379, QC-32 → CP-105, `change_spec.md` L149
- `nfdr.md` L383-391, QC-33 → CP-91, CP-92, CP-102, CP-103, `change_spec.md` L139
- `nfdr.md` L392-397, QC-34 → CP-75, CP-102, `change_spec.md` L140
- `nfdr.md` L398-405, QC-35 → CP-105, `change_spec.md` L150
- `nfdr.md` L415-438, QC-36 → CP-93, CP-94, CP-102 (finding 6)
- `nfdr.md` L472-488, QC-39 → CP-72, CP-73, CP-102, `change_spec.md` L141
- `nfdr.md` L611-616, § 9 Behave → CP-106
- `adr/0002-reach-kensaiapp-only-as-a-client-of-the-journey-server.md` L23-27: "The core reads no journey file, runs no journey reader and no launcher" → CP-76, `change_spec.md` L65
- `adr/0005-follow-the-journey-by-asking-the-server-again-on-a-short-interval.md` L17-20: "It watches no journey file and no journey folder. Only the open project is read on the interval." → CP-74, `change_spec.md` L63
- `adr/0010-find-each-instances-core-in-kensaiapps-own-order.md` L42-46 → CP-72, `change_spec.md` L61

## Not carried

### 1. A reading in flight for a removed instance

`UXD.md` L452: "A named project's reading still in flight for a removed instance never opens over the screen, as for a replaced name (UX-F5)."
`change_spec.md` L48: "Opening a second name while a reading is in flight replaces the first, under any instance. The answer to the earlier name never opens a project and never shows its refusal"

This change adds readings that are in flight while the project list is open, and "Remove from the list" stays offered on that list (CP-63, CP-75). The spec says what happens to an earlier reading when a second name is opened, and CP-78 (L73) says what happens to a reply for a project that is no longer open. It says nothing of an opening reading whose instance is removed before the answer lands, so nothing in the spec stops that answer opening a project of an instance no longer on the list. `deferred_decisions.md` does not park it.

### 2. The words "Reading again" when the server comes back

`UXD.md` L397-398: "When the server answers again, the line goes with a movement and the words \"Reading again\""
`change_spec.md` L110: "The first answer from it that passes CP-77 clears the line, and clears the old mark of each part it fills. Getting the server back is announced"

The movement is fenced out with the motion work, but the words are not. CP-92 clears the line and announces the return without saying what the screen reads, and Locked Answers Gap 15 (L282) says "The rules pin every label the UXD and the request fix", yet its list leaves "Reading again" out. `CONTENT.md` L196 gives the same words as its Recovered example. Nothing in the spec or `deferred_decisions.md` carries them.

## Contradicted

### 3. "Nothing is running" before the running part's readings answer

`change_spec.md` L84: "**Nothing running.** When none of the above applies, the part says \"Nothing is running\" (UXD UX-S4, Empty)."
`change_request.md` L25: "what the server does not give is never shown as empty or as a guess"

The project view opens on `read_journey`'s answer alone (CP-67, L50), and *What is running now* draws on `read_change_step` and `read_walk_states` (L80). Until either of those first answers, none of CP-82's cases applies, so the fallback says "Nothing is running", which is a guess. The spec knows the window exists: CP-88 (L97) gives the header "State cannot be shown yet" for "the time before `read_walk_states` first answers". UXD UX-S4's Loading column gives the part "Says the journey is being read." (`UXD.md` L415), and CP-77's "cannot be shown yet" covers only an unusable answer, not one that has not come.

### 4. The open station's mark is dropped on a reason the spec's own record contradicts

`change_spec.md` L269: "Marking the open station on the seed's list would mean matching two readings' names, a journey rule (FDR PD-1), so it is not done."
`change_spec.md` L241: "`read_journey` gives `seed_picked`, `seed_path` (no seed name), `stations` (name, ticked, path), `trail` (name, path; one per `.md` in `journey/shukuba/trail/`), and `open_stations` (name, path, `reached_when` or null)."
`UXD.md` L195-196: "Below it, the seed being worked, by name, with its list of stations in order. The open station is marked \"open\" in words"

Gap 2 rests on the open station and the seed's stations coming from two readings. The spec's own Verified Claims say both come from the one reading, `read_journey`, each with a name and a path. The reason as written fails, and the UXD's "open" mark is dropped without being parked in `deferred_decisions.md`.

### 5. Opening and closing the list is said to be on QC-26's list, which names no such command

`change_spec.md` L119: "This change adds \"open a project\" from that list. Opening and closing the project list, and copying each new path, are carried within the list too, and no command outside it is registered."
`nfdr.md` L306-309: "The page may send the core only ka-desk's own commands: read the view, ask for a move, send an answer, add an instance, remove an instance, choose an instance's core folder, open a project, choose a folder, copy a path, set motion paused, open KensaiApp help."

"Copy a path" is on QC-26's list. Opening and closing the project list as a layer over the project view (CP-60) is not, and CP-95 does not say which listed command carries it. Where the layer's state is the core's (ADR-0004 keeps every rule of what ka-desk shows in the core), the command that opens it is one QC-26 does not allow, and the spec's statement that it is "carried within the list" is not borne out by the list it cites.

### 6. Every adapter failure must be injected, where QC-36 allows a review for one no test can make

`change_spec.md` L142: "the logger's and the adapters' error paths, in both fake sinks: ... and each failure CP-94 names, injected, with its `warn` line found in both sinks (QC-36)"
`nfdr.md` L431-433: "and named review gate at `development-implementation`, for a dropped error that no test can inject, such as a failed kill of a shell already past its limit, where no command can make the failure happen."

CP-94 (L115) names "every such failure in every adapter", including `login_environment`, which runs the owner's shell under a time limit (`nfdr.md` L515-519), the record's own example of a drop no test can make happen. CP-102 requires each of them injected at layer 2 and carries no review gate for the ones that cannot be. The spec asks for a test the record says may not be writable, and drops the record's route for that case.

## Not checkable

### 7. A newly offered reading is used, with no bound on when

`change_spec.md` L62: "It reads what the server offers when it connects and again while it stays connected." and "A reading the server starts to offer is used with no restart of ka-desk and no new installer"
`SRS.md` L220: "A server that gains a capability on the PRD's gate list must light up the part or move that needs it without a new ka-desk installer."

"Again while it stays connected" names no interval, and the rule names no time by which a newly offered reading must be used. A test that sees the reading unused after any wait has not shown the rule broken, because it may still be used later. Example row 204 (L204) has the same gap: "When the reading is offered again, both fill in with no restart."

### 8. Reopening keeps trying, with no bound on when the project opens

`change_spec.md` L57: "While the server cannot be reached, the line under the instance says so, as CP-63's line does. ka-desk keeps trying, and the project opens when `read_journey` answers."
`change_request.md` L22: "On reopening, ka-desk returns to the same project from its one setting."

The 2-second bar of CP-79 and the interval of CP-74 apply to the open project only (L63: "It reads only the open project on that interval"), and the reopened project is not open yet. "Keeps trying" names no interval, so no test can show the project failing to open once the server answers.

## Points at the wrong rule

### 9. CP-63 cites CP-82 for a server that cannot be reached

`change_spec.md` L46: "\"Open the project\" is withdrawn while its instance's journey server cannot be reached (CP-82)."
`change_spec.md` L80: "**CP-82:** *What is running now* draws on two readings, and each line on one of them."

CP-82 is the running part and says nothing of a server that cannot be reached. The rule that says when a server counts as lost is CP-91 (L103). A reader who follows the citation finds no definition of the state the control is withdrawn in.

### 10. CP-77 marks an unusable answer old "as CP-82 marks it"

`change_spec.md` L69: "The part it would fill keeps its previous value, marked old as CP-82 marks it."
`change_spec.md` L80: "**CP-82:** *What is running now* draws on two readings, and each line on one of them."

CP-82 marks nothing old. The old mark, "in words with the time it was read", is CP-91's (L105). The rule leaves the form of the mark to a rule that does not state it.

### 11. CP-77 writes "CP-84's line" for each unusable answer

`change_spec.md` L69: "Each unusable answer writes CP-84's line."
`change_spec.md` L90: "**CP-84:** *What comes next* says the seeds not yet picked cannot be shown yet, and never says that there are none"

CP-84 is the *What comes next* part and has no line to write. The log line for an unusable answer is CP-93's (L114: "an answer CP-77 does not use"), as the example at L199 cites it. Read as written, CP-77 asks for a line nothing defines.

### 12. CP-89 cites CP-90 for an old reading

`change_spec.md` L98: "**CP-89:** While the reading is old (CP-90), the header's state keeps its words, marked \"old\" in words beside them"
`change_spec.md` L99: "**CP-90:** On the project view, the window's title names the project and its state, in the header's words, the old mark included"

CP-90 is the window's title and does not say when a reading is old. That is CP-91 (L103-105). The header's old mark is tied to a rule that does not define its trigger.
