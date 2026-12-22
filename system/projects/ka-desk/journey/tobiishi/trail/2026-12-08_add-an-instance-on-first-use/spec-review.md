# Spec review: 2026-12-08_add-an-instance-on-first-use

Read at 72719b4b.

**Read:** `change_request.md`, `change_spec.md`, `deferred_decisions.md`, `project.md`, `docs/CONTENT.md`, `docs/DESIGN.md`, `docs/PRD.md`, `docs/SDD.md`, `docs/SRS.md`, `docs/UXD.md`, `docs/architecture_decisions.md`, `docs/fdr.md`, `docs/fdr_decisions.md`, `docs/nfdr.md`, `docs/adr/0001-build-a-rust-core-and-a-web-surface-in-a-tauri-window.md`, `docs/adr/0002-reach-kensaiapp-only-as-a-client-of-the-journey-server.md`, `docs/adr/0003-run-one-journey-server-for-each-kensaiapp-core-in-use.md`, `docs/adr/0004-keep-every-rule-in-the-core-and-let-the-surface-only-draw.md`, `docs/adr/0005-follow-the-journey-by-asking-the-server-again-on-a-short-interval.md`, `docs/adr/0006-draw-the-scene-and-its-motion-in-the-page-with-css.md`, `docs/adr/0007-write-the-surface-in-typescript-with-no-component-framework.md`, `docs/adr/0008-split-the-code-into-two-rust-crates-and-one-web-package.md`, `docs/adr/0009-reach-the-real-core-in-tests-through-a-bridge-built-only-for-tests.md`, `docs/adr/0010-find-each-instances-core-in-kensaiapps-own-order.md`, `docs/adr/README.md`

**Spec digest:** 07c4b23625393822

**Findings:** 6

## Coverage map

### The request

