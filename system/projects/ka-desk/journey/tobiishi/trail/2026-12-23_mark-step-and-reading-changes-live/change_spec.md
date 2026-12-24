# Change Spec — Mark the running step's change in the scene, and the two other readings coming and going

**Date:** 2026-12-23
**Category:** feature
**Behaviour:** changing
**Request:** the **Request** of this folder's `change_request.md`, quoted whole:

> Two kinds of change of state still redraw silently in ka-desk's project view, and this change marks both, live. First, when the running step changes (one step ends and the next starts), the scene must show it as a movement, not as one stone vanishing and another appearing: today `products/ka-desk/web/src/view/scene.ts` (lines 101–114) redraws and re-attaches the recurring motion with no transition for that change. The panel already marks the step's line with a word and an age; the scene now moves too (UXD UX-F2 step 5, FDR R-57). Second, when the server stops offering `read_change_step` or `read_walk_states`, or offers it again, the parts those readings feed must carry a word saying so and how long ago, and with motion on a movement, just as the journey reading's withdrawal and return already do. Today the core gives that change line only for `read_journey` (`products/ka-desk/crates/ka-desk-core/src/domain/project_screen/running.rs` lines 18–55, `changed.rs` lines 18–30). The word must never claim that information the server does not give has changed; it says only that a reading stopped being offered or came back. The words are the content seat's to write. With Pause or macOS reduced motion on, both changes are still marked, with their word and no movement (FDR R-61). What must not be weakened: the standing change-mark keys and their independent ages (`products/ka-desk/crates/ka-desk-core/src/domain/change_marks.rs`) stay as they are; no change moves focus or reloads the page; nothing on screen asks for a move or sends an answer; nothing the server does not give is shown as empty or as a guess; no new scene object is drawn for a chain of steps the readings do not give. This change also adds the missing key assertion for pending, refused and superseded openings (`products/ka-desk/crates/ka-desk-core/src/domain/desk/tests/change_marks.rs` lines 255–286), because that is a proof gap of the same change-mark capability. Out of scope here, and staying with the station for later units: item 8's reflow and offline typefaces, QC-36's warn lines, moving the motion assembly out of `web/src/motion/index.ts`, the two earlier motion-rule tests, the owner's panel remarks and the owner's real-Mac sign-off.

**Language resolution:** Rust — step 1, project card `Languages:` — `<CORE>/doctrine/engineering/languages/rust/README.md`; TypeScript — step 1, project card `Languages:` — `<CORE>/doctrine/engineering/languages/typescript/README.md`. No rule below renders a language-level fact, so no packet line decides a rule.

**Review folded:** b6e390c16be909e0

---

## Change Summary

When the step a running change is on changes, its stone in the scene now moves once, while motion
runs, in the same view that marks the step's line in *Running now*. Pause and reduced motion keep the
stone still and keep the line's word. When the journey server stops offering `read_change_step` or
`read_walk_states`, or offers it again, *Running now* draws a line for that reading. The line says
the reading is no longer given, or is given again, and how long ago. It rises once while motion runs
and stands still with its words while motion is stopped. The desk test of pending, refused and
superseded openings now also asserts that the standing mark keeps its key.

**Sizing decision:** one capability, "every change of state is marked live", for the two kinds of
change of state on S-1's project view that are still redrawn without a movement or a word (FDR R-57,
R-61; UXD UX-F2 step 5, UX-I8; `products/ka-desk/docs/SDD.md` § 6 S-1). The stone's movement and the
two readings' lines are obligations of that one capability. The key assertion is that capability's
missing proof. So they stay together. The scene's other objects, the header and the waiting part are
other responsibilities and stay out (`<CORE>/prompts/pm_right_size.md` § Right-size to one honest
merge). The request's own size estimate, about 20–30 files, is not clearly bigger than the sealed
change it continues, so the change stays whole. Red when the change opens: none of the committed
cases. The cases this change adds start red, and the committed cases it names as changing (Locked
Answers, Gap 10) change in this same change, so it ends green.

