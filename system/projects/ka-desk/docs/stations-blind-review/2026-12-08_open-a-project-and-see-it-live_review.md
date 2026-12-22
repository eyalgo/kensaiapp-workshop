# Blind review: the route of 2026-12-08_open-a-project-and-see-it-live

Read at `409d93a2a8bc62cfa03112eeda43006096a8ee02`, by a fresh run that did not cut the route. Line
numbers (L…) refer to the seed unless another file is named. S1 = `look-and-read` (L21).

**Route digest:** bad1aa2a2ac83465
**Findings:** 15

The seed records one ruling by the definition this review applies: L9, "The owner ordered this slice
first on 2026-12-08 … This slice needs no server contract beyond the three readings." L13's "Carry
S-1's complete *Reached when*, including its machine bar, and §§ 2–4" is not attributed to the owner,
but it is the seed's own statement of what its route must carry, so its parts are mapped below as
listed parts. The clauses of SDD § 6 S-1's *Reached when* are taken from
`products/ka-desk/docs/SDD.md:L326`.

S1's bar opens "all of SDD § 6 S-1, delivered and its *Reached when* met whole" and then lists what
that means in its own words. Where only that opening reference carries an item, the map says "by
reference only". § 6 explains why the review counts those items as findings.

## 0. Coverage map

**The ruling (L9)**

- The owner ordered this slice first → S1 is the seed's only station. Nothing in a bar is needed for this.
- "This slice needs no server contract beyond the three readings" → S1: "the project view's parts
  from the three readings only".

**`## What it is` (L5, L7)**

- "the owner adds an instance through the folder chooser" → S1: "add an instance through the folder
  chooser".
- "names one project" → S1: "open a project by typed name on `read_journey` alone".
- "sees that project's journey drawn live" → S1: "a change on disk within 2 seconds at tracker18's
  size and with 79 trail stations".
- "in the approved look" → by reference only. No word of S1's list says "approved look" (finding 2.1).
- "with no control that asks for a move" → S1: "no move or answer control".
- "What is shown comes only from the three readings" → S1: "the project view's parts from the three
  readings only".
- "What the server cannot give (… the finish line, the seeds not yet picked) is shown as unable to be
  shown yet" → S1: "finish-line and seeds-not-picked saying they cannot be shown yet".
- "What the server cannot give (what waits on the owner …) is shown as unable to be shown yet, never
  as empty" → S1 says only: "\"Nothing waits on you that ka-desk can show\"" (finding 2.7).
- "Serves the Way `show-it-real`: the window shows a real project's journey as it is on disk, and
  says plainly what it cannot show" → S1: "a development build on a real Mac opening one of the
  owner's real projects through the real server", and the "cannot be shown yet" parts above.
- "serves `design-to-the-edge` through the scene, its depth and its stoppable motion" → S1: "the
  scene with depth, pause and macOS reduced motion each stopping all motion".
- "Rests on SDD §§ 2–4 and no earlier slice" → no earlier slice: S1 is the first station, and no bar
  is needed. §§ 2–4: only partly carried (finding 1.2).
- Moves toward the PRD bar Live → S1: "a change on disk within 2 seconds at tracker18's size and with
  79 trail stations".
- Moves toward Finds KensaiApp by itself → S1: "find its core as host or satellite or let the owner
  choose".