- `change_request.md` L12: "This change makes ka-desk open a real window" → CP-1, `change_spec.md` L37: "ka-desk opens in a window of its own, not in a browser tab (FDR R-1). The window is an ordinary macOS window that fills the visible area of the screen it opens on"
- `change_request.md` L12: "lets the owner get one KensaiApp instance onto its list" → CP-13 and CP-15, `change_spec.md` L55: "While no instance is listed, the body is the first-use screen. It is headed "Add a KensaiApp instance", says in one line what an instance is, offers "Choose an instance folder…"", and L57: "A folder the owner chooses joins the list at once and is saved in the setting before ka-desk looks for its core."
- `change_request.md` L12: "and keep it there, on first use" → CP-28, `change_spec.md` L84: "ka-desk keeps exactly one settings file between runs, in the operating system's per-user config folder for the app"
- `change_request.md` L12: "it builds the first-use part of that slice end to end through the parts SDD § 3 names: `app-entry` (the Tauri window and typed handlers), `instance-session`, `local-environment`, `local-settings`, `native-services` (the folder chooser, system logging, window title), `surface-bridge` and a first `view-renderer`". Two readings. (a) It names which of the SDD's parts the change reaches, so the spec must carry the behaviour each part gives. (b) It asks the spec to name the parts. The spec carries reading (a), and names no part, which is the design's (CP-54). By behaviour: the window, CP-1, `change_spec.md` L37; the folder chooser, CP-14, L56: "opens macOS's ordinary folder chooser"; system logging, CP-39, L98: "writes one line to the macOS system log, under ka-desk's bundle identifier"; the window title, CP-4, L40: "The window's title also names no project and none of those words"; the setting, CP-28 to CP-34, L84–L90; the environment, CP-8, CP-9 and CP-16, L47–L48 and L58–L63; the typed handlers and the bridge, CP-38, L97: "The page can send the core only commands on NFDR QC-26's list"; the renderer, CP-2, L38: "The body is one of four screens".
- `change_request.md` L16: "ka-desk checks that the tools KensaiApp needs are on the Mac, through the login PATH" → CP-8 and CP-9, `change_spec.md` L47: "ka-desk's list of needed tools is exactly Claude Code, git and uv", and L48: "When ka-desk opens, it runs the owner's login shell once … It takes only `PATH` from that shell's output"
- `change_request.md` L16: "When one is missing, the missing-tools screen (UX-S12) names each one and how to get it" → CP-10, `change_spec.md` L49: "It names each missing tool by its name on the list, "Claude Code", "git" or "uv" … Each named tool points to KensaiApp's address, as CP-5 shows it."
- `change_request.md` L16: "checks again on "Check again" and each time the window comes to the front" → CP-11, `change_spec.md` L50: "When the owner presses "Check again", and each time ka-desk's window comes to the front, ka-desk looks for each tool again"
- `change_request.md` L17: "With no instance listed, the first-use screen (UX-S10) offers "Choose an instance folder…"" → CP-13, `change_spec.md` L55: "While no instance is listed, the body is the first-use screen. … offers "Choose an instance folder…""
- `change_request.md` L17: "which opens macOS's ordinary folder chooser" → CP-14, `change_spec.md` L56: ""Choose an instance folder…" opens macOS's ordinary folder chooser."
- `change_request.md` L17: "and points an owner with no KensaiApp to `https://github.com/eyalgo/kensaiapp`" → CP-13 and CP-5, `change_spec.md` L55: "points an owner with no KensaiApp to KensaiApp's address, as CP-5 shows it", and L41: "it shows the address `https://github.com/eyalgo/kensaiapp` in full"
- `change_request.md` L18: "The chosen folder joins the list at once, before any reading." → CP-15, `change_spec.md` L57: "A folder the owner chooses joins the list at once and is saved in the setting before ka-desk looks for its core."
- `change_request.md` L18: "ka-desk finds that instance's core as a host (it holds one) or a satellite (it names one), without asking." → CP-16 and CP-17, `change_spec.md` L59–L60: "When the instance's `.env` has a `CORE=` line with a value, that line decides. … Else, when the instance holds a `core/` folder, that folder decides.", and L64: "An instance whose core step 1 or step 2 of CP-16 finds is never met with a question about where KensaiApp is"
- `change_request.md` L18: "When none is found, the core-choosing screen asks the owner to choose KensaiApp's folder for that instance" → CP-19, `change_spec.md` L69: "The core-choosing screen says ka-desk cannot find KensaiApp for the instance … It offers "Choose KensaiApp's folder…""
- `change_request.md` L18: "and the chosen core is kept with the instance" → CP-22, `change_spec.md` L72: "When the chosen folder holds both entries, ka-desk keeps it with the instance in the setting"
- `change_request.md` L19: "The listed instance offers "Remove from the list"" → CP-25, `change_spec.md` L78: "Each instance offers "Remove from the list""
- `change_request.md` L19: "which asks first" → CP-27, `change_spec.md` L80: ""Remove from the list" asks for confirmation in place first."
- `change_request.md` L19: "and touches no folder" → CP-27 and CP-3, `change_spec.md` L80: "Nothing in the instance's folder or in any core folder changes", and L39: "Adding, keeping or removing an instance changes nothing in its folder"
- `change_request.md` L20: "The one setting holds only the instance folder entries, the optional chosen cores and the last-open selection" → CP-28, `change_spec.md` L84: "It holds exactly these things. … It holds nothing else"
- `change_request.md` L20: "validated whole" → CP-29, `change_spec.md` L85: "ka-desk validates the whole setting before it applies any part of it."
- `change_request.md` L20: "and replaced atomically" → CP-30, `change_spec.md` L86: "Every save replaces the whole setting atomically, so a failed save leaves the file exactly as it was."
- `change_request.md` L20: "On reopening, the listed instance is back." → CP-28 with CP-25, `change_spec.md` L84: "ka-desk keeps exactly one settings file between runs", and L78: "The project list shows each listed instance by its folder's name"; exercised by the example at L161
- `change_request.md` L20: "A damaged setting is set aside unchanged" → CP-32, `change_spec.md` L88: "ka-desk first moves it, with its contents unchanged, to a new name beside it that no file holds yet"
- `change_request.md` L20: "and the screen says where it was put (UX-S13)" → CP-32, `change_spec.md` L88: "It shows the path where the old file now is, with "Copy path""
- `change_request.md` L21: "Failures go to the OS log with readable fields" → CP-39, `change_spec.md` L98: "Each failure the core meets in this change writes one line to the macOS system log … every named field reads as written in the system log"
- `change_request.md` L21: "the app opens no listening socket in a production build" → CP-37, `change_spec.md` L96: "A release build holds no listening socket."
- `change_request.md` L21: "and uses no network beyond the font service (SDD § 4)" → CP-35, `change_spec.md` L94: "The only thing ka-desk reaches on the network is the web font service, for its two typefaces."
- `change_request.md` L23: "nothing on the screen asks for a move or sends an answer" → CP-3, `change_spec.md` L39: "No screen of this change offers a move control or an answer field"
- `change_request.md` L23: "and the app writes no journey file" → CP-3, `change_spec.md` L39: "ka-desk writes no file … inside any journey folder."
- `change_request.md` L23: "no project list is ever worked out from folders" → CP-25, `change_spec.md` L78: "The list shows no project, and it is not worked out from any folder"
- `change_request.md` L23: "no state is judged from a folder's files (whether a folder is an instance is the server's to say, so the folder is listed as chosen)" → CP-15, `change_spec.md` L57: "ka-desk judges nothing about whether the folder is an instance from the folder's files, and it does not mark the folder or refuse it"
- `change_request.md` L23: "what ka-desk cannot know is never shown as empty or as a guess" → CP-25 and CP-12, `change_spec.md` L78: "Under each instance a line says its projects cannot be listed yet", and L51: "until the first look for the tools ends, the body says ka-desk is checking for the tools KensaiApp needs"
- `change_request.md` L23: "the NFDR's Behave layer is not added, since the project card has not made that call" → contradicted by CP-52, `change_spec.md` L131: "Every Behave scenario under the product's `.behave` passes", and recorded under Locked Answers, Gap 1, L233: "That premise does not hold at the base." The reason holds against the records: `docs/nfdr.md` L573 reads "**Behave:** behave", L578 reads "**Behave way in:** browser", and `docs/SDD.md` L207 binds every slice to "Keep the specification layer through Behave and the test bridge". No finding.
- `change_request.md` L25: "the "Project name" field, opening a project on `read_journey`" → Out of Scope, `change_spec.md` L219: "**The "Project name" field and opening a project.**"; parked in `deferred_decisions.md` L7
- `change_request.md` L25: "the journey server connection and its three readings" → Out of Scope, `change_spec.md` L220: "**The journey server.** This covers starting a server for a core, the three readings"; parked in `deferred_decisions.md` L14
- `change_request.md` L25: "the project view in the approved look with its scene, panels and trail band" → Out of Scope, `change_spec.md` L221: "**The project view, the header's project and state words, live updates and the timing proof.**"; parked in `deferred_decisions.md` L21
- `change_request.md` L25: "live updates and the timing proof" → Out of Scope, `change_spec.md` L221 (same line)
- `change_request.md` L25: "motion and its pause" → Out of Scope, `change_spec.md` L222: "**Motion and the pause control.**"; parked in `deferred_decisions.md` L28
- `change_request.md` L25: "reopening on the last-open project" → Out of Scope, `change_spec.md` L223: "**Reopening on the last-open project.**"; parked in `deferred_decisions.md` L35
- `change_request.md` L25: "the `look-and-read.spec.ts` browser check" → Out of Scope, `change_spec.md` L225: "**`web/tests/e2e/look-and-read.spec.ts`.**"
- `change_request.md` L25: "and the owner's sign-off" → Out of Scope, `change_spec.md` L227: "**The owner's sign-off on a real Mac.** This is the station's, not a change's."
- `change_request.md` L25: "The setting may already hold the last-open selection's shape; restoring a project from it is the next unit's." → CP-34, `change_spec.md` L90: "This change never sets the last-open selection. A save writes back the last-open selection exactly as it was read … The selection never opens anything in this change"
- `change_request.md` L27: "every check in the project card's test command passes today and must pass after it" → CP-55, `change_spec.md` L134: "The project card's `Test command:` passes after the change, run from the instance's root, as it passes before it"