**Terms used below.** *The three readings*, *a change of state*, *a mark* and *motion runs* /
*motion is stopped* are as CP-502, CP-503 and CP-483 to CP-486 define them. In the records' own
terms: the three readings are `read_journey`, `read_change_step` and `read_walk_states`; a change of
state is what UXD UX-I8 calls one; a mark is a word and its age beside the item, one of the three
`docs/CONTENT.md` RN-10 names ("New · {age}", "Updated · {age}" and "Something shown here before is no
longer given · {age}"); motion is stopped while the "Pause motion" control or macOS's reduced-motion
setting is on (FDR R-59, R-60; UXD UX-I16), and runs otherwise. Every `CP-<n>` this spec cites and
does not define is a rule of a sealed ka-desk change spec, filed under the project's
`journey/tobiishi/trail/`: the series is the project's, and no number is reused. *A stone's step* is the
step that the `read_change_step` answer gives at the stone's position: the first stone is the first
step, the second stone the second step, and so on. In *Running now* that step is drawn as the line
"Step: {step name}" at the same position under the "Change in flight" line. *A mark first given* is a
mark whose key the project view has not shown before. *A listing* is the journey server's answer, while
it can be reached, to which tools it offers. *The DESIGN row for X* is the row for X in the table under
`docs/DESIGN.md` § Components, *Motion*, read with the paragraphs under that table. The product's
location is `project.md` `Product path:`, and the paths below are relative to it.

---

## Rules

### The running step's movement in the scene

- **CP-570:** A stone moves in the view that first gives a mark (CP-503) to one of its step's lines in
  *Running now*. Those lines are the step's own "Step: {step name}" line, any line nested under it,
  and the "Change in flight" line it is nested under. Only the lines the `read_change_step` answer
  draws count. A step line under a running walk, drawn from `read_walk_states`, never moves a stone.
  Each of these moves a stone:
  - a step at a position gives way to a different step, so that position's stone moves;
  - a step is added, so the new stone moves as it first appears;
  - the change in flight is replaced, so every stone of the new change moves;
  - a run name nested under a step changes, so that step's stone moves.

  None of these moves any stone:
  - a view that draws a standing mark again, because its age moved on;
  - the same project opened again;
  - the project view coming back from another screen;
  - the server answering again after a loss, where the step's lines carry only marks they carried
    before the loss, drawn again (CP-509);
  - the first view after ka-desk starts, or after the owner switches project, because no mark is
    given there (CP-502, CP-508).

  After a loss, the first answer the server gives is compared with the last reading before the loss,
  because a lost connection does not advance the baseline (`docs/CONTENT.md` RN-10). So a step that
  changed while the server was lost gets its mark in the first view after the server answers again,
  and its stone moves in that view, as the first list says. A stone moves only in a view that draws it
  (Locked Answers, Gap 1).
- **CP-571:** While motion runs, each stone CP-570 names moves once. The movement starts in the view
  that first gives the mark, ends within 240 ms of that view, and then the stone stands still at the
  place CP-554 gives it. Its form and distance are the design run's, within this rule:
  - only that stone takes this movement, and its ball moves with it, stays on it and keeps hopping as
    CP-549 says;
  - no other object takes part in this movement or leaves its place, and CP-554 still holds every
    object's place. The scene's recurring motions go on as the rows of the DESIGN table for them set,
    the running ball's hop, the seed rings' bob, the lanterns' swing, the sun, the rays and the water
    lines among them; they are not part of this movement;
  - the movement changes no colour and no opacity (DESIGN § *Elevation & Depth*: "Opacity over time
    remains limited to the approved entry and ripple motions");
  - a later view that arrives while it runs neither cuts it short nor plays it again (DESIGN
    § Components, *Motion*: "A state change finishes within its duration even if later readings
    arrive").

  The 240 ms is the duration the DESIGN row for *Live state change* gives (Locked Answers, Gap 2).
- **CP-572:** While motion is stopped, no stone moves. A stone CP-570 names stands at its place from
  the view that gives the mark, and the step's word is the mark on its line in *Running now* (FDR
  R-61; CP-503). Pausing part way through a movement leaves the stone where reduced motion draws it.
  When motion runs again, no movement is played again (DESIGN § Components, *Motion*: "Paused or
  reduced motion is static … New states appear at once with their persistent words"; UXD UX-I16,
  UX-A7).
- **CP-573:** The movement draws nothing new. It adds no object, no stone for a step the readings do
  not give, no stone for a finished step, no trail of steps and no word. A stone that the newer view
  no longer draws leaves at once, with no movement: when a step leaves, when the change in flight ends,
  or when `read_change_step` or `read_journey` stops being offered. In these cases the movement on
  screen is the line *Running now* draws (CP-504, CP-575). CP-554, CP-560 and CP-561 hold as they
  stand. The scene draws only what the view's scene gives. It places each object by its kind and its
  position among that kind. It stays hidden from assistive technology and inert. No stone's movement
  and no stone leaving reloads the page (UXD UX-I11: "with no reload") (Locked Answers, Gap 3).

### *Running now* says when one of its two readings stops being offered or comes back

- **CP-574:** For each of `read_change_step` and `read_walk_states`, taken one at a time:
  - **Withdrawn.** The reading is withdrawn when a listing ka-desk takes while the project is open
    does not name it, and the listing before it did. For the first listing after the project opens,
    "the listing before" is the one in force when the project opened.
  - **Back.** The reading comes back when a later listing names it again while its withdrawal still
    stands: it was withdrawn during the same opening, or its withdrawal line was kept through the
    same project opened again (CP-577). A reading that was not offered when the project opened, with
    no withdrawal line of its own standing, and is then named has not come back, and draws no line.
  - **Lost server.** No listing is taken while the journey server is lost. The first listing after
    the server answers again is compared with the last listing before the loss.

  The two readings are withdrawn and come back each on its own, and each is apart from `read_journey`
  (Locked Answers, Gap 4).
- **CP-575:** *Running now* draws one line for each of the two readings that was withdrawn or came
  back. The line marks only that reading's latest withdrawal or return. A return replaces the
  withdrawal line and a withdrawal replaces the return line, so each reading has at most one such line.
  *Running now* draws its lines in this order:
  1. "Reading the journey", where drawn;
  2. what the `read_change_step` answer draws, or the line saying it can't be shown or reached;
  3. the line of CP-575 for `read_change_step`;
  4. what the `read_walk_states` answer draws, or the line saying it can't be shown or reached;
  5. the line of CP-575 for `read_walk_states`;
  6. "Nothing is running.", where drawn.

  "Nothing is running." is drawn exactly when it is drawn today: both readings answered, neither drew
  a line, and nothing else applies. A line of CP-575 neither stands in its place nor stops it being
  drawn. A line of CP-575 has no copy control, no path and no "Old" mark (Locked Answers, Gap 6).
- **CP-576:** Each line of CP-575 ends with ` · ` and the age of its withdrawal or return. The age
  counts from the view that first showed that withdrawal or return, and moves on with later views. It
  reads as every age on the project view reads: "just now" below one minute, then "{n} min ago",
  "{n} hr ago", "1 day ago" and "{n} days ago", in completed whole units and never rounded up
  (`docs/CONTENT.md` § *Grammar and mechanics*). A change in the age words alone draws no new line and
  moves nothing (UXD UX-I8: "A clock that counts … updates without moving").
- **CP-577:** A line of CP-575 stays, its age moving on, until one of these ends it:
  - the same reading's next withdrawal or return replaces it;
  - the owner switches project, meaning the project view opens on a project other than the one it
    last showed (UXD UX-I8: "until that item changes again or the owner switches project").

  These keep the line, drawn again with its age still counted from the view that first showed it:
  - the same project opened again, by choosing it or by naming it in the "Project name" field;
  - the project view giving way to another screen and then coming back to the same project.

  ka-desk starts with no such line, because none is kept between launches. While the journey server
  is lost, each line still standing stays drawn in its place, its age moving on, as part of the last
  reading that *Running now* keeps marked old (UXD UX-I9: "the screen keeps the last reading"). Losing
  the server neither ends a line nor replaces it. No new line is drawn while it is lost, because no
  listing is taken (CP-574) (Locked Answers, Gap 7).

### The words

- **CP-578:** The words of every line of CP-575 come from the change's `change_text.md`, written to
  `docs/CONTENT.md` and the writing bar. Each line is its words, then ` · `, then the age, with no
  final period. The words obey these rules:
  - The withdrawal line says that what *Running now* shows from that reading is no longer given by
    KensaiApp's journey server.
  - The return line says it is given again. It never says it is shown.
  - Each line says which reading it is about: whether a change is in flight (`read_change_step`), or
    which walks are running (`read_walk_states`). So the two readings' withdrawal lines differ in
    their words, and so do their return lines.
  - No line names a particular change, step, run, walk, station, seed or file: no name the journey
    gives one, such as a change key, a step's name or a walk's name. The plain words for those kinds,
    such as "change" or "walks", may stand, as the bullet above needs them.
  - No line holds any of the whole words "new", "updated", "changed", "started", "ended", "finished"
    or "done", in any case.
  - The words before ` · ` say that the age is when ka-desk first showed the withdrawal or return,
    never when the server stopped or started offering the reading. Every one of the four lines says
    so, because any of them may first be shown on the first listing after a lost server, when the
    withdrawal or return may be older than its age says (`docs/CONTENT.md` § *Grammar and mechanics*,
    the line on an item-update mark's age; § *Item updates*: "Recovery may reveal an older event for
    the first time: never say that event happened just now").

  The words themselves are the content seat's (Locked Answers, Gap 5, Gap 8).

### Motion, focus and reading for the lines

- **CP-579:** While motion runs, each line of CP-575 rises once as the DESIGN row for *Live state
  change* sets, and then stands still. That applies when it first appears and when a return replaces
  a withdrawal or the reverse. Its words are on screen from the first frame it is drawn, fully
  opaque, and stay after the rise. A later view that changes only its age moves nothing. A later view
  that arrives during the rise and keeps the line, whatever else it changes, neither cuts the rise
  short nor plays it again (DESIGN § Components, *Motion*: "A state change finishes within its
  duration even if later readings arrive"). A later view that replaces the line with the same
  reading's next withdrawal or return draws the new line, which rises once as above. A line inside
  a panel still entering arrives with the panel, as a change line does today (CP-481, CP-512). While
  motion is stopped, the line appears at once at its resting place with its words, and nothing moves
  or fades (FDR R-61; DESIGN § Components, *Motion*, the paragraph on paused or reduced motion).
- **CP-580:** A line of CP-575 appearing, being replaced or leaving moves no keyboard focus, clears no
  field, keeps the text the owner is typing, scrolls nothing and reloads no page (UXD UX-I11). Where a
  withdrawal removes the line
  that holds focus, focus goes to the line that takes its place in *Running now*, as it does today
  (FDR R-124; UXD UX-I11). No line of CP-575 is announced to assistive technology, because UXD UX-A9's
  list of what is announced holds none of them. Each carries its meaning in words, and its words hold
  a contrast of at least 4.5 to 1 against what is behind them, measured against the lightest and the
  darkest colour behind them at any moment (UXD UX-A2), as CP-489 measures (FDR R-62, R-63).

### What stays as it is

- **CP-581:** This change alters none of the following, and the committed tests named for each in
  *Verified Claims* pass with every assertion unchanged, except the two Behave scenarios Locked
  Answers Gap 10 names. Those change only as Gap 10 says and keep every assertion Gap 10 lists for
  them, the header carrying no mark among them:
  - **The journey reading's lines.** CP-439's lines are drawn when and where they are today, keyed as
    today, in the words CP-511 left them ("No longer given by KensaiApp's journey server · {age}",
    "Station and seed details shown again · {age}" and "Stations walked so far shown again ·
    {age}").
  - **The "can't be shown yet" and "can't be shown, because ka-desk can't reach" lines.** Those of
    `read_change_step` and `read_walk_states` keep their words and their places.
  - **The header.** When either reading is withdrawn or comes back, the header's state words read as
    today and carry no mark. The window title keeps its words (CP-502, CP-505, CP-506).
  - **The marks.** The standing marks keep their keys and their independent ages. A withdrawal or
    return gives no mark of CP-503 to CP-505 and ends none. The first answer after a return is
    compared with the last answer drawn from that reading, as CP-502 says.
  - **The other parts.** No part but *Running now* draws a line of CP-575.

### Where the rules live

- **CP-582:** The view the core sends gives every one of these, and the page draws them as given. It
  works none of them out by comparing views itself (NFDR QC-2; ADR-0004; SDD § 3, where the
  `project-view` row owns "renderable view records" and the `view-renderer` row must not own
  "Guessing state"):
  - which stones move, and whether a stone's movement is new in this view;
  - which lines of CP-575 stand, with their words and ages.

  Every movement this change adds, of a stone and of a line, is started only through `web/src/motion/`
  (NFDR QC-13; SDD § 3, where the `motion-controller` row owns "state transitions"). The view starts
  no animation (SDD § 3, the `view-renderer` row; SDD RN-23).

### The key assertion

- **CP-583:** The desk test `pending_refused_and_superseded_openings_keep_the_published_opening_serial`
  (`crates/ka-desk-core/src/domain/desk/tests/change_marks.rs` lines 255–286) also asserts that, after
  the pending, the refused and the superseded openings, the mark on "Step: review" has the same key it
  had before them. It keeps every assertion it makes today: the published opening serial and the
  mark's words "Updated · just now".

### Checks the records require of this change

- **CP-584:** The core's rules of CP-570, CP-574 to CP-578 and CP-581 are covered by unit tests under
  `cargo test -p ka-desk-core` (NFDR § 9, layer 1: "every rule of the screen"). They include these
  cases:
  - **Stones (CP-570).** A stone is given as moving in the view whose step line, a line nested under
    it, or its change line first gets a mark. A view that redraws a standing mark gives no stone as
    moving, nor does reopening, nor coming back from another screen. A step line of a running walk
    moves no stone. After a loss, a step that changed while the server was lost gives its stone as
    moving in the first view after the server answers again, and a step that did not change gives
    none.
  - **Withdrawal and return (CP-574).** For each of the two readings: a withdrawal, then a return,
    draws each line in its place. A reading not offered at opening and then named draws none. A
    withdrawal, then the same project opened again, then a listing naming the reading draws the
    return line in place of the kept withdrawal line.
  - **Lines while lost (CP-577).** A line standing when the server is lost stays drawn while it is
    lost, its age moving on. No new line is drawn while lost. The line still stands after the server
    answers again, until a listing replaces it.
  - **Ages and lifetime (CP-576, CP-577).** The age moves on. A line stays through the same project
    reopened, and is gone after a project switch.
  - **Order (CP-575).** "Nothing is running." is still drawn beside a line of CP-575.
  - **What stays (CP-581).** A withdrawal or return gives no header mark and changes no standing mark's
    key or age.
- **CP-585:** The motion tests NFDR QC-13 names in `web/tests/ui/` pass under
  `pnpm --dir web exec vitest run tests/ui` and cover what this change adds:
  - **Stopped.** With the "Pause motion" control on, and again with reduced motion on, a view that
    gives a stone a movement, or adds a line of CP-575, starts no animation, and the line shows its
    words.
  - **Running.** With motion running, the stone moves once and stands still within 240 ms. No other
    scene object takes part in that movement or leaves its place, while the recurring motions the
    DESIGN table sets go on, and no keyframe of the movement holds a colour or an opacity. The line
    rises once. A later view that changes only an age moves nothing, and a later view that arrives
    during the rise and changes another line neither cuts the rise short nor restarts it.
  - **Controls and focus.** While a stone moves and a line rises, a control of the parts acts at the
    press, the focused control's whole focus ring stays visible, and the page is not reloaded (UXD
    UX-I11; NFDR QC-13: "Effects neither delay actions nor hide focus"; FDR R-126).
- **CP-586:** The layer-6 checks pass:
  - `pnpm --dir web exec vitest run tests/architecture`, holding:
    - `animate(` and `console.` only in `web/src/motion/` and `web/src/logger.ts` (QC-13);
    - the import rules of `web/src/view/`, `web/src/motion/`, `web/src/bridge/` and
      `web/src/logger.ts` (QC-8, QC-9, QC-10, QC-48);
    - no component framework, 3D engine or WebGL context (QC-4);
    - no `innerHTML`, `outerHTML`, `insertAdjacentHTML`, `document.write` or `eval` (QC-18);
    - the web package's no-cycle and public-item check (QC-47).
  - `cargo test -p ka-desk-core --test architecture` and `cargo test -p ka-desk-app --test
    architecture`, holding QC-5's one-way edge from `ports` to `domain` and QC-47's crawk run and
    public-item list for each Rust unit.
  - `cargo clippy --workspace --all-targets -- -D warnings`, so the core still reaches no clock
    (QC-11).
- **CP-587:** No field this change adds to the view holds personal data. A stone's movement carries
  no word, and a line of CP-575 is fixed words and an age. NFDR QC-31 is reviewed here and re-reviewed
  at `development-design`. The settings file gains no field, and no line or movement is kept between
  launches (FDR R-13; NFDR QC-29).
- **CP-588:** The reviews the NFDR names for a change of this shape are held at `development-design`:
  - QC-2, for a change touching `web/src/view/`: the surface derives no journey state, CP-582's split
    included;
  - QC-24: any crate added to a `Cargo.toml`, or package added to `web/package.json`, is named with
    its reason;
  - QC-25: any point where data enters ka-desk that the change adds is reviewed against its set.

  The change's `development-security` step screens the dependencies as QC-23 states.
- **CP-589:** The committed timing tests at both sizes NFDR QC-32 names pass with every assertion
  unchanged. They are `a_change_on_disk_shows_within_two_seconds_at_trackers_size` and
  `a_change_on_disk_shows_within_two_seconds_with_seventy_nine_trail_stations_and_twenty_eight_unpicked_seeds_on_its_disk`,
  in `web/tests/e2e/project.spec.ts`, and each changes the scripted change-step answer at a known
  moment.
- **CP-590:** These all pass:
  - the project card's `Test command:`, whole, run as the close runs it (NFDR QC-49);
  - each command of SDD § 6 S-1's machine bar that runs from the product's location;
  - `behave .behave`, run from the product's location (NFDR § 9, layer 7, "the FDR's rules as Behave
    scenarios"; QC-45's layer-7 row). This includes the two scenarios Gap 10 names as changing and
    every scenario QA's step adds for this change.

### The code-quality measurement

- **CP-591:** No production file this change adds or alters fails the product's code-quality
  measurement, `python3 tools/code_quality.pyz --config code-quality.json --output
  artifacts/code-quality`, run from the product's location. The product's `code-quality.json` sets
  `"size_budget": "fail"`, so a production file over its language's size budget, or one whose size
  was not measured, fails the measurement (`docs/code-quality.md`, *Choose whether a file over its
  size budget fails*). Test files have no budget there, and function size, complexity and duplication
  never fail it (Locked Answers, Gap 11).

---

## Examples

| Scenario | Expected behavior |
|---|---|
| CP-570 — the change-step answer goes from step "plan" to step "review" at the first position, with motion running | "Step: review" carries a mark ending "· just now"; the first stone moves once in the same view; no other stone, gate or post leaves its place or takes part in the movement. |
| CP-570 — the change-step answer adds "review" after "plan" | "Step: review" carries "New · just now"; the second stone moves as it first appears; the first stone does not move. |
| CP-570 — the change in flight goes from "2026-12-09_a" (step "plan") to "2026-12-09_b" (step "plan") | "Change in flight: 2026-12-09_b" carries a mark; every stone moves once. |
| CP-570 — the scripted server changes a running walk's step, with no change in flight | The walk's step line carries its mark; no stone moves. |
| CP-570 — a mark stands on "Step: review"; its age moves on to "2 min ago" | No stone moves. |
| CP-570 — a mark stands on "Step: review"; the owner names tracker18 again in the "Project name" field | The mark is drawn again with its age; no stone moves. |
| CP-570 — the owner opens tracker18 for the first time since ka-desk started | No mark and no stone moves. |
| CP-570 — the server is lost while step "plan" runs at the first position, and answers again with step "review" there | "Step: review" carries its mark in the first view after the server answers again; the first stone moves once in that view. |
| CP-570 — the server is lost and answers again with the same steps | Each standing mark is drawn again with its age; no stone moves. |
| CP-571 — the first stone moves | It stands still at its place within 240 ms; its ball stays on it and keeps hopping; the seed rings, the lanterns and the sun go on with their recurring motion; no colour or opacity changes. |
| CP-571 — a newer view with only an age change arrives 100 ms into the movement | The movement neither restarts nor stops early. |
| CP-572 — "Pause motion" is on (or macOS reduced motion is on); the step changes | The stone stands at its place at once; "Step: review" carries its mark; no animation runs. |
| CP-572 — pause pressed 120 ms into a stone's movement | The stone stands where reduced motion draws it; unpausing plays no movement again. |
| CP-573 — the change-step answer goes from "plan, review" to "plan" | "Step: review" leaves; the second stone leaves at once with no movement; *Running now* draws its removal line (CP-504). |
| CP-573 — the change ends, so no step is given | Every stone leaves at once; no stone for a finished step is drawn. |
| CP-574 — the project opens with all three readings listed; the server then stops listing `read_walk_states` | *Running now* draws the walk-states withdrawal line ending "· just now", after "Which walks are running can't be shown yet." |
| CP-574 — the project opens while `read_change_step` is not listed; later it is listed | No line of CP-575 is drawn for it. |
| CP-574 — the server is lost, then answers again without `read_change_step` | No new line while lost; on the first listing after, the change-step withdrawal line, its words saying the age is when ka-desk first showed it, ending "· just now". |
| CP-574 — `read_walk_states` is withdrawn; the owner names tracker18 again; the server then lists `read_walk_states` again | The kept withdrawal line gives way to the walk-states return line, ending "· just now". |
| CP-575 — both readings withdrawn | *Running now* reads: the change-step "can't be shown yet" line, its withdrawal line, the walks' "can't be shown yet" line, its withdrawal line. |
| CP-575 — `read_change_step` comes back and answers "nothing pending"; walk-states answers no running walk | The change-step return line, then "Nothing is running." last. |
| CP-576 — a withdrawal line is three minutes old | It ends "· 3 min ago" and does not move. |
| CP-577 — a withdrawal line stands; the owner names tracker18 again | The line is drawn again, its age still counted from when it was first shown. |
| CP-577 — a withdrawal line stands; the owner opens another project, then tracker18 again | Neither view shows the line. |
| CP-577 — a withdrawal line stands at "2 min ago"; the server is lost for three minutes, then answers again with a listing that still does not name the reading | The line stays in *Running now* while it is marked old, reads "· 5 min ago" by the end, and is still there after the server answers. |
| CP-578 — the content step writes the lines | Four lines in `change_text.md`, each ending " · " and the age, no final period. The two readings' lines differ. None holds "new", "updated", "changed", "started", "ended", "finished" or "done". None names a particular change, step, run, walk, station, seed or file. Each says its age is when ka-desk first showed it. |
| CP-579 — motion runs; `read_walk_states` stops being listed | The line's words show in its first frame and it rises once within 240 ms; a return later rises again. |
| CP-579 — "Pause motion" on; `read_change_step` comes back | The return line appears at once at rest; nothing moves or fades. |
| CP-579 — 100 ms into a walk-states withdrawal line's rise, a view arrives in which "Step: review" first gets its mark | The line's rise finishes within its 240 ms, neither restarting nor stopping early. |
| CP-580 — the owner has typed "a half-typed name" in the "Project name" field, focus there, when `read_walk_states` stops being listed | The text stays, focus stays, nothing scrolls, nothing is announced, and the page is not reloaded. |
| CP-581 — `read_walk_states` stops being listed while the header reads "Walk running" | The header reads "State cannot be shown yet" with no mark; the window title is "tracker18 — State cannot be shown yet". |
| CP-581 — `read_journey` stops being listed, then comes back | Only CP-439's lines in *Where the project stands* and *Walked so far*, in today's words; no line of CP-575. |
| CP-582 — the page is handed a view whose step line's words differ from the last view's, but no stone is given as moving | No stone moves. |
| CP-583 — the desk test runs | It finds the mark on "Step: review" with the same key before and after the three openings, reading "Updated · just now". |
| CP-584 — `cargo test -p ka-desk-core` | Each case CP-584 lists is asserted and passes. |
| CP-585 — the motion tests run with pause on, with reduced motion on, and running | No animation while stopped; one stone movement within 240 ms and one line rise while running; controls act and focus stays visible during both. |
| CP-586 — a module of `web/src/view/` calls `animate(` to move a stone | The layer-6 test fails. |
| CP-587 — the design adds a field for a stone's movement | It holds no word and no personal data. |
| CP-588 — the design adds no package and no entry point | Its review says so against QC-24 and QC-25, and its QC-2 review states that the core decides which stone moves. |
| CP-589 — the timing tests at 14 and 79 trail stations | Both pass unchanged. |
| CP-590 — the close | The card's `Test command:` exits 0 and `behave .behave` passes, the changed scenarios included. |
| CP-591 — a production file the change alters ends over its size budget | The measurement exits nonzero and lists it. |

---

## Verified Claims

No rule renders a language-level fact, so this spec has no rendering rows. Every row below was run
or read in the product worktree at the base commit, 7272d882.

| Claim | Verified by | What came back |
|---|---|---|
| Today a step change starts no movement in the scene, and the request's lines 101–114 now lie inside the object-drawing function (CP-570, CP-571) | Read `web/src/view/scene.ts` lines 92–131 and 159–169 | A kept key keeps its node and takes the new name through `dataset`; `update` calls only `drawObjects`, `arrange` and `motion.attachScene` — 7272d882 |
| Attaching the scene again restarts nothing | `pnpm exec vitest run tests/ui/motion.test.ts`, test `attaching_again_restarts_nothing`, from `web/` | passed — 7272d882 |
| Stones are one per step the change-step answer gives, keyed by kind and position, each marked running (the stone/step pairing CP-570 uses) | Read `crates/ka-desk-core/src/domain/scene.rs` lines 29–43 and 66–81 | `change.steps` in order; `format!("{prefix}-{index}")`; `running: true` — 7272d882 |
| Today a step change marks the step's line "Updated · just now" | `cargo test -p ka-desk-core --lib -- desk::tests::change_marks`, test `a_published_change_is_marked_and_a_tick_that_changes_nothing_publishes_nothing` | passed — 7272d882 |
| Today no change line is drawn when `read_change_step` or `read_walk_states` is withdrawn or comes back (CP-574, CP-575) | Read `crates/ka-desk-core/src/domain/project_screen/changed.rs` lines 19–31, `domain/project.rs` lines 158–174 and `domain/desk/following.rs` line 116 | `changed_line` returns nothing for *Running now* (line 30); `see_offers` takes only `offers.journey` — 7272d882 |
| A line marked as a change that appears in a newer view rises once (CP-579 extends this) | Read `web/src/view/project-view.ts` lines 110–124; `pnpm exec vitest run tests/ui/motion.test.ts`, test `a_change_line_that_appears_in_a_newer_view_rises_once_and_an_age_change_does_not_move_it` | passed — 7272d882 |
| CP-581, the journey reading's lines, their words and keys | `cargo test -p ka-desk-core --lib -- project_screen::tests::change_lines`; read `crates/ka-desk-core/src/domain/words.rs` lines 253–254 and 265–266 | 7 passed, among them `a_change_line_is_keyed_by_its_kind_and_marks_a_change` and `no_change_line_shows_while_the_server_is_lost`; the three words as quoted — 7272d882 |
| CP-581, the "can't be shown yet" lines of the two readings | `cargo test -p ka-desk-core --lib -- project_screen::tests::running_now` | 19 passed, among them `a_reading_not_offered_says_so_and_never_says_nothing_is_running` and `a_reading_no_longer_offered_shows_nothing_it_held_and_says_it_cannot_be_shown_yet` — 7272d882 |
| CP-581, the header carries no mark when `read_walk_states` is withdrawn, and a standing header mark comes back with the reading (both scenarios change under Gap 10 and keep these assertions) | `uv run --locked behave features/ka_desk_keeps_a_header_mark_while_its_reading_is_withdrawn.feature features/ka_desk_marks_each_change_of_state_where_it_happened.feature -n "Withdrawing and restoring the walk reading" -n "A reading of the walks that stops being offered"`, from `.behave/`, test build | 2 scenarios passed — 7272d882 |
| CP-581, the header's mark is given only from answer to answer | Read `crates/ka-desk-core/src/domain/change_marks.rs` lines 163–166 and `domain/project_screen.rs` line 62 | `state_from_answer` only while the walk-states status is a value — 7272d882 |
| CP-581, the standing marks keep their keys and independent ages | `cargo test -p ka-desk-core --lib -- domain::change_marks` and `-- desk::tests::change_marks`; `pnpm exec vitest run tests/ui/change-marks.test.ts`, from `web/` | 43 passed and 9 passed; the UI file passed whole — 7272d882 |
| CP-573, the scene's places and what it draws | `pnpm exec vitest run tests/ui/scene.test.ts`, among them `an_object_keeps_its_box_when_objects_of_another_kind_appear`, `the_farthest_post_going_moves_no_other_post` and `a_newer_view_updates_the_objects_in_place_by_key` | passed — 7272d882 (scene, motion and change-mark files together: 97 passed) |
| CP-583, the desk test asserts the serial and the mark's words, not its key | Read `crates/ka-desk-core/src/domain/desk/tests/change_marks.rs` lines 255–286; the run above | `assert_eq!(mark_on(…, "Step: review").as_deref(), Some("Updated · just now"))`, no key compared; passed — 7272d882 |
| CP-577, every opening starts a new open project, so the journey reading's lines end on any opening today (the record gap in Out of Scope) | Read `crates/ka-desk-core/src/domain/desk/opening.rs` line 222 and `domain/project.rs` line 137 | `OpenProject::new` with `journey_change: None` — 7272d882 |
| CP-589, the timing tests | `pnpm exec playwright test tests/e2e/project.spec.ts -g "two_seconds"`, from `web/`, test build, Chromium | 2 passed — 7272d882 |
| CP-586 and CP-590's core layers | `cargo test -p ka-desk-core` | 376, 9 and 20 passed — 7272d882 |
| CP-591, the size budget fails the measurement | Read `code-quality.json` line 70 and `docs/code-quality.md` lines 72–76 | `"size_budget": "fail"` — 7272d882 |
| CP-587, the QC-31 review at `development-specs` | Read `docs/nfdr.md` QC-31 and the fields CP-570 and CP-575 describe | A movement flag or key, fixed words and an age; none is about a person |

---

## Out of Scope

- **A mark beside the header's state words when `read_walk_states` is withdrawn or comes back.** UXD
  UX-I8 asks for one, read on the header. The request asks for words in "the parts those readings
  feed". Today the header is marked only from answer to answer
  (`crates/ka-desk-core/src/domain/change_marks.rs` lines 163–166), and CP-581 keeps that. Parked in
  `deferred_decisions.md` as a record gap.
- **The journey reading's lines staying through the same project opened again.** UXD UX-I8 keeps a
  word until its item changes again or the owner switches project. Today every opening starts with no
  journey line (`crates/ka-desk-core/src/domain/desk/opening.rs` line 222), and CP-581 keeps CP-439's
  lines as they are. Parked in `deferred_decisions.md` as a record gap.
- **Movement for a gate or post that appears or leaves, and for stones that leave.** Each such change
  of state is marked and moved in the parts today (CP-503, CP-504, CP-512). A stone that leaves goes at
  once (CP-573). The request asks for the movement of the running step only.
- **Every step of the change's chain as stones, done steps in blue.** UXD UX-F2 steps 3 and 4 and FDR
  R-105 ask for this. The request rules it out: "no new scene object is drawn for a chain of steps the
  readings do not give". No reading gives the chain (SDD RN-21).
- **Waiting items, their marks, movement and announcement.** This is the record gap the sealed
  `ka-desk · tobiishi · 2026-12-10_mark-every-change-of-state-live` already parked. The product shows
  no waiting item in this build.
- **The station's other work.** This covers item 8's reflow and offline typefaces, QC-36's warn
  lines, moving the motion assembly out of `web/src/motion/index.ts`, the two earlier motion-rule
  tests, the owner's panel remarks and the owner's real-Mac sign-off, each as the request names it. It
  also covers the rule-discrimination evidence for the ledger and line-rise rules that the station's
  2026-12-14 note names, which the request does not ask for. This change adds no adapter and no
  failure the core meets, so QC-36 asks no new line of it.
- **Move controls, answer fields, project lists worked out from folders, state judged from a
  folder's files, and any journey file written.** This change adds none.

---

## Locked Answers (the divergence record — self-review 2026-12-23)

- **Gap 1 — Which stones move (b).** The request says the scene must show "the running step
  changes" as a movement. It does not say which stone, or which kinds of difference count.
  - CP-570 ties a stone's movement to the mark its step's lines in *Running now* first get. The
    scene then shows only what the parts say (UXD UX-A12).
  - The scene takes over, unchanged, the rules that already decide when a mark is given. Those are:
    no mark on the first answer, none on reopening or after another screen, a mark after a lost
    server only for a difference from the last reading before the loss, and a new mark when a step
    changes again (CP-502, CP-508, CP-509; `docs/CONTENT.md` RN-10: "a lost connection does not
    advance it").
  - Stones carry no label, so a stone is matched to its step by position, which is how the scene
    places it (CP-554). A run name changing under a step counts, because the parts mark it.
  - The pick is reversible.
- **Gap 2 — How long the stone moves (b).** DESIGN's motion table gives no row for a step's change in
  the scene. Its one row for a change of state is *Live state change*, 240 ms. CP-571 bounds the stone's
  movement by that duration and leaves the movement's form and distance to the design run, which owns
  the aesthetic call. It also states what any form must keep: no other object takes part in it or
  leaves its place, while the scene's recurring motions go on as DESIGN sets them, and no colour or
  opacity changes. The pick is reversible.
- **Gap 3 — A stone that leaves goes at once (b).** A leaving movement would keep drawing, for a
  moment, a step the reading no longer gives. The request forbids that ("nothing the server does not
  give is shown … as a guess"), and so does CP-561. The change of state is still shown as a movement:
  *Running now*'s removal line, or CP-575's line, rises (FDR R-57). UX-F2 step 5 asks for movement in
  the scene when the run moves to the next step. A stone that leaves with no stone in its place is not
  that.
- **Gap 4 — When a reading is withdrawn or comes back (b).** The request names the server stopping
  offering and offering again. CP-574 reads both from the server's listing, as the journey reading's
  withdrawal is read today. It counts a return only while a withdrawal stands: one made in the same
  opening, or one whose line CP-577 kept through the same project opened again. Without the second
  case, a withdrawal line kept through a reopening would go on saying the reading is no longer given
  while the server gives it. A reading that was never withdrawn while its line stood is not given
  "again", and a line saying so would be untrue.
- **Gap 5 — The return is marked when the listing names the reading (b).** The journey reading's
  return line waits for its first answer. CP-575 instead draws the return line in the first view after
  the listing names the reading again. Three reasons:
  - that is the moment the request names ("or offers it again");
  - *Running now* may still say "Reading the journey" at that moment;
  - holding the line back would leave the withdrawal line standing beside whatever the part draws.

  CP-578 keeps the words true at that moment: they say the reading is given again, never that anything
  is shown. What the part draws when a reading is offered again is not altered.
- **Gap 6 — Where the lines stand in *Running now* (b).** The request says only "the parts those
  readings feed". CP-575 puts each line right after the lines of the reading it is about, so the owner
  reads the two together. It keeps "Nothing is running." last and drawn as today, because that line
  says what both readings found and a line about a reading's coming and going is not a finding. Today
  the journey reading's line stands the same way, after the lines that reading draws in its part. The
  pick is reversible.
- **Gap 7 — How long a line stays (b).** The request says "just as the journey reading's withdrawal
  and return already do". The journey's lines end at any opening, the same project's included
  (Verified Claims). UXD UX-I8 binds a word this change adds: it stays "until that item changes again
  or the owner switches project". So CP-577 follows UX-I8, as CP-508 does for marks, and reads the
  request's "just as" as the word, the age and the movement. The journey's own lines are left as they
  are and handed on (Out of Scope). For the same reason a line stays drawn while the server is lost:
  UX-I8 ends it only when its item changes again or the owner switches project, and UX-I9 keeps the
  last reading, marked old. CP-509's handling of marks across a loss, and the journey's own lines,
  which are not drawn while the server is lost (Verified Claims), stay as they are (CP-581).
- **Gap 8 — How CP-578's words are checked (b).** The request says the word "must never claim that
  information the server does not give has changed". Whether words imply a claim has no measure. So
  CP-578 states tests that can be applied to the words:
  - no word of change or completion;
  - no particular change, step, run, walk, station, seed or file named, while the plain words for
    those kinds may stand;
  - each line says which reading it is about;
  - each line says its age is when ka-desk first showed the withdrawal or return.

  The last is needed because two readings feed *Running now*, and two lines with the same words would
  not say which reading came or went. The age's qualification is asked of every line, not only where
  a bare age "would read as" the event's time: that test has no measure, and a line first shown after
  a lost server may be older than its age says. The words themselves stay the content seat's.
- **Gap 9 — Checks the records require that the request does not name (e).** Each of these binds
  what this change adds, and a check a record requires folds in whatever the request leaves out:
  - NFDR § 9's layer-1 rule tests (CP-584);
  - QC-13's motion tests, its clause on actions and focus during effects included (CP-585);
  - the layer-6 checks, QC-5, QC-47 and QC-11 (CP-586);
  - QC-31 (CP-587);
  - the reviews of QC-2, QC-23, QC-24 and QC-25 (CP-588);
  - QC-32's timing tests (CP-589);
  - QC-49, S-1's machine bar and layer 7 (CP-590).

  This change adds two movements, new view fields and new published words. Its new lines rise in the
  part those timing tests read.
- **Gap 10 — Committed tests that change (f).** The request asks for a word in *Running now* when
  `read_walk_states` stops being offered. Two committed Behave scenarios assert there is none. Their
  check finds a mark by its shape, a word, ` · ` and an age, and CP-578 gives the new line that shape
  (`.behave/features/change_marks.py` lines 23–25).
  - `.behave/features/ka_desk_marks_each_change_of_state_where_it_happened.feature`, the scenario "A
    reading of the walks that stops being offered marks nothing in the header or in Running now"
    (lines 125–138). Its title and last step change: *Running now* now shows the walk-states
    withdrawal line, ending "· just now". It keeps asserting that the header reads "State cannot be
    shown yet" and carries no mark for 3 seconds, and that no other line of the project view carries a
    mark.
  - `.behave/features/ka_desk_keeps_a_header_mark_while_its_reading_is_withdrawn.feature`, the
    scenario "Withdrawing and restoring the walk reading hides and restores an existing header mark",
    its step at line 26. That step changes to allow the walk-states withdrawal line in *Running now*.
    It keeps asserting that, for 3 seconds, nothing in the header and no other line carries a mark,
    and every other step of the scenario stays.

  No core, UI or browser test changes for CP-574 to CP-578. The core tests that draw *Running now*
  with a reading not offered set no listing change, so no withdrawal happens in them
  (`crates/ka-desk-core/src/domain/project_screen/tests/running_now.rs` lines 190–245). The
  `no_other_part_has_a_change_line` test withdraws only `read_journey`, so it keeps passing as it
  stands; whether its shape changes is the design's. CP-583's added assertion is the request's own.
- **Gap 11 — The size budget (b).** The request does not name the product's code-quality
  measurement. `docs/code-quality.md` says a production file over its size budget fails it, and the
  product's setting is `"fail"`. This change adds code to the core's project screen and to the web
  scene and motion, so CP-591 states that none of the files it adds or alters fails. It binds only
  those files.

## Review fold

1. A change that reloads the page — fixed: CP-573, CP-580, CP-585, Examples (CP-580)
2. A line's rise and a later view that changes more than its age — fixed: CP-579, CP-585, Examples (CP-579)
3. "Every assertion unchanged" against the two Behave scenarios Gap 10 changes — fixed: CP-581, Verified Claims (the header row)
4. A withdrawal line kept through a reopening can never be replaced by a return — fixed: CP-574, CP-584, Examples (CP-574), Locked Answers Gap 4
5. A step that changed while the server was lost — fixed: CP-570, CP-584, Examples (CP-570), Locked Answers Gap 1
6. The lines vanish while the server is lost — fixed: CP-577, CP-584, Examples (CP-574, CP-577), Locked Answers Gap 7
7. "No other object moves" against the scene's recurring motion — fixed: CP-571, CP-585, Examples (CP-570, CP-571), Locked Answers Gap 2
8. "Names a change … walk" against saying which reading it is about — fixed: CP-578, Examples (CP-578), Locked Answers Gap 8
9. "Where a bare age would read as …" — fixed: CP-578, Examples (CP-574, CP-578), Locked Answers Gap 8
10. Sixteen outside rule numbers that the spec does not locate — fixed: Terms used below, CP-580
