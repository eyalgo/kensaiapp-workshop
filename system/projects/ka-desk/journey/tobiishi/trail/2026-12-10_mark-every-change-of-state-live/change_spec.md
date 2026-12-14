# Change Spec — Mark every change of state on the project view live, and time it

**Date:** 2026-12-10
**Category:** feature
**Behaviour:** changing
**Request:** the **Request** of this folder's `change_request.md` and the paragraphs after it, quoted whole:

> Make every change of state on ka-desk's project view show up live, with a word and, while motion is on, a movement, and prove it lands on screen within 2 seconds. Today the core gives a change line only when the journey reading is withdrawn or comes back (`products/ka-desk/crates/ka-desk-core/src/domain/project_screen/changed.rs` lines 27–31). Any other change, such as a step appearing in *Running now*, a station opening, a station ticked on the seed, or the header and window title changing between "Walk running" and "State cannot be shown yet", is redrawn with no word and no movement. That breaks FDR R-57 (with motion on, a change of state is shown as a movement, never a silent redraw), R-61 (with motion stopped, the change is still marked, with its word beside it) and UXD UX-I8 (the changed thing carries a word saying it changed and when). S-1 traces all three. This change gives each change of state the three readings report a mark with its word and age in the part that changed, and the existing live-change rise from `web/src/motion/` while motion is on. Under pause or macOS reduced motion, the mark and its word stay with no movement. The words are the content seat's. That includes the fix the station's 2026-12-10 note leaves for it: "Open stations and picked seed shown again · {age}" (`products/ka-desk/crates/ka-desk-core/src/domain/words.rs` line 254) is drawn in the same part as "No station is open." and "No seed is picked.", so it reads as saying a seed is picked when none is. Its new wording must not claim a station or a seed the reading does not give.
>
> It also adds the station's timing proof, which does not exist today. The committed scripted servers answer the three readings at tracker18's size and with 79 trail stations. Today `web/tests/e2e/support/scripted-journey-server.mjs` has no size setting. A committed timing test changes the scripted answer at each size and shows the changed answer on screen within 2 seconds, with no reload and focus left where it was (station item 6).
>
> What must not be weakened: nothing on the screen asks for a move or sends an answer, and the app writes no journey file. No project list is worked out from folders, and no state is judged from a folder's files. What the server does not give is never shown as empty or as a guess, so no change line names a station, seed, step or waiting item the readings do not give, and a part that cannot be shown yet gets no change line saying it changed. A lost server still leaves every reading marked old, with no change line drawn while it is lost (`changed.rs` line 22). Motion still never carries journey state or decides completion, and the renderer still draws without animating (SDD § 3, RN-23). Focus never moves on a change. Every committed Behave scenario still passes through the test build at the close.
>
> Sizing (`<CORE>/prompts/pm_right_size.md`): the unit of acceptance is S-1's live reading, as station item 6 and R-57, R-61 and UX-I8 state it. A change on disk appears within 2 seconds, with no reload and no focus moved, and it is marked as a change, moved while motion is on and worded either way. The change lines, the "shown again" wording and the timing proof are obligations of that one capability, so they stay together. The change lines without the wording fix would draw a new misleading line beside the old one, and the timing proof is how the 2-second clause is accepted. Out of this unit, as separate capabilities of the same station:
> - focus starting on the leading line, narrow and 200% reflow, and offline fallback typefaces (item 8);
> - QC-36's warn lines (item 10);
> - moving the motion controller's assembly out of `web/src/motion/index.ts`, a layout rule of the TypeScript packet;
> - tests for the two motion rules that stayed green with the rule removed (`web/src/motion/effects.ts` line 29, `web/src/motion/ambient.ts` lines 79–92). They belong to motion's stopping, not to marking a change;
> - the owner's sign-off.
>
> Also out:
> - waiting items and their announcement, because nothing waits that ka-desk can show in this slice;
> - `ka-desk-core`'s QC-47 architecture test and RN-31's three cycles, which wait on the card's `Setup command:` and `Dependencies command:` installing `cargo-modules`. They do not yet.
>
> Red at open that this change turns green: none. The machine bar is green today, and the change-line, wording and timing tests it adds are new.

**Language resolution:** Rust — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/rust/README.md`; TypeScript — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/typescript/README.md`

**Review folded:** f1ff69b8ca209449

---

## Change Summary

Every change of state the three readings report on the open project view, and every change of the
header's state words, is marked where it happened with a word and how long ago, and that mark
rises once while motion runs and stands still with its words while motion is stopped. The "shown
again" line of *Where the project stands* is reworded so that it claims no station and no seed,
and the timing tests that already exist at both project sizes also prove the mark lands within 2
seconds.

**Terms used below.** *The three readings* are `read_journey`, `read_change_step` and
`read_walk_states`. *A reading's answer* is what the journey server last gave for one of them and
the view draws. *A drawn-from-answer line* is a line of *Running now*, *Where the project stands*
or *Walked so far* whose words depend on what a reading answered: today, every line the view draws
from a reading's answer, such as "Change in flight: {change key}", "Step: {step name}", "The walk is
running.", "Nothing is running.", "Open station: {station name}", "Reached when: …", "No station is
open.", "Picked seed: {seed file name}", "No seed is picked.", "{station name} · not ticked", "1 of 2
stations ticked", "{trail count} stations" and the lines naming a state file. A line that says the
same whatever a reading answers is not one: "Its place in the chain can't be shown yet.", "The
finish line can't be shown yet.", the lines saying a reading or a kind can't be shown yet or can't
be reached, "Reading the journey", the lines of *What waits on you* and *Seeds not yet picked*, and
the existing change lines CP-439 gives. *Motion runs* and *motion is stopped* are as CP-483 to
CP-486 define them. *The DESIGN row for X* is the row for X in the table under DESIGN.md
§ Components, *Motion*, read with the paragraphs under that table. The product's location is
`project.md` `Product path:`; paths below are relative to it.