### The records

- `docs/PRD.md` L168–L171: "the first-use screen and the screen that asks for an instance's core each point to KensaiApp's repository, `https://github.com/eyalgo/kensaiapp`, every time" → CP-13 and CP-19, `change_spec.md` L55 and L69: "points to KensaiApp's address, as CP-5 shows it"
- `docs/PRD.md` L181: "ka-desk writes no file inside a journey folder, ever." → CP-3, `change_spec.md` L39
- `docs/PRD.md` L298–L301: "Only when an instance's core cannot be found does ka-desk ask the owner to choose it … A core the owner chose this way is kept with that instance in the list" → CP-17 and CP-22, `change_spec.md` L64 and L72
- `docs/SRS.md` L88 FR-1: "ka-desk must run in a window of its own" → CP-1, `change_spec.md` L37
- `docs/SRS.md` L94 FR-7: "On first use, the list of instances must be empty. The screen must offer to add an instance by choosing its folder, and must point to how to get KensaiApp." → CP-13, `change_spec.md` L55
- `docs/SRS.md` L98 FR-8: "Adding it only puts the folder on the list; it creates nothing and changes nothing in the folder." → CP-15 and CP-3, `change_spec.md` L57 and L39
- `docs/SRS.md` L99 FR-9: "ka-desk must not judge it from the folder's files itself." → CP-15, `change_spec.md` L57
- `docs/SRS.md` L100 FR-10: "An instance whose folder is gone … must stay on the list marked as missing until the owner removes it. The owner must be able to remove any instance" → CP-26 and CP-27, `change_spec.md` L79: "a listed instance whose folder is gone is marked "Missing" in words. It stays listed until the owner removes it", and L80. Its "or is not an instance" half is parked, `deferred_decisions.md` L14.
- `docs/SRS.md` L106–L112 FR-13 to FR-19 → CP-16, CP-17, CP-19 to CP-22, `change_spec.md` L58–L72
- `docs/SRS.md` L116 FR-20: "A tool is on the computer when the owner's login shell finds it … A file that only offers to install the tool … does not count as the tool." → CP-8, `change_spec.md` L47: "`/usr/bin/git` counts as git only when the developer-tools check finds Apple's developer tools"
- `docs/SRS.md` L117–L118 FR-21, FR-22 → CP-10, `change_spec.md` L49: "It offers no move and no answer, and ka-desk installs nothing"
- `docs/SRS.md` L132 FR-33: "it must show the file's path with a control that copies it. ka-desk must never display a file's contents." → CP-6, `change_spec.md` L42
- `docs/SRS.md` L175–L176 FR-60, FR-61 → CP-42 and CP-43, `change_spec.md` L104–L105
- `docs/SRS.md` L181–L183 FR-63 to FR-65 → CP-28, CP-31, CP-32, `change_spec.md` L84, L87, L88
- `docs/SRS.md` L195 NFR-4: "A failure that reaches one instance, such as its core not being found …, must not stop the owner using another instance." → not carried for a setting that lists several instances (finding 4)
- `docs/SRS.md` L197 NFR-17, L201 NFR-6, L202 NFR-7, L203 NFR-8 → CP-36, CP-35, CP-37, CP-7, `change_spec.md` L95, L94, L96, L43
- `docs/SRS.md` L204 NFR-9: "From an instance's `.env` file, ka-desk must take only the value of the `CORE=` line." → CP-16 and CP-40, `change_spec.md` L63: "From the `.env` file ka-desk takes the value of that line and nothing else", and L99
- `docs/SRS.md` L205 NFR-10: "The only file ka-desk writes is its own setting (FR-63), and a set-aside copy of it (FR-65)." → CP-3 and CP-50, `change_spec.md` L39 and L128: "wrote no file but the settings file and a set-aside copy of it under the temporary home"
- `docs/SRS.md` L214 NFR-13: "Every failure the owner can act on must be shown on the screen in words, naming what failed. That covers … a missing tool, a core that cannot be found or cannot serve, … and an unreadable setting." → CP-10, CP-19 to CP-21, CP-32, `change_spec.md` L49, L69–L71, L88
- `docs/SRS.md` L215 NFR-14 → CP-39, `change_spec.md` L98
- `docs/SRS.md` L249 DR-1: "The missing mark is worked out on each run and is not kept" → CP-26, `change_spec.md` L79: "The mark is not saved"
- `docs/SRS.md` L260 DR-9, L261 DR-10 → CP-16 and CP-29, `change_spec.md` L63 and L85
- `docs/fdr.md` L58 R-1, L66 R-4, L67 R-89 → CP-1 and CP-13, `change_spec.md` L37 and L55
- `docs/fdr.md` L75 R-9, L76 R-112, L79 R-12 → CP-15, CP-3, CP-27, `change_spec.md` L57, L39, L80
- `docs/fdr.md` L83–L89 R-13, R-14, R-76 to R-78, R-113, R-114 → CP-28 to CP-33, `change_spec.md` L84–L89
- `docs/fdr.md` L93–L101 R-79 to R-83, R-94 to R-96 → CP-16, CP-17, CP-19 to CP-22, `change_spec.md` L58–L72
- `docs/fdr.md` L106–L115 R-84 to R-87, R-97 to R-100, R-106, R-107 → CP-8, CP-10, CP-19, `change_spec.md` L47, L49, L69
- `docs/fdr.md` L201–L202 R-53, R-54 → CP-6, `change_spec.md` L42
- `docs/fdr.md` L215 R-60 → CP-41, `change_spec.md` L100
- `docs/fdr.md` L221–L224 R-62 to R-65 → CP-42 and CP-43, `change_spec.md` L104–L105
- `docs/fdr.md` L229–L230 R-66, R-67 → CP-35 and CP-36, `change_spec.md` L94–L95
- `docs/UXD.md` L82–L87, § 4 items 1 to 3: "The core-choosing screen (UX-S11), when the project to open belongs to an instance whose KensaiApp core cannot be found." → CP-2, `change_spec.md` L38, which states another trigger (finding 4)
- `docs/UXD.md` L421 UX-S10 → CP-13 and CP-18, `change_spec.md` L55 and L65: "the screen says ka-desk is looking for that instance's KensaiApp"
- `docs/UXD.md` L422 UX-S11: Success and Error → CP-19 to CP-21, `change_spec.md` L69–L71; Loading, "Checking a chosen folder: says so." → not carried (finding 2)
- `docs/UXD.md` L423 UX-S12 → CP-10 and CP-11, `change_spec.md` L49–L50
- `docs/UXD.md` L424 UX-S13: "It stays until the owner closes it or adds an instance." → CP-32, `change_spec.md` L88
- `docs/UXD.md` L439 UX-I5 → CP-6, `change_spec.md` L42
- `docs/UXD.md` L449–L452 UX-I15 → CP-27, `change_spec.md` L80
- `docs/UXD.md` L457 UX-I18: "ka-desk opens, each time, in an ordinary window that fills the visible area of the screen it opens on" → CP-1, `change_spec.md` L37
- `docs/UXD.md` L459 UX-I20 → CP-5, `change_spec.md` L41
- `docs/UXD.md` L460 UX-I21 → CP-36, `change_spec.md` L95
- `docs/UXD.md` L466–L469 UX-A2 to UX-A5 → CP-42 and CP-43, `change_spec.md` L104–L105
- `docs/UXD.md` L470 UX-A6 → CP-44, `change_spec.md` L106 (finding 5, against `docs/DESIGN.md` L440)
- `docs/UXD.md` L473 UX-A9: "a copied path … An instance's removal is announced" → CP-6 and CP-27, `change_spec.md` L42: "The copy is announced to assistive technology without moving focus", and L80: "The removal is announced to assistive technology"
- `docs/UXD.md` L474 UX-A10: "Every control has a name in text that holds its visible label" → CP-44, `change_spec.md` L106; its "The window's title names the project and its state (2.4.2)" → not carried for the screens of this change (finding 1)
- `docs/UXD.md` L475 UX-A11 → CP-44, `change_spec.md` L106 (finding 6)
- `docs/UXD.md` L731–L734 RN-18: "the fence's criterion 2.4.2 needs a title that names the screen" → not carried (finding 1)
- `docs/DESIGN.md` L325–L327: "Load Space Grotesk 500/700 and Inter 400/500/600 from the font service, with immediate fallback display. … A failed font load has no blocking notice and never holds a control back" → CP-36, `change_spec.md` L95
- `docs/DESIGN.md` L440–L442: "Every actionable target is at least 44px high and 44px wide" → contradicted by CP-44 (finding 5)
- `docs/DESIGN.md` L292–L294, L363–L364, L492–L495, L562 → not carried (finding 3)
- `docs/CONTENT.md` L172: "`Checking KensaiApp's folder` while checking the chosen folder (UX-S11)." → not carried (finding 2)
- `docs/CONTENT.md` L211: "Removing an instance must say that only the list entry and its chosen KensaiApp folder setting are forgotten. It must not suggest deleting the folder" → CP-27, `change_spec.md` L80: "The confirmation says that the folder is not touched. It says that a KensaiApp folder chosen for the instance is forgotten with it."
- `docs/CONTENT.md` L222: "Every screen title must say which screen is open." → not carried (finding 1)
- `docs/CONTENT.md` L227: "A repository link required by the UXD must keep the full address visible and copyable (UX-I20)." → CP-5, `change_spec.md` L41
- `docs/SDD.md` L144: "Persist only instance folder entries, optional chosen cores and last-open instance/project. Keep missing marks and discovered cores transient. Validate the entire setting before applying it" → CP-28, CP-29, `change_spec.md` L84–L85
- `docs/SDD.md` L196–L200, the CTO conditions on persistence, core discovery, logging, the socket and the network → CP-3, CP-16, CP-28, CP-35, CP-37, CP-39, `change_spec.md` L39, L63, L84, L94, L96, L98
- `docs/SDD.md` L203: "Expose the public help address through a native command with one fixed destination" → CP-5 and CP-38, `change_spec.md` L41 and L97: "The help command takes no destination from the page"
- `docs/SDD.md` L205: "Preserve a damaged setting before creating a replacement, using a unique destination and no overwrite. If preservation fails, keep the original untouched, report the failure and prohibit saving over it." → CP-32 and CP-33, `change_spec.md` L88–L89
- `docs/SDD.md` L207: "Keep the specification layer through Behave and the test bridge" → CP-50 and CP-52, `change_spec.md` L127 and L131
- `docs/SDD.md` L211: "Apply UXD § 7 and § 8 to every implemented screen" → CP-42 to CP-44, `change_spec.md` L104–L106
- `docs/nfdr.md` L45 QC-1, L89–L107 QC-5 to QC-7, L131 QC-12, L237 QC-22's structural half, L308 QC-28, L491 QC-44's structural half → CP-45, `change_spec.md` L110
- `docs/nfdr.md` L79 QC-4, L107–L121 QC-8 to QC-10, L143 QC-13's structural half, L205 QC-18 → CP-47, `change_spec.md` L112
- `docs/nfdr.md` L125 QC-11 → CP-46, `change_spec.md` L111
- `docs/nfdr.md` L211 QC-19, L225 QC-21, L237 QC-22, L283 QC-26, L317 QC-29, L335 QC-30, L369 QC-34, L392 QC-36, L456 QC-40, L466 QC-41, L482 QC-43, L491 QC-44 → CP-48, `change_spec.md` L113–L125, and the rules each realizes (CP-35, CP-16, CP-21, CP-40, CP-38, CP-28 to CP-33, CP-9, CP-39, CP-37, CP-8)
- `docs/nfdr.md` L225 QC-21 and L466 QC-41, layer 1 → CP-49, `change_spec.md` L126
- `docs/nfdr.md` L297 QC-27 and L375 QC-35 → CP-50, `change_spec.md` L127–L129
- `docs/nfdr.md` L248 QC-23 → CP-53, `change_spec.md` L132
- `docs/nfdr.md` L55 QC-2, L169 QC-15, L256 QC-24, L260 QC-25, L341 QC-31, L178 QC-42 → CP-54, `change_spec.md` L133
- `docs/nfdr.md` L573 and L578, the Behave line and its way in → CP-52, `change_spec.md` L131
- `docs/adr/0009-reach-the-real-core-in-tests-through-a-bridge-built-only-for-tests.md` L20–L25 → CP-37, CP-50, CP-52, `change_spec.md` L96, L127, L131
- `docs/adr/0010-find-each-instances-core-in-kensaiapps-own-order.md` L30–L40 → CP-16, `change_spec.md` L58–L63
- `docs/adr/0004-keep-every-rule-in-the-core-and-let-the-surface-only-draw.md` L17–L21 → CP-38 and CP-54, `change_spec.md` L97 and L133