- Moves toward Says what is missing → S1: "the missing-tools screen".
- Moves toward Motion can be stopped → S1: "pause and macOS reduced motion each stopping all motion".
- Moves toward Shows the design → S1: "the owner seeing the scene, the parts and a live change and
  stopping the motion (the owner's sign-off is theirs, no test stands in)".

**L13's listed parts: S-1's *Reached when*, clause by clause (`products/ka-desk/docs/SDD.md:L326`)**

- "add an instance through the ordinary folder chooser" → S1: "add an instance through the folder
  chooser".
- "Find its core as a host or a satellite, or choose one when none is found" → S1: "find its core as
  host or satellite or let the owner choose".
- "See the missing-tools screen when a needed tool is absent" → S1: "the missing-tools screen".
- The "Project name" field: its label, its place beside the line saying projects cannot be listed
  yet, "Open the project" or Enter, the control offered only once the field holds text and withdrawn
  with the reason while the server cannot be reached, focus in the field, Escape closing the list,
  and the folder joining the list before any reading → by reference only. S1 says only "open a
  project by typed name" (finding 2.3).
- "The project opens on `read_journey`'s answer for the typed name" → S1: "open a project by typed
  name on `read_journey` alone".
- The refusal "in its words, with the typed name kept and focus in the field. The instance is not
  marked missing" → S1: "a refusal shown in the server's words (name kept, instance not marked
  missing". "focus in the field" is by reference only (finding 2.4).
- "the refusal is not read as 'has no journey yet'" → by reference only (finding 2.4).
- "An answer from `read_change_step` or `read_walk_states` alone opens nothing" → S1: "on
  `read_journey` alone". "and is not shown as the named project's state while `read_journey` is
  refused" → by reference only (finding 2.4).
- "'Remove from the list', which asks first" → S1: "\"Remove from the list\" asking first". "and
  touches no folder" is by reference only (finding 2.5).
- "ka-desk never works the list out from folders" → by reference only (finding 2.5).
- "the scene with its depth" → S1: "the scene with depth". "the panels" → S1: "the project view's
  parts". "the trail band" → S1: "trail counts".
- "What is running now names the running step and its place in the chain, with no role" → S1:
  "running now". The rest is by reference only (finding 2.6).
- "Where the project stands shows the open station and the seed being worked with its stations; the
  finish line's place says it cannot be shown yet" → S1: "where it stands, finish-line … saying they
  cannot be shown yet".
- "The seeds not yet picked say they cannot be shown yet, and the trail band shows its counts" → S1:
  "seeds-not-picked saying they cannot be shown yet, trail counts".
- "What waits leads with 'Nothing waits on you that ka-desk can show'" → S1: "\"Nothing waits on you
  that ka-desk can show\"". "above one line for each kind the server cannot give" is by reference
  only (finding 2.7).
- "The header and the window title read 'Walk running' or 'State cannot be shown yet', never
  'Resting'" → by reference only (finding 2.2).
- "Each shown item's path has its copy control" → S1: "a copy control on each path".
- "No move control and no answer field is shown" → S1: "no move or answer control".
- "A change on disk appears within 2 seconds" → S1: "a change on disk within 2 seconds". "with no
  reload, and moves no focus" is by reference only (finding 2.8).
- "Stop the server: every part keeps its reading marked old, the window stays responsive, and the
  reading returns on its own" → S1: "a lost server leaving readings marked old, the window responsive
  and the reading returning on its own".
- "Pause and macOS reduced motion each stop all motion, with every state's word kept" → S1: "pause
  and macOS reduced motion each stopping all motion with every state's word kept".
- "Focus is visible" → S1: "visible focus". "and starts on the leading line" is by reference only
  (finding 2.9).
- "the layout reflows in a narrow window and at 200% text" → S1: "narrow and 200% reflow".
- "offline, fallback typefaces draw every part" → S1: "offline fallback typefaces".
- "On reopening, ka-desk returns to the same project from its one setting" → S1: "one setting
  persisting". The case where the server refuses that project is by reference only (finding 2.10).
- "A damaged setting is set aside and the screen says where" → S1: "a damaged one set aside with the
  screen saying where".
- The machine bar's six commands → S1: "the machine bar (`cargo test -p ka-desk-core`, `cargo test -p
  ka-desk-app`, `--test architecture`, clippy `-D warnings`, `vitest run`, `playwright test
  tests/e2e/look-and-read.spec.ts` existing and collecting)". That they "pass" is by reference only
  (finding 2.11).
- "Committed scripted servers answer the three readings at tracker18's size and with 79 trail
  stations, and the timing test shows a changed answer on screen within 2 seconds at both" → S1: "a
  change on disk within 2 seconds at tracker18's size and with 79 trail stations". The scripted
  servers and the timing test are by reference only (finding 2.11).
- "A development build on a real Mac opens one of the owner's real projects through the real server
  of that instance's core. The owner sees the scene, the parts and a live change, and stops the
  motion" → S1: "a development build on a real Mac opening one of the owner's real projects through
  the real server, the owner seeing the scene, the parts and a live change and stopping the motion".

**L13's other listed parts**

- "§ 7 edges" → nothing to prove here: in SDD § 7, `look-and-read` depends on no slice, and every
  edge points at it from a later slice.
- "RC-2" (a read-only first slice with one real reading) → S1: "no move or answer control", "from
  the three readings only".
- "RN-15" (it shows exactly the three readings; no list is worked out from folders) → S1: "from the
  three readings only". The folder clause is by reference only (finding 2.5).
- "RN-16" (the field and its additions) → by reference only (finding 2.3).
- "RN-18" (a refusal shown in the server's words, with no missing mark) → S1: "a refusal shown in
  the server's words (name kept, instance not marked missing".
- "RN-20" (`read_journey` opens; the other two open nothing) → S1: "on `read_journey` alone".
- "§§ 2–4" → partly carried (finding 1.2).
- "Behaviour from `fdr.md` and `nfdr.md` § 9 (test strategy) and § 10 (verification map) binds it" →
  unmapped (finding 1.1).

**`## Out` (L31), checked both ways**

- No move or answer control → S1: "no move or answer control". It agrees with the fence.
- The full lists with their find field → S1 builds no list. It agrees.
- Several instances and switching, with "Remove from the list" kept → S1: "\"Remove from the list\"
  asking first". It agrees.
- The installer and CI → S1's machine bar names no workflow and no disk image. It agrees.
- "ka-desk never works the project list out from folders" → no bar says so (finding 2.5).

## 1. Not carried

1. **The FDR and NFDR test strategy (L13).** The seed says "Behaviour from
   `products/ka-desk/docs/fdr.md` and `products/ka-desk/docs/nfdr.md` § 9 (test strategy) and § 10
   (verification map) binds it". S1's machine bar names six commands and no Behave run. The NFDR's
   test strategy has a layer "7 — Specification | the FDR's rules as Behave scenarios | Behave |
   `.behave/`" (`products/ka-desk/docs/nfdr.md:L531`) and records "**Behave:** behave"
   (`products/ka-desk/docs/nfdr.md:L557`). Its verification map binds "FDR scenarios for the
   delivered workflows through the real-core browser bridge | `behave .behave` (layer 7)"
   (`products/ka-desk/docs/nfdr.md:L613`). The project card also says "**Behave:** behave"
   (`system/projects/ka-desk/project.md:L11`). No clause of S1 requires an FDR scenario for this
   slice's behaviour, or a Behave run.
2. **SDD § 4's conditions (L7 and L13).** The seed says it "Rests on SDD §§ 2–4" (L7) and to "Carry …
   §§ 2–4" (L13). S1 carries some of § 4 in its own words: "from the three readings only", "offline
   fallback typefaces", "visible focus" and "`--test architecture`". It carries nothing for other §
   4 conditions that bind this slice's surface, for example "Failure and request records use the OS
   log with readable fields" and "Network is limited to the font service"
   (`products/ka-desk/docs/SDD.md:L198,L200`). S-1's *Reached when*, which S1 carries "whole", does
   not name them either, so the opening reference does not carry them.

## 2. Contradicted or added

S1 begins "all of SDD § 6 S-1, delivered and its *Reached when* met whole". It then restates that
*Reached when* in its own words, and the restatement drops clauses of S-1. Each finding below is a
clause that S1's list drops, so S1 says less than the slice whose *Reached when* it claims to meet
whole. § 6, reading 1, gives the reading under which the opening reference carries these clauses.

1. **The approved look.** L5: "sees that project's journey drawn live in the approved look". S-1:
   "The project view opens in the approved look: the scene with its depth, the panels and the trail
   band". S1 says "the scene with depth" and "the project view's parts", and never says "approved
   look". The seed's title says it too (L1: "see it live in the approved look").
2. **The header and the window title.** S-1: "The header and the window title read 'Walk running' or
   'State cannot be shown yet', never 'Resting'." No word of S1 names the header, the window title or
   the words they must read. The UXD's header reads "Resting" when nothing runs
   (`products/ka-desk/docs/UXD.md:L412`: "else \"Walk running\", else \"Resting\""). So this is the
   clause that stops the partial reading from claiming rest, and S1 drops it.
3. **The "Project name" field (RN-16).** S-1: a labelled field "Project name", "beside the line
   saying its projects cannot be listed yet", opened "with 'Open the project' or Enter. The control is
   offered only once the field holds text, and is withdrawn with the reason while the server cannot be
   reached, the text kept. Focus is in the field when the list opens with no project open for that
   instance, and Escape closes the list. The chosen folder joins the list before any reading." S1
   says only "open a project by typed name".
4. **The refusal's details (RN-18, RN-20).** S-1: "with the typed name kept and focus in the field",
   "the refusal is not read as 'has no journey yet'", and an answer from the other two readings "is
   not shown as the named project's state while `read_journey` is refused". S1 says "a refusal shown
   in the server's words (name kept, instance not marked missing". It drops the focus, the "has no
   journey yet" clause and the clause about the other two readings while the refusal stands.
5. **Removal touches no folder, and no list is worked out from folders.** S-1: "'Remove from the
   list', which asks first and touches no folder … ka-desk never works the list out from folders
   (RN-16, RN-18)". The seed's fence (L31) repeats the second clause. S1 says "\"Remove from the
   list\" asking first" and nothing about folders.
6. **Running now.** S-1: "What is running now names the running step and its place in the chain,
   with no role." S1 says "running now" and drops the step's place in the chain and "with no role".
7. **What waits.** L5: what waits on the owner "is shown as unable to be shown yet, never as empty".
   S-1: "What waits leads with 'Nothing waits on you that ka-desk can show', above one line for each
   kind the server cannot give." S1 keeps the leading words and drops the lines for each kind the
   server cannot give. Those lines are the part that says what cannot be shown, so the waiting part as
   S1 words it can read as empty.
8. **Live with no reload and no focus moved.** S-1: "A change on disk appears within 2 seconds with
   no reload, and moves no focus." The PRD's Live bar also says "with no reload"
   (`products/ka-desk/docs/PRD.md:L149`). S1 says "a change on disk within 2 seconds" and drops both
   qualifiers.
9. **Where focus starts.** S-1: "Focus is visible and starts on the leading line". S1 says "visible
   focus".
10. **Reopening on a refused project.** S-1: "On reopening, ka-desk returns to the same project from
    its one setting; when the server refuses that project, the project list is the body, with the
    refusal under its instance and the field empty." S1 says "one setting persisting" and drops both
    the return to the same project and the refused-on-reopen case.
11. **The machine bar's "pass", and how the timing is shown.** S-1: the six commands "pass", and
    "Committed scripted servers answer the three readings at tracker18's size and with 79 trail
    stations, and the timing test shows a changed answer on screen within 2 seconds at both". S1's
    list ends "`playwright test tests/e2e/look-and-read.spec.ts` existing and collecting" and never
    says the commands pass. Its timing clause, "a change on disk within 2 seconds at tracker18's size
    and with 79 trail stations", names neither the committed scripted servers nor the timing test
    (§ 6, reading 3).

## 3. Not checkable

1. **The owner's sign-off is recorded nowhere a later session can read.** S1: "a development build
   on a real Mac opening one of the owner's real projects through the real server, the owner seeing
   the scene, the parts and a live change and stopping the motion (the owner's sign-off is theirs, no
   test stands in)." The clause rests on a confirmation the owner gives in a session, and S1 names no
   file, record or place where that sign-off is written. So a fresh `shukuba-retire` run cannot check
   it without asking.

## 4. Cannot be met where it stands

None found. S1 is the seed's only station, so no bar waits on a later one. Today the product holds
the skeleton the seed's L15 describes: `crates/ka-desk-core/src/error.rs` and `lib.rs`,
`crates/ka-desk-app/src/main.rs`, and `web/src/main.ts`, `app-error.ts` and `logger.ts`. Its
`web/tests/e2e/` folder holds only `.gitkeep`. The crates are named `ka-desk-core` and `ka-desk-app`
(`products/ka-desk/crates/ka-desk-core/Cargo.toml:L2`, `products/ka-desk/crates/ka-desk-app/Cargo.toml:L2`),
and `web/package.json` carries `vitest` and `@playwright/test`
(`products/ka-desk/web/package.json:L22,L29`), so every command S1 names can be made to pass by S1's
own work. The real server's start file exists in the shared core at `mcp/kensaiapp_server.py`, with
`tools/locked_python.sh`, and `read_journey` gives the picked seed, its stations, the trail and the
open stations (`<CORE>/mcp/kensai_mcp/entrypoints/kensaiapp/server.py:L93-L95,L139-L149`).
The "trail counts" clause can be met under one reading and not under the other (§ 6, reading 2).

## 5. Divergence lines

1. L23: "the work stays whole and the station takes several change units, ordered by the PM at
   `tobiishi-open`." S1's line (L21) says nothing about change units, how many there are, or who
   orders them.

## 6. Readings left open

1. **Does S1's opening reference carry S-1 whole, or does its list define the bar?** S1: "all of SDD
   § 6 S-1, delivered and its *Reached when* met whole: …" followed by a list. Reading A: the opening
   binds every clause of `products/ka-desk/docs/SDD.md:L326`, and the list is a summary, so the
   clauses under heading 2 are carried by reference. Reading B: the list after the colon is what S1
   claims, so the clauses it leaves out are not proved. S1's opening follows A and its list follows
   B. This review counts heading 2 under B, because a closing run that checks the list will not check
   what the list leaves out.
2. **"trail counts".** S1: "trail counts". S-1: "the trail band shows its counts". Reading A: the
   number of station trail entries `read_journey` returns ("The trail is one entry per .md file in
   journey/shukuba/trail/", `<CORE>/mcp/kensai_mcp/entrypoints/kensaiapp/server.py:L357-L358`).
   Reading B: the UXD's trail band, "The counts by kind in words" such as "6 seeds · 9 stations · 7
   changes" (`products/ka-desk/docs/UXD.md:L358,L418`). None of the three readings gives the
   seeds' trail or the changes, so reading B can be met from the three readings only if those kinds
   say they cannot be shown yet, and neither S1 nor S-1 says so. S1's plural "counts" leans toward B
   but does not settle it, and its "from the three readings only" follows A.
3. **Which change must appear within 2 seconds.** S1: "a change on disk within 2 seconds at
   tracker18's size and with 79 trail stations". Reading A: the scripted-server timing test of S-1's
   machine bar ("the timing test shows a changed answer on screen within 2 seconds at both"). Reading
   B: a real journey file changing on disk, as the PRD's Live bar measures it ("from the moment a
   journey file changes on disk to the moment the screen shows the change",
   `products/ka-desk/docs/PRD.md:L149-L152`). S1's words "a change on disk" follow B, and S-1's
   machine half follows A.
4. **Whether L13 binds as a ruling.** L13 ("Carry S-1's complete *Reached when* … and §§ 2–4") is
   the seed's own instruction and is not attributed to the owner. If it does not bind, findings 1.2
   and 2.1–2.11 are measured only against L5, L7 and S1's own opening reference. This review maps it
   as binding because S1's own words ("its *Reached when* met whole") take it up.

## What this review could not read

None. The view was not run, so nothing here claims how the view behaves; every claim about the
product rests on reading its files.