---

## Rules

### What a change of state is

- **CP-502:** A *change of state* is a difference between two views of the same open project, one
  following the other, in what they draw from the same reading's answer: (a) in *Running now*,
  *Where the project stands* or *Walked so far*, a drawn-from-answer line that one view draws and
  the other does not, or that both draw with different words; and (b) the header's state words
  changing between "Walk running" and "State cannot be shown yet" where both are drawn from a
  `read_walk_states` answer. The earlier view is the last one that drew that reading's answer for
  that project, marked old or not. So a newer answer after the journey server comes back is
  compared with the answer held while it was lost, and the first answer after the same project is
  opened again, or after the project view comes back to it from another screen, is compared with the
  last answer drawn for it before (CP-508). None of these is a change of state: the first answer a
  reading gives for a project after ka-desk starts, or after the owner switches to that project
  from another (CP-508); a line's age words or its "Old" mark changing; a reading becoming not
  offered, unusable with nothing held, unreachable or offered again (the journey reading's
  withdrawal and return keep CP-439's lines, and nothing else); the window title (Locked Answers,
  Gaps 1, 2, 5, 12).

### The mark on what changed

- **CP-503:** Each drawn-from-answer line that a change of state adds, or whose words it changes,
  carries a mark beside its words, inside that line (UXD UX-I8: "marked in words beside the
  item"). The mark is a word saying the line is new or changed, then ` · `, then the age (CP-507),
  such as "New · just now". A line nested under a line that the same change of state adds carries
  no mark of its own, because its parent's mark covers it; a nested line whose words change while
  its parent's do not carries its own mark (a seed station going from "· not ticked" to "·
  ticked", or the seed's count changing). Whether a line whose words differ is drawn as the same
  line changed or as one line gone and another new is the design's, so long as every difference
  CP-502 names is marked by CP-503 or CP-504 and none is drawn unmarked (Locked Answers, Gap 3).
- **CP-504:** When a change of state leaves out of a part a drawn-from-answer line the earlier view
  drew there, the part draws one line saying that something in it is no longer there, then ` · `,
  then the age, in the place the part's change line takes today: after the lines drawn from the
  answer and before "The finish line can't be shown yet." in *Where the project stands*; after the
  station count and before the seeds and changes lines in *Walked so far*; after the change and
  walk lines in *Running now*. It names no station, seed, step, change, walk or file, because the
  readings no longer give what left. A part draws at most one such line, for the latest change of
  state that left something out of it (Locked Answers, Gap 4).
- **CP-505:** When the header's state words change (CP-502 (b)), the header carries a mark beside
  its state words: a word saying they changed, then ` · `, then the age. It stands with the header's
  "Old" mark where both are drawn and covers neither. The window title carries no mark, and keeps
  exactly the words it carries today (Locked Answers, Gap 5).
- **CP-506:** No mark and no line of CP-503 to CP-505 names a station, seed, step, change, walk,
  waiting item or file that the reading it marks does not give in the view it is drawn in, and none
  is drawn for a reading that cannot be shown yet. While a reading's answer is not drawn (not
  offered, unusable with nothing held), no mark of CP-503 or CP-504 is drawn for the lines that
  answer drew, and none is drawn in its place.