## Not carried

### 1. No rule makes the window title say which screen is open

`docs/CONTENT.md` L222: "Every screen title must say which screen is open."
`docs/UXD.md` L733–L734: "the fence's criterion 2.4.2 needs a title that names the screen"
`change_spec.md` L40: "The window's title also names no project and none of those words. The exact words of the header and the title come from the change's text, under the product's `docs/CONTENT.md` (UXD UX-S2, UX-I18)."

The request names the window title among the parts this change builds (`change_request.md` L12: "`native-services` (the folder chooser, system logging, window title)"). CP-4 says only what the title must not name, and hands its words to the change's text. No rule says the title identifies the screen open: the missing-tools screen, the first-use screen, the core-choosing screen or the project list. A title that reads the same on all four would pass every rule in the spec and fail the records' requirement. No test written from CP-4 checks that the title changes when the body changes by CP-2.

### 2. The core-choosing screen has no checking state while ka-desk checks a chosen folder

`docs/UXD.md` L422: "| UX-S11 | **The core-choosing screen** | n/a — it appears only for an instance with no core found. | Checking a chosen folder: says so. |"
`docs/CONTENT.md` L172: "`Checking KensaiApp's folder` while checking the chosen folder (UX-S11)."
`change_spec.md` L65: "While ka-desk looks for a chosen folder's core, the screen says ka-desk is looking for that instance's KensaiApp (UXD UX-S10, Loading)."

CP-18 gives a checking state to the first-use screen while ka-desk looks for an instance folder's core. Nothing gives one to the core-choosing screen while ka-desk checks the folder the owner chose as KensaiApp's folder. CP-21 and CP-22 (L71–L72) go straight from the choice to a refusal or to the next body. The records name this state for UX-S11 and give it its words. The spec carries it nowhere and does not park it in `deferred_decisions.md`.

### 3. DESIGN.md's rules for the setup screens and the remove control are carried nowhere

`docs/DESIGN.md` L363–L364: "Setup screens use one panel up to 560px wide, centred horizontally below the same header; long errors grow vertically."
`docs/DESIGN.md` L292–L294: "An unavailable waiting kind, an old reading, a refusal and a missing tool use ink and muted text on paper, without the waiting colour"
`docs/DESIGN.md` L492–L494: "Every instance on the project list carries "Remove from the list" as an ordinary {components.button}, never waiting red or another danger colour"
`change_spec.md`: no line names it. The nearest words are L105: "A colour never carries a meaning alone, and its word is beside it, "Missing" included (FDR R-62; UXD UX-A3)."

The four screens this change draws are setup screens in DESIGN.md's sense, and it adds the project list's "Remove from the list". DESIGN.md is settled, and it places requirements on exactly these: the setup panel's width and place, the missing-tools screen's colours, and the remove control's treatment. The spec states none of them, cites DESIGN.md nowhere, and its section "Checks the product's records require of this change" (L108–L134) draws on the NFDR alone. A missing-tools screen in waiting red, or a red "Remove from the list", would pass every rule the spec states.