- **CP-507:** A mark's age counts from the view that first showed the change of state, and reads
  as every age on the project view reads today: "just now" below one minute, then "{n} min ago",
  "{n} hr ago", "1 day ago" and "{n} days ago", in completed whole units and never rounded up
  (CONTENT.md, *Grammar and mechanics*). The age moves on as later views arrive; a change of the age
  words alone is not a change of state, moves nothing and makes no new mark (UXD UX-I8: "A clock that
  counts … updates without moving").
- **CP-508:** A mark stays, with its age moving on, until its line changes again (the newer change
  of state replaces it with a new mark at "just now"), its line leaves (CP-504 then applies), or the
  owner switches project: the project view opens on a project other than the one it last showed
  (UXD UX-I8: "until that item changes again or the owner switches project"). Nothing else ends a
  mark. The same project opened again, by choosing it or naming it in the "Project name" field, keeps
  every mark still standing, and so does the project view giving way to another screen by UXD § 4's
  order and then coming back to the same project. Each such mark is drawn again with its age, still
  counted from the view that first showed the change of state (CP-507). A project the owner switches
  to opens with no mark until a change of state, and so does a project switched back to later. ka-desk
  starts with no mark, because no mark is kept between launches (CP-522). A line of CP-504 stays until
  a later change of state leaves something else out of the same part, which replaces it, or the owner
  switches project, and is kept and drawn again in the same cases as a mark (Locked Answers, Gap 12).
- **CP-509:** While the journey server is lost, no mark of CP-503 to CP-505 and no line of CP-504 is
  drawn, as no change line is drawn today (`crates/ka-desk-core/src/domain/project_screen/changed.rs`
  lines 21–24), and every reading stays marked old as today. When the server answers again, each mark
  still standing under CP-508 is drawn again with its age, and a newer answer is compared as CP-502
  says (Locked Answers, Gap 2).

### The words

- **CP-510:** Every word this change adds to the screen — the word of CP-503's mark, the line of
  CP-504, the word of CP-505's mark — and the new words of CP-511 come from the change's
  `change_text.md`, written to `docs/CONTENT.md` and the writing bar: sentence case, a middle dot
  between a state and its age, no final period on a mark. Each says only what CP-503 to CP-505 and
  CP-511 give it to say.
- **CP-511:** The line *Where the project stands* draws when the journey reading comes back keeps
  everything CP-439 gives it (it is drawn exactly when and where it is today, keyed as today, and
  ends with ` · ` and the age), and changes its words before the age. Its new words say that what
  the journey reading shows in this part is given again. They hold the word "station" or "stations"
  and the word "seed" or "seeds", each as a whole word in any case, so the committed Behave step
  Locked Answers Gap 8 names passes unchanged. They hold no word that begins with "open" or with
  "pick", in any case, and name no station and no seed, so they do not say that a station is open or
  a seed is picked beside "No station is open." and "No seed is picked." (Locked Answers, Gap 13).
  The other three lines of CP-439 — "No longer given by
  KensaiApp's journey server · {age}" in both parts and "Stations walked so far shown again · {age}"
  — keep their words (`crates/ka-desk-core/src/domain/words.rs` lines 253, 265 and 266).

### Motion

- **CP-512:** While motion runs, each mark of CP-503 or CP-505 that appears or is replaced, and each
  line of CP-504 that appears or is replaced, rises once as the DESIGN row for *Live state change*
  sets, then stands still. Only the mark moves: the words of the line it is beside, and the
  header's state words, stay still (the DESIGN row: "without moving a whole reading paragraph").
  Its words are on screen from the moment the view is drawn and stay after the rise. The rise ends
  within its duration even when a later view arrives during it. A mark inside a panel still entering
  arrives with the panel, as a change line does today (CP-479, CP-481). This extends CP-481 to the
  marks this change adds, and CP-481 is otherwise unchanged.
- **CP-513:** While motion is stopped, a mark of CP-503 or CP-505 and a line of CP-504 appear at
  once at their resting place with their words, and nothing moves or fades (FDR R-61; CP-483,
  CP-487).
- **CP-514:** A mark appearing, being replaced or leaving, and a line of CP-504 appearing or being
  replaced, moves no keyboard focus, clears no field, keeps the text the owner is typing and scrolls
  nothing. A focused line that gains a mark keeps focus. Where a change of state removes the line
  that holds focus, focus goes to the line that takes its place in that part, as it does today
  (CP-79; FDR R-124; UXD UX-I11). No mark and no line of CP-504 is announced to assistive technology:
  UXD UX-A9's list of what is announced holds none of them.
- **CP-515:** A mark carries its meaning in words, never in colour, motion or a shape alone, and its
  words hold a contrast of at least 4.5 to 1 against what is behind them, measured as CP-489 measures
  (FDR R-62, R-63; UXD UX-A3).

### Where the rules live

- **CP-516:** Which lines changed, which left, which header words changed, every mark's words and
  every age come in the view the core sends; the page draws them as given and works none of them
  out by comparing views itself (NFDR QC-2; ADR-0004; SDD § 3, the `project-view` row owns "header
  priority … and renderable view records", the `view-renderer` row must not own "Guessing state").
  The rise is started only through `web/src/motion/` (NFDR QC-13; SDD § 3, the `motion-controller`
  row owns "state transitions"), and the view starts no animation (SDD § 3, the `view-renderer`
  row).

### The timing proof

- **CP-517:** The committed timing tests at both sizes NFDR QC-32 names — a project of tracker18's
  size, 14 stations in its trail, and one with 79 stations in its trail and 28 seeds not yet picked
  on its disk — change the scripted server's answer at a known moment and pass under
  `pnpm --dir web exec playwright test` only when, within 2 seconds of that moment, the changed line
  shows its new words and carries its mark reading "· just now" (CP-503). Through that change, the
  half-typed text in the "Project name" field stays and keeps focus, and the page is not reloaded
  (NFDR QC-32, test layer 5; station item 6). Both tests exist and pass today without the mark
  (Verified Claims); this change makes each also require the mark (Locked Answers, Gap 6).

### Checks the records require of this change

- **CP-518:** The core's rules of CP-502 to CP-511 are covered by unit tests under
  `cargo test -p ka-desk-core` (NFDR § 9, layer 1: "every rule of the screen"), including: the first
  answer after opening marks nothing; each kind of difference in each of the three parts is marked;
  a nested line under a new line carries no mark; a header change between the two state words is
  marked; the age moves on and an age change makes no new mark; a mark stays until its line changes
  again; switching to another project, or back to one, starts with none; opening the same project
  again, or the project view coming back to it from another screen, keeps each mark standing with its
  age and compares the next answers with the last ones drawn for it; a withdrawn or returned reading
  marks nothing but CP-439's lines; nothing is drawn while lost, and marks still standing come back
  after recovery.
- **CP-519:** The motion tests NFDR QC-13 names in `web/tests/ui/` pass under
  `pnpm --dir web exec vitest run tests/ui` and cover the marks this change adds: with the "Pause
  motion" control on, and separately with reduced motion on, a newer view that adds a mark shows the
  mark with its words and no animation runs; with motion running, the mark rises once, the line's
  other words do not move, and a later view that changes only the age moves nothing (NFDR QC-13:
  "With motion stopped, a change of state is still marked by its word"; FDR R-57, R-61).
- **CP-520:** The layer-6 checks under `pnpm --dir web exec vitest run tests/architecture` hold:
  `animate(` and `console.` appear only in `web/src/motion/` and `web/src/logger.ts` (QC-13); the
  view's imports are as QC-8 states, read as that check reads it today, which admits the logger in
  `web/src/view/shared-controls.ts` alone (NFDR RN-33), and motion's are as QC-9 states; the web
  package forms no import cycle and its public items match its committed list (QC-47); no component
  framework, 3D engine or WebGL context (QC-4); no `innerHTML`, `outerHTML`, `insertAdjacentHTML`,
  `document.write` or `eval` (QC-18). `cargo clippy --workspace --all-targets -- -D warnings` passes,
  so the core still reaches no clock (QC-11). That command does not check NFDR QC-48, because no
  test asserts it yet (NFDR RN-33: "no test yet asserts QC-48"). So QC-48 is held this way: on the
  finished change `web/src/logger.ts` holds no import statement naming a module under `web/src/`, as
  it holds no import statement today (Verified Claims), checked at review by reading that file's
  import statements (Locked Answers, Gap 14).
- **CP-521:** For the Rust units, NFDR QC-47 binds as RN-31 sequences it. This change adds no import
  cycle among `ka-desk-core`'s modules beyond the three RN-31 names, and none among the `ka-desk-app`
  library's: a module it adds there is imported by, and imports, no module that imports it back. The
  core's own QC-47 test (`cargo test -p ka-desk-core --test architecture`, running `cargo modules
  dependencies --lib --acyclic`) and the breaking of RN-31's three cycles are added by the change that
  first runs where the card's `Setup command:` and `Dependencies command:` install `cargo-modules`
  (NFDR RN-31: "the card owes that line before a change can add the test and pass its gates"). Until
  then the no-new-cycle check is held at `development-design` and at review (Locked Answers, Gap 7).
- **CP-522:** No field this change adds to the view holds personal data: a mark is a fixed word and
  an age, and the line of CP-504 is fixed words and an age (NFDR QC-31, reviewed here and
  re-reviewed at `development-design`). The settings file gains no field, and no mark is kept between
  launches (FDR R-13; NFDR QC-29).
- **CP-523:** The reviews the NFDR names for a change of this shape are held at
  `development-design`: that the surface derives no journey state, CP-516's split included (QC-2, for
  a change touching `web/src/view/`); that any crate added to a `Cargo.toml` or package added to
  `web/package.json` is named with its reason (QC-24); and that any point where data enters ka-desk
  that the change adds is reviewed against QC-25's set. The change's `development-security` step
  screens the dependencies as QC-23 states.
- **CP-524:** Every committed Behave scenario under `.behave/` passes through the test build at the
  close (NFDR § 9, layer 7, `behave .behave`; the request: "Every committed Behave scenario still
  passes through the test build at the close"). No committed step changes, including the step
  Locked Answers Gap 8 names, which CP-511's words keep passing.

### The code-quality measurement

- **CP-525:** No production file this change adds or alters fails the product's code-quality
  measurement, `python3 tools/code_quality.pyz --config code-quality.json --output
  artifacts/code-quality`, run from the product's location. The product's `code-quality.json` sets
  `"size_budget": "fail"`, so a production file over its language's size budget, or one whose size
  was not measured, fails that measurement, and the measurement exits nonzero
  (`docs/code-quality.md`, *Choose whether a file over its size budget fails*). So each production
  file this change adds or alters is within its language's size budget on the finished change, and
  its size is measured. Test files have no budget there, and function size, complexity and
  duplication never fail the measurement, so this rule asks nothing of them (Locked Answers,
  Gap 15).

---

## Examples

| Scenario | Expected behavior |
|---|---|
| The content step writes the change's words. | `change_text.md` holds the word of each mark, the line of CP-504 and the new return line; each mark ends with " · " and the age; no mark ends in a period (CP-510). |
| The owner opens tracker18; the first answers show "Change in flight: 2026-12-09_first", "Step: plan" and the open station "Walk it". | No mark and no line of CP-504 anywhere; the header's state words carry no mark (CP-502, CP-508). |
| The change-step answer then changes to "2026-12-09_second". | "Change in flight: 2026-12-09_second" carries a mark ending "· just now", beside its words, inside that line; its nested "Step: plan" carries none of its own if it came with the new line (CP-503). |
| A new step "review" appears under the change in flight, the change's name staying the same. | "Step: review" carries a mark ending "· just now"; "Change in flight: …" carries none (CP-503). |
| The journey answer adds the open station "Lantern bridge". | "Open station: Lantern bridge" carries a mark ending "· just now" (CP-503). |
| The seed's station "Walk it" goes from "· open · not ticked" to "· open · ticked", and the count from "1 of 2" to "2 of 2 stations ticked". | Both lines carry their own mark; the "Picked seed: …" line carries none (CP-503). |
| The open station "Walk it" leaves the journey answer and "No station is open." appears. | "No station is open." carries a mark; one line in *Where the project stands*, before "The finish line can't be shown yet.", says something there is no longer there, ending "· just now", and names no station (CP-503, CP-504, CP-506). |
| The trail count goes from 79 to 80. | "80 stations" carries a mark ending "· just now" (CP-503). |
| The walk-states answer goes from a running walk to none, so the header goes from "Walk running" to "State cannot be shown yet". | The header carries a mark beside its state words ending "· just now"; the window title reads "tracker18 — State cannot be shown yet", with no mark (CP-505). |
| The server stops listing `read_walk_states`, so the header reads "State cannot be shown yet". | No header mark, and no mark in *Running now* for the walk lines that left; *Running now* says the walks can't be shown yet (CP-502, CP-506). |
| The server stops listing `read_journey`, then lists it again with the same answer. | Only CP-439's lines: "No longer given by KensaiApp's journey server · just now", then the reworded return line ending "· just now"; no station or seed line carries a mark (CP-502, CP-511). |
| A seed is not picked and no station is open; `read_journey` comes back. | The return line, beside "No station is open." and "No seed is picked.", holds the words "station" and "seed", holds no word beginning "open" or "pick", and names no station and no seed (CP-511). |
| A step's mark is two minutes old and nothing else changes. | The mark reads "… · 2 min ago"; it does not move (CP-507). |
| A mark stands on "Step: review"; the step then changes to "Step: close". | "Step: close" carries a new mark at "just now"; the old mark is gone (CP-508, CP-503 or CP-504 by the design's reading). |
| A mark stands; the owner opens the project list and opens another project, then tracker18 again. | Neither project view shows a mark until a change of state (CP-508). |
| A mark stands on "Step: review"; the owner names tracker18 again in the "Project name" field, and the answers are the same. | "Step: review" still carries its mark, with its age counted from when it first showed; no new mark appears (CP-502, CP-508). |
| A mark stands on "Step: review"; the missing-tools screen replaces the body, then the project view comes back to tracker18 with the step changed to "close". | "Step: close" carries a mark at "just now", because the answer is compared with the last one drawn for tracker18 (CP-502, CP-508). |
| The server is lost while a mark stands, then comes back with the same answers. | While lost, no mark and no CP-504 line, every reading marked old; once back, the mark is drawn again with its age; no new mark appears (CP-509). |
| The server is lost, then comes back with a changed step. | The changed step's line carries a mark at "just now" once the newer answer is drawn (CP-502, CP-509). |
| Motion runs; a step changes. | The step line's mark rises once as the *Live state change* row sets and stands still; the step's own words do not move; the words are there from the first frame (CP-512). |
| "Pause motion" is on (or macOS reduced motion is on); a station opens. | The station's line and its mark appear at once at rest with their words; nothing moves or fades (CP-513). |
| The owner has typed "a half-typed name" in the project list's "Project name" field, focus there, when a step changes. | The text stays, focus stays in the field, nothing scrolls, nothing is announced (CP-514). |
| Focus is on the "Copy path" of the open station "Walk it" when that station leaves the answer. | Focus goes to the line that takes its place in *Where the project stands*, never to the page (CP-514). |
| A mark is drawn over the scene. | Its words hold 4.5 to 1 against both the lightest and the darkest colour behind them (CP-515). |
| The page is handed a view in which a line's words differ from the last view's but carry no mark. | The page draws no mark: it marks only what the view gives (CP-516). |
| The timing tests run at 14 and at 79 trail stations. | Within 2 seconds of the scripted answer changing, "Change in flight: 2026-12-09_second" shows with its mark ending "· just now"; the half-typed field text and its focus stay; no reload (CP-517). |
| The core's unit tests run. | Each case CP-518 lists is asserted and passes (CP-518). |
| The motion tests of `web/tests/ui/` run. | With pause on and with reduced motion on, a new mark shows with its words and no animation runs; with motion running it rises once and an age change moves nothing (CP-519). |
| A module of `web/src/view/` calls `animate(` to raise a mark. | The layer-6 test fails (CP-520). |
| The design has `web/src/logger.ts` import a module of `web/src/view/`. | The layer-6 command still passes, so the review that reads the logger's import statements finds it and the change does not pass (CP-520). |
| The design adds a module to `ka-desk-core`. | It imports, and is imported by, no module that imports it back; the core's QC-47 test is not added while `cargo-modules` is not installed by the card (CP-521). |
| The design adds the marks to the view. | The new fields hold a fixed word and an age only; no personal data (CP-522). |
| The design adds no package and no entry point. | Its review says so against QC-24 and QC-25, and its QC-2 review states that the core, not the page, decides what changed (CP-523). |
| The change closes. | `behave .behave` passes every committed scenario through the test build, with no committed step changed (CP-524). |
| A production file the change alters ends over its language's size budget. | The code-quality measurement exits nonzero and lists the file under its size budget (CP-525). |

---

## Verified Claims

| Claim | Verified by | What came back |
|---|---|---|
| Today a change line exists only for the journey reading's withdrawal and return, only in *Where the project stands* and *Walked so far*, and none while the server is lost (CP-502's domain; CP-509). | Read `crates/ka-desk-core/src/domain/project_screen/changed.rs` lines 18–39, `project_screen.rs` lines 205–238, `stands.rs` line 26 and `running.rs` (no call of `changed_line`). | As stated; *Running now* draws no change line (48b12504). |
| The header carries only its state words and its "Old" mark, and the window title has exactly four templates (CP-505). | Read `crates/ka-desk-core/src/domain/project_screen.rs` lines 32–52, 143–159 and `web/src/view/header.ts` lines 70–81. | As stated (48b12504). |
| The words CP-511 keeps and changes, and their lines. | Read `crates/ka-desk-core/src/domain/words.rs` lines 249–254 and 265–266. | "Open stations and picked seed shown again · {age}" at line 254; "No seed is picked." at 249; the three kept lines at 253, 265, 266 (48b12504). |
| CP-507's age words are those the product draws today. | Read `changed.rs` lines 50–70 and `words.rs` lines 268–273. | "just now", "{age count} min ago", "{age count} hr ago", "1 day ago", "{age count} days ago", whole units, never rounded up (48b12504). |
| CP-509 and CP-511 keep CP-439's lines as they are: keyed by kind, marking a change, none while lost, none on a project that never changed. | `cargo test -p ka-desk-core change_lines`, in the product worktree. | 6 passed, among them `no_change_line_shows_while_the_server_is_lost`, `an_offered_project_that_never_changed_has_no_change_line` and `a_change_line_is_keyed_by_its_kind_and_marks_a_change` (48b12504). |
| CP-512 extends an existing rise: a change line that appears in a newer view rises once, an age change does not move it, and none rises while stopped. | `pnpm exec vitest run tests/ui/motion.test.ts -t "rise"`, from `web/`. | 4 passed, among them `a_change_line_that_appears_in_a_newer_view_rises_once_and_an_age_change_does_not_move_it` (48b12504). |
| The timing tests CP-517 extends exist today at both sizes, change the change-step answer at a known moment, and keep the field's text and focus; the request's "which does not exist today" does not hold. | `pnpm --dir web exec playwright test tests/e2e/project.spec.ts -g "two_seconds"`, test build, Chromium; read `web/tests/e2e/project.spec.ts` lines 21–54 and `web/tests/e2e/support/project-mac.ts` lines 8–68. | 2 passed: `a_change_on_disk_shows_within_two_seconds_at_trackers_size` (14 trail stations) and `…_with_seventy_nine_trail_stations_and_twenty_eight_unpicked_seeds_on_its_disk`; the size is set by the fixture's answers, not by the scripted server (48b12504). |
| tracker18's trail holds 14 stations, the size the first timing test uses (CP-517). | Listing tracker18's `journey/shukuba/trail/` in this instance. | 14 entries (2026-12-10). |
| The Behave step Gap 8 names passes today, and passes on any words of *Where the project stands* marked "just now" that hold "station" and "seed" as whole words, singular or plural, in any case, and say nothing could not be shown (CP-511, CP-524). | `uv run --locked behave features/ka_desk_shows_nothing_of_a_journey_reading_the_server_stops_offering.feature -n "Each part marks in words"`, from `.behave/`, test build; read `.behave/features/steps/journey_reading_steps.py` lines 537–571. | 1 scenario passed; the step calls `_names_back(context, "Where the project stands", ("station", "seed"))`, which matches `\b{name}s?\b` case-blind on any marked text (48b12504). |
| CP-514 keeps today's focus and text behaviour: a live change moves no focus and keeps the page, and focus on a removed line goes to what takes its place in the part. | `uv run --locked behave features/ka_desk_keeps_an_open_project_live.feature -n "A change to the journey shows within 2 seconds"`; `uv run --locked behave features/ka_desk_shows_nothing_of_a_journey_reading_the_server_stops_offering.feature -n "Focus on a"`, from `.behave/`. | 2 scenarios passed and 1 scenario passed (48b12504). |
| CP-505 keeps the window title's words: the timing tests open the project and assert the title "tracker18 — Walk running". | The timing tests run above; read `web/tests/e2e/project.spec.ts` line 18. | Passed with that title (48b12504). |
| A server lost and found again with the same answers marks nothing (CP-509 keeps it). | `uv run --locked behave features/ka_desk_keeps_the_rest_of_the_project_view_while_read_journey_comes_and_goes.feature -n "A server lost and found again"`, from `.behave/`. | 1 scenario passed (48b12504). |
| The architecture checks CP-520 names hold today. | `pnpm exec vitest run tests/architecture`, from `web/`. | 13 passed, `cycles.test.ts` among them (48b12504). |
| The layer-6 check admits the logger in `web/src/view/shared-controls.ts` alone, and no layer-6 test asserts QC-48 (CP-520). | Read `web/tests/architecture/imports.test.ts` lines 11–15 and 41; `grep -n "logger" web/tests/architecture/*.ts`. | The comment says the check "still holds it to `view/shared-controls.ts`"; the logger appears only as an import allowed to the view and to motion and as the console's owner, never as a module whose own imports are checked (48b12504). |
| `web/src/logger.ts` holds no import statement today (CP-520). | `grep -n "import" web/src/logger.ts`. | No line (48b12504). |
| The product's code-quality setting fails the measurement on a production file over its size budget (CP-525). | Read `code-quality.json` line 70 and `docs/code-quality.md` lines 72–85. | `"size_budget": "fail"`; the document says a production file over its budget, or one not measured, fails the measurement (48b12504). |
| The Rust units have no QC-47 test and `cargo-modules` is absent (CP-521). | `ls crates/ka-desk-core/tests`; `grep -n "modules\|acyclic" crates/ka-desk-app/tests/architecture.rs`; `cargo modules --version`. | No such directory; no `cargo modules` call; "error: no such command: `modules`" (48b12504). |
| The scene redraws a newer view with no movement (the record gap in Out of Scope). | Read `web/src/view/scene.ts` lines 101–112. | Objects are removed, kept or added and re-arranged, with no effect started (48b12504). |
| QC-31's review at `development-specs`: no field CP-503 to CP-505 adds holds personal data (CP-522). | Read `docs/nfdr.md` QC-31 and the fields CP-503 to CP-505 describe. | A fixed word and an age; none is about a person. |
| No rule pins output that renders a language-level fact, so no packet line decides a rule here. | Read both packets' `README.md`. | packet does not fix it — every rendered word and age is a product-chosen phrase. |

---

## Out of Scope

- **A movement in the scene when a step's state changes** — UXD UX-F2 step 5: "the step's state
  changes with a movement in the list and in the scene". This change moves the mark in the part
  (CP-512) and leaves the scene as it is: the scene redraws a newer view with no movement
  (`web/src/view/scene.ts` lines 101–112). Parked in `deferred_decisions.md` as a record gap.
- **A mark for a reading of *Running now* or the header becoming not offered or offered again** —
  FDR R-57 and R-61 and UXD UX-I8 read on `read_change_step` and `read_walk_states` coming and
  going. Today only the journey reading's withdrawal and return are marked
  (`crates/ka-desk-core/src/domain/project_screen/changed.rs` lines 27–32), and this change keeps
  that (CP-502). Parked in `deferred_decisions.md` as a record gap.
- **Waiting items, their marks and their announcement** — UXD UX-I8's waiting kinds joining Part 1
  "with a movement and a word" and UX-A9's announcement of a new waiting item. The request's words:
  "Also out: waiting items and their announcement, because nothing waits that ka-desk can show in
  this slice". Today *What waits on you* draws fixed lines only
  (`crates/ka-desk-core/src/domain/project_screen.rs` lines 183–195). Parked in
  `deferred_decisions.md` as a record gap.
- **Station item 8** (focus starting on the leading line, the narrow and 200% reflow, offline
  fallback typefaces), **QC-36's warn lines for the adapters that exist today** (item 10), **moving
  the motion controller's assembly out of `web/src/motion/index.ts`**, **tests for the two motion
  rules at `web/src/motion/effects.ts` line 29 and `web/src/motion/ambient.ts` lines 79–92**, and
  **the owner's sign-off** — each the station's own later work, as the request says. This change
  adds no adapter and no failure the core meets, so QC-36 asks no new line of it.
- **Move controls, answer fields, project lists worked out from folders, any state judged from a
  folder's files, and any journey file written.** This change adds none; it compares only what the
  three readings answered (CP-502, CP-516).

---

## Locked Answers (the divergence record — self-review 2026-12-10)

- **Gap 1 — What counts as a change of state (b):** the request says "each change of state the
  three readings report" and gives examples, but no boundary. CP-502 closes the set by domain: a
  difference between two views in what they draw from the same reading's answer, plus the header's
  two state words. Availability changes (a reading withdrawn, unusable, unreachable or back) and the
  first answer after opening are out, because a reading the view cannot show yet is not a state the
  readings report (the request: "a part that cannot be shown yet gets no change line saying it
  changed"), and opening is not a change. The journey reading's withdrawal and return keep CP-439's
  lines because they exist today and the request keeps them. The marks for the other two readings
  coming and going are handed on (Out of Scope).
- **Gap 2 — Comparison across a lost server (b):** CP-509 compares the first answer after recovery
  with the answer held while lost, and draws back the marks still standing. That marks a change
  that happened while the server was lost rather than redrawing it silently (FDR R-57), and the
  Behave scenario "A server lost and found again marks neither part as changed" still holds, because
  its answers do not change (Verified Claims). The pick is reversible.
- **Gap 3 — Where the mark sits, and nesting (b):** the request says "in the part that changed";
  UXD UX-I8 says "beside the item". CP-503 puts it inside the changed line, which satisfies both.
  A nested line that arrives with its parent is covered by the parent's mark, so one change draws
  one mark. Whether a line with new words counts as the same line changed or as one gone and one new
  is left to the design, with the one bar that every difference is marked, because the readings give
  no identity the spec can pin for every kind of line.
- **Gap 4 — Something leaves a part (b):** R-57 forbids a silent redraw, and the request forbids a
  change line naming what the readings do not give. CP-504 draws one unnamed line per part for the
  latest removal, in the place today's change line takes, so a removal is worded without naming what
  is gone.
- **Gap 5 — The header and the window title (b):** the request names both as changing with no word.
  CP-505 marks the header beside its state words (UX-I8: "beside the item"), and only where both
  words come from a `read_walk_states` answer, so a withdrawn reading draws no "changed" mark (Gap 1).
  The window title carries no mark: it cannot show a movement, and a title that changes with every
  age would rename the window each minute. The pick is reversible.
- **Gap 6 — The timing proof already exists (g):** the request says the timing proof "does not exist
  today" and that the scripted server "has no size setting". At the base both timing tests exist,
  at 14 trail stations and at 79 with 28 unpicked seeds, change the scripted answer at a known
  moment, keep the field's text and focus, and pass; the size is set by the fixture's answers rather
  than by the server (Verified Claims). So CP-517 states what the base does and adds what this change
  owes it: the mark must land within the same 2 seconds. These two tests are the ones that change;
  each keeps asserting everything it asserts today. Where the size is set stays the design's.
- **Gap 7 — QC-47 for the Rust units (e):** the request defers the core's QC-47 test. QC-47 binds
  every multi-module unit, and a check a record requires folds in whatever the request defers. But
  the NFDR itself sequences this one: RN-31 says the card "owes that line before a change can add the
  test and pass its gates", the test fails on a missing tool (QC-47: "A missing tool fails the test;
  it never skips it"), and the card's `Setup command:` and `Dependencies command:` install no
  `cargo-modules` today (Verified Claims). The card is the PM's, not this change's. So CP-521 states
  what QC-47 asks of this change now — no new cycle in either Rust unit — and names the change RN-31
  gives the test to. The web package's QC-47 test exists and is held by CP-520. This is not a records
  defect: no two records contradict each other, and the check depends on the card, not on a
  behaviour this spec hands on.
- **Gap 8 — The Behave step CP-511 must keep passing (b):** in
  `ka_desk_shows_nothing_of_a_journey_reading_the_server_stops_offering.feature`, the step "the words
  in "Where the project stands" that read "just now" name its stations and its seed, and do not say
  that anything could not be shown" requires the words "station" and "seed" in the marked words of
  that part. CP-511 rewords the return line, and the request lists every committed Behave scenario
  among what must not be weakened. Nothing in CP-511 needs those two words gone: the request asks only
  that the words claim no station and no seed the reading does not give. So CP-511 keeps both words in
  the new line and the step does not change. This narrows the content seat's choice of words by those
  two words, which the committed step already fixed. Its *Walked so far* twin is unchanged too.
- **Gap 9 — The core test that changes (f):** `no_other_part_has_a_change_line`
  (`crates/ka-desk-core/src/domain/project_screen/tests/change_lines.rs` lines 39–45) asserts that
  *Running now* has no change line, which CP-503 and CP-504 make false. It keeps asserting that
  *What waits on you* and *Seeds not yet picked* have none, and that a project with no change of
  state has none in *Running now*. `no_other_line_marks_a_change` checks screens with no earlier
  view, which CP-508 leaves with no mark, so it need not change; whether it is reshaped is the
  design's.
- **Gap 10 — Records checks the request names only in part (e):** NFDR § 9's layer-1 rule tests
  (CP-518), QC-13's motion tests (CP-519), the layer-6 checks and QC-11 (CP-520), QC-31 (CP-522) and
  the reviews of QC-2, QC-23, QC-24 and QC-25 (CP-523) bind what this change adds. The request names
  the timing test and the Behave bar, not these, and each is stated because a check a record requires
  of the change folds in.
- **Gap 11 — The mark's shape (b):** the words are the content seat's (CP-510), but QA's tests need
  a fixed shape to find. CP-503 to CP-505 pin only ` · ` and the age after the word, the shape every
  change line has today and the one CONTENT.md gives a state and its age, and UX-I8's own example
  "New · just now".
- **Gap 12 — When a mark ends (b):** UXD UX-I8 ends a mark in two cases only: the item changes
  again, or the owner switches project. CP-508 keeps exactly those, plus a line leaving, which ends its
  mark because the line is gone. The same project opened again, and the project view coming back to
  the same project from another screen, are not a switch, so the marks stay, and CP-502 compares the
  next answers with the last ones drawn for that project rather than treating them as a first answer.
  A switch is the project view opening on a project other than the one it last showed, so a project
  switched back to later opens with no mark. Keeping a mark is the conservative pick: it only keeps a
  word on screen that says what changed and when, and can be reversed.
- **Gap 13 — How CP-511's words are checked (b):** the request says the new wording "must not claim a
  station or a seed the reading does not give", and the line today, "Open stations and picked seed
  shown again", makes that claim through "Open" and "picked". Whether words imply a claim has no
  measure, so CP-511 states one a test can apply to the words: no word beginning "open" or "pick", no
  station or seed named, and the words "station" and "seed" kept (Gap 8). The words themselves stay
  the content seat's (CP-510).
- **Gap 14 — QC-48 for this change (e):** QC-48 names the layer-6 command as its check, but the NFDR
  says no test asserts it yet and calls that test a later change's work (RN-33). CP-520 no longer
  names that command as QC-48's evidence. It holds QC-48 as a property of the finished change, that
  `web/src/logger.ts` imports no module of the product, read from that file's import statements at
  review. Adding the QC-48 test is not asked of this change, as RN-33 places it. This is not a records
  defect: no two records contradict each other, and the check depends on no behaviour this spec hands
  on.
- **Gap 15 — The size budget (b):** the request does not name the product's code-quality
  measurement. `docs/code-quality.md` says a production file over its size budget fails it, and the
  product's setting is `"fail"`. This change adds code to the core's project screen and to the web
  surface, which are production files, so CP-525 states that none of them fails the measurement. It
  binds only the files this change adds or alters, because a file the change leaves as it is is not
  this change's to fix.

---

## Review fold

1. The code-quality measurement is named nowhere — fixed: CP-525 added under *The code-quality measurement*; Examples row; Verified Claims row; Locked Answers Gap 15
2. The spec weakens a committed Behave step, for a reason that does not hold — fixed: CP-511 keeps the words "station" and "seed"; CP-524 changes no committed step; Locked Answers Gap 8 rewritten; Examples row for the close; Verified Claims row for the step
3. Marks are cleared in cases where UX-I8 keeps them — fixed: CP-508 ends a mark only on its line changing or leaving or a project switch; CP-502 compares a reopened project's answers with the last ones drawn; CP-518's list; two Examples rows; Locked Answers Gap 12
4. "Nor imply" has no measure — fixed: CP-511 states a word test in place of "nor imply"; Examples row; Locked Answers Gap 13
5. The command CP-520 names does not check QC-48 — fixed: CP-520 no longer names the layer-6 command as QC-48's evidence and holds QC-48 by reading the logger's import statements at review; Examples row; Verified Claims rows; Locked Answers Gap 14