## Contradicted

### 4. CP-2's trigger for the core-choosing screen holds every other listed instance behind one instance with no core

`change_spec.md` L38: "The core-choosing screen comes next, while a listed instance that is not marked "Missing" has no core found by CP-16 and no usable kept core. Otherwise the body is the project list."
`docs/UXD.md` L86–L87: "**The core-choosing screen** (UX-S11), when the project to open belongs to an instance whose KensaiApp core cannot be found."
`docs/SRS.md` L195: "**NFR-4:** A failure that reaches one instance, such as its core not being found or its journey server failing, must not stop the owner using another instance."

The UXD ties the core-choosing screen to the project being opened. CP-2 ties it to any listed instance. The spec also has ka-desk show a valid setting that lists several instances whole (L78, L224: "A valid setting that lists more than one instance is still shown whole (CP-25)"). With two listed instances, one of them with no core, CP-2 makes the core-choosing screen the body for as long as that instance lacks one. The project list that holds the other instance, and that instance's "Remove from the list", cannot be reached. That is one instance's core not being found stopping the owner using another, which NFR-4 forbids. CP-19 (L69) names "the instance" and does not say which one it names when two instances have no core. No Locked Answer records the divergence from UXD § 4.

### 5. CP-44 sets a smaller target than the product's design language allows

`change_spec.md` L106: "Every target is at least 24 by 24 CSS pixels, or spaced as WCAG 2.2's 2.5.8 allows (UXD UX-A6)."
`docs/DESIGN.md` L440–L442: "Every actionable target is at least 44px high and 44px wide; long labels wrap and grow taller. The component height tokens are minimum heights, not clipping heights (approved `tokens.css:36`, tightened from UX-A6)."

DESIGN.md tightens UX-A6 to 44 by 44 for every actionable target. CP-44 states the looser WCAG floor as this change's rule, and its "or spaced" clause accepts a target under 24 pixels. A 30-pixel "Copy path" control, or a spaced 20-pixel one, passes CP-44 and breaks DESIGN.md. The spec records no Locked Answer for the difference.

## Not checkable

### 6. CP-44's narrow-window clause has no width, and "nothing … is lost" has no measure

`change_spec.md` L106: "With text enlarged to 200%, and in a narrow window, nothing on a screen of this change is lost, and no screen scrolls in two directions (UXD UX-A11)."
`docs/DESIGN.md` L345–L347: "At widths below 960 CSS pixels, use one column … At an effective width of 320px keep the same text and control sizes, wrap rows and scroll vertically only."
`docs/UXD.md` L475: "In a narrow window, or at high zoom, the parts stack into one column in the order of prominence, with no scrolling in two directions (1.4.10)."

"A narrow window" names no width, so no test can say which window it must be checked at. One run could pass at 600 pixels and another fail at 320, and both would be reading the rule as written. The records give the width, 320 CSS pixels, through DESIGN.md and through WCAG 1.4.10, which UX-A11 cites. "Nothing … is lost" names no result a reader could observe, such as every control and every line of text still present and reachable. The clause on two-direction scrolling is checkable once a width is named. The rest of the clause is not checkable as written.
