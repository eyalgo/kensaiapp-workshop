# UXD — tracker18

**Status:** Settled
**Owner:** CDO
**Version:** 4 — the lines the end-to-end run prints to the person who runs it become a state, UX-S12, with three forms: a browser that cannot start, the run's own tracker that cannot start, and the line naming the release each started browser ran. It is a state and not a screen, and § 10 says so (UX-S12, § 10, § 11, RN-16), from a stand-in's answer, not the owner's (`products/tracker18/docs/trail/uxd/cycle-3.md` § 2.1). PRD version 5 folded in: the automated checks run in Chrome, Firefox and headless WebKit, and none in the released Safari, so RN-11 takes the PRD's new reason for UX-I13's rule, and UX-S1's prerequisites name what the tests need for each browser they drive (UX-S1, RN-11, RN-17). At 3: tracker18 supports three browsers, Chrome, Firefox and, on a Mac, Safari, and no longer supports Edge (UX-U1, UX-I13, § 9, § 10, RN-11, RN-15), from PRD version 4 and the owner's answer (`products/tracker18/docs/trail/uxd/cycle-2.md` § 3.1). At 2: the owner's six answers folded in (`products/tracker18/docs/trail/uxd/cycle-1.md`): the carry of tracker17's UXD is pinned at version 12, and a later version reaches tracker18 only when this document says so; the Design Read and the dials are confirmed; the board is confirmed, and its keyboard and reading order is the board's sort across all four lanes (UX-S4, UX-F5, UX-I6); the six towers are confirmed, three of them take no state colour, and their heights scale to the largest count (UX-F6, UX-S5); the unreadable-data page carries no display controls, and a drifting background there holds still (UX-F11, UX-S9); the display controls come last in the page's own order and are never fixed over content or a focused control, at any zoom (UX-I14). At 1: first authoring, from PRD version 3. It carries tracker17's experience by pinned reference to tracker17's UXD at version 12, and states what tracker18's surface changes and adds: the board of lanes, the motion, the pause control, the two themes and the accessibility bar that motion and depth bring.
**Inputs read:** PRD Settled (version 5) · PRD trail cycles 1–5 (answered rounds, no Status line) · UXD trail cycles 1–3 and self-answer reports 1–3 (answered rounds, no Status line) · finish line no Status line (`finish_line_template.md` carries none) · SRS Settled (version 5) (a sibling; read for collisions, not a source) · CONTENT Settled (version 3) (downstream; read for the item it raised, not a source) · tracker18 doctrine no Status line (stamped, unfilled) · visual_restrictions Settled (version 2) · voice_restrictions Settled (version 2) · tracker17 PRD Settled (version 9; pinned by the PRD) · tracker17 UXD Settled (version 12) · tracker18 design system no Status line (reference material)

> The UXD is the experience source of truth: the experience-level **what**, derived from the
> settled PRD, authored concurrent with the SRS, and consumed cold by the SDD (so
> the architecture accommodates the experience) and by UI-touching change specs. It is updated
> in place with versioning (bump the line above on each material change); on a revision or a
> re-authoring it is **stable by default** — every delta traces to an owner answer or an
> upstream PRD change. Every entry traces back to a PRD feature, goal, use case, or `## UX
> Notes` item — no entry without a source. Keep technical feasibility and architecture out
> (SRS/SDD), and product intent out (PRD). Give every requirement-shaped entry a stable typed ID
> (`UX-Un`, `UX-Fn`, `UX-Sn`, `UX-In`, `UX-An`) so downstream documents can reference it. Omit a
> section only when it genuinely does not apply; do not pad one to fill it.

This document says how tracker18 looks, moves and behaves for the person using it. Every `PRD §`
reference below is to `products/tracker18/docs/PRD.md`, unless it sits inside a carried entry (next
section). Paths are written from the instance root.

**How to read the markers.** An entry marked *(confirmed: `products/tracker18/docs/trail/uxd/cycle-1.md`
§ 2.n)* states a call the PRD does not make. The CDO drafted it, and the owner confirmed it in the
answered round kept at that path. An entry marked *(stand-in answer, not the owner's: <path> § 2.n)*
states a call a stand-in answered in the owner's seat, in the round kept at that path. The owner has
not confirmed it. The Review Note named beside a marker says why this document reads as it does.

---

## 0. What tracker18 carries from tracker17's UXD

tracker18's PRD keeps tracker17's experience and changes only its look and motion (PRD § UX Notes,
"tracker17's experience stays, and only its look and motion change"). tracker17's experience is
defined at this tier by `products/tracker17/docs/UXD.md`, which is Settled at version 12. So
tracker18 takes each entry listed below as that document states it at version 12, reading
"tracker17" as "tracker18". A later change to tracker17's UXD reaches tracker18 only when this
document says so. *(confirmed: `products/tracker18/docs/trail/uxd/cycle-1.md` § 2.1; why, RN-1)*

**Four ways an entry is taken**, and the table says which applies to each:

- **Carried** — tracker17's text governs as written.
- **Carried with additions** — tracker17's text governs, and this document adds sentences under the
  same ID. Where the two meet, this document's sentences govern.
- **Restated** — this document's text replaces tracker17's.
- **Not carried** — the entry has no counterpart in tracker18, for the reason the table gives.

**How a carried entry reads.** Inside a carried entry:

- A `PRD §` reference names `products/tracker17/docs/PRD.md` at version 9. tracker18's PRD pins that
  version for its features and rules (PRD § Core Features, its opening paragraph) and for its
  experience (PRD § UX Notes, first item).
- A `UX-…` ID names the entry of the same ID in this document.
- A document name, such as `CONTENT.md` or the SRS, names tracker18's own, under
  `products/tracker18/docs/`.
- A Review Note or a trail path in a marker, such as "why, RN-25" or `trail/uxd/cycle-1.md` § 2.4,
  names tracker17's own, under `products/tracker17/docs/`. It records why tracker17 made the call.
- A citation of an entry in `system/experience/visual_restrictions.md` that this instance's fence
  does not hold binds nothing in tracker18 (RN-2). tracker18 is held to the fence as it stands here.
- A task list on a project's Tasks view or on All tasks reads as **the board** (§ 4). A "row" or
  "list row" reads as **a slab**. "Above the results" reads as above the board.

| Section | Carried | Carried with additions | Restated | Not carried |
|---|---|---|---|---|
| § 1 Design Read, § 2 Design Dials | — | — | both | — |
| § 3 Users & Contexts | — | — | UX-U1, UX-U2 | — |
| § 4 Information Architecture | — | — | the whole section | — |
| § 5 Key Flows | UX-F2, UX-F3, UX-F7, UX-F8, UX-F9, UX-F10 | UX-F4, UX-F5, UX-F6, UX-F11 | UX-F1 | — |
| § 6 Screen Inventory & States | UX-S8, UX-S10 | UX-S2 to UX-S7, UX-S9 | UX-S1 | — |
| § 7 Interaction Patterns | UX-I2 to UX-I5, UX-I7 | UX-I1, UX-I6, UX-I8, UX-I9 | — | — |
| § 8 Accessibility Requirements | UX-A1 to UX-A3, UX-A6 | UX-A4, UX-A5 | UX-A7 | "Reduced motion: n/a" (RN-3) |
| § 9 Design-System Direction | — | — | the whole section | — |
| § 10 Out of Scope, § 11 Traceability | — | — | both | — |
| UXD Review Notes | — | — | — | tracker17's notes stay tracker17's; carried entries cite them |

New entries this document adds: UX-F12, UX-F13, UX-S11, UX-S12, UX-I10 to UX-I15, and UX-A8 to UX-A13.

## 1. Design Read

Reading this as: **tracker17's task tracker as a working design showcase for developers**, with a
**cinematic, depth-first language, loud at the moments and calm while reading**, leaning toward
**the tracker18 design system: slabs on a tilted 3D stage, every change of state a move**.
*(confirmed: `products/tracker18/docs/trail/uxd/cycle-1.md` § 2.2; why, RN-4)*

Basis: tracker18 "shows what Claude design can do with a real product", and is "built on a design
system made for motion first, with depth, 3D and effects" (PRD § Purpose). Its features are
tracker17's, unchanged (PRD § Core Features). A reader should be able to put the two side by side
and see that only the surface changed (PRD § Why This). Its showcase "never costs a person the
product" (PRD § Goals). On this reading every decision below is weighed against two questions. Does
it carry depth, 3D, motion and effects as the design system describes them? And does it leave every
tracker17 action as fast, as readable and as reachable as it was?

## 2. Design Dials

| Dial | Value (1–10) | Reasoning (from the PRD) |
|---|---|---|
| VARIANCE (layout experimentation: symmetric ↔ asymmetric) | 6 *(confirmed: `products/tracker18/docs/trail/uxd/cycle-1.md` § 2.2; why, RN-4)* | PRD § Goals: "Depth, 3D, motion and effects carry the product". The task boards sit on a tilted 3D stage, with slabs at different depths, which no flat layout does. But the lanes are a regular row in workflow order, and the areas and pages are tracker17's (§ 4). PRD § UX Notes requires the effortless actions never to take longer, which rules out a layout the operator has to hunt through. |
| MOTION (animation depth: static ↔ cinematic) | 9 *(confirmed: `products/tracker18/docs/trail/uxd/cycle-1.md` § 2.2; why, RN-4)* | PRD § Purpose: a design system "made for motion first". Every change of state is a move, entrances come from depth, and finishing a task is celebrated (UX-I10). It stops short of 10 because the operator reads and types on still surfaces. Two full designs also exist with no long motion: paused (UX-I12) and reduced motion (UX-I13). |
| DENSITY (information per viewport: airy ↔ packed) | 4 *(confirmed: `products/tracker18/docs/trail/uxd/cycle-1.md` § 2.2; why, RN-4)* | Each task is a slab with thickness and room around it to lift toward the reader, which takes more space than tracker17's table row. A slab still carries every attribute tracker17's row carried, and none of them hides until a hover (UX-S4). PRD § UX Notes requires seeing which tasks are overdue to stay effortless. |
| TYPOGRAPHY (conventional ↔ characterful) | 7 *(confirmed: `products/tracker18/docs/trail/uxd/cycle-1.md` § 2.2; why, RN-4)* | PRD § Core Features makes the design system's three type families part of the product. That system sets a wide, heavy display family for titles and a plain body family for everything read at length. So headings carry character and reading text stays conventional. PRD § UX Notes, "The words stay plain", governs the wording, not the type. |

## 3. Users & Contexts

- **UX-U1** — **The operator.** One person, at a desktop browser on the machine tracker18 runs on,
  with a keyboard and a pointer. The browser is the current release of Chrome, Firefox or Safari,
  with Safari only on a Mac. Edge is not supported. *(confirmed: `products/tracker18/docs/trail/uxd/cycle-2.md`
  § 3.1; why, RN-15)* English only. They track a small team's work, and they are the
  only person who touches the interface. They use it in sittings, as tracker17's operator does.
  Their machine may be set to light or dark, and may ask for reduced motion. tracker18 reads both
  settings and changes neither. No assistive technology is named by the PRD; the bar the interface
  holds is § 8. *(→ PRD § Target Users, The operator; § UX Notes, "Where people use it", "Under
  reduced motion, every function still works"; § Core Features, "Two themes")*
- **UX-U2** — **The reader.** A developer curious about how kensaiapp builds apps, who now also wants
  to see what Claude design can do with a real product. Their experience starts in a terminal and the
  written setup instructions, then moves to the browser, where they act as the operator. They may run
  tracker17 beside it, in a second tab, to see that only the surface changed. What they judge is
  whether the design carries real features end to end, and whether the code stays simple to read.
  Until outside readers arrive, the owner stands in for this person (PRD § Target Users). *(→ PRD
  § Target Users, The reader; § Why This; § Key Use Cases 1 and 2; § Data & Privacy, side by side)*

**The team members are not users.** They appear only as names on the assignee list and on tasks,
and never see a screen (PRD § Target Users). No screen in this UXD is designed for them, and no
screen shows anything that reads as an account. The design system's sign-in screen has no
counterpart (PRD § UX Notes, "The design source and tracker17's rules").

## 4. Information Architecture

tracker18 has tracker17's areas, pages and addresses (`products/tracker17/docs/UXD.md` § 4, at
version 12). They are restated here because the surface changes how two of them are laid out.

Three top-level areas, reached from one header that sits on every page:

- **Projects** — the home page. The list of projects, and the way into each one.
  - **A project** has two views of its own, switched by a link pair under the project's name:
    - **Tasks** (the default view): the project's **board**, with its filter and sort controls, and
      the form that adds a task. The rename and delete controls sit below the board.
    - **Summary**: the project summary.
  - **A task** opens from any board into its own page.
- **All tasks** — one board across every project, with the same filter and sort controls. Each slab
  names its project. It has no summary, because a summary across projects is out of scope (PRD § Out
  of Scope).
- **People** — the operator's own name, and the assignee list.

**The board** is what tracker18 shows where tracker17 shows a task list. It is four **lanes** side by
side on the 3D stage, one per status, in workflow order: `todo`, `in-progress`, `done`, `cancelled`.
Each lane is headed by its status word and the count of tasks in it. Each task in a lane is a
**slab**: a card with thickness, carrying the task's attributes (UX-S4). The keyboard moves
through the board's slabs in the board's sort across all four lanes, not one lane at a time (UX-I6).
*(confirmed: `products/tracker18/docs/trail/uxd/cycle-1.md` § 2.3; why, RN-5)*

**Two display controls sit on every page**: the pause control (UX-F12) and the theme control
(UX-F13). They are in view when any page opens, and they come last in the page's own order, so they
come last in the keyboard order too (UX-I14).
*(confirmed: `products/tracker18/docs/trail/uxd/cycle-1.md` § 2.6; why, RN-6)*

**Every page has its own address**, and the browser's back, forward and reload buttons work on
every one. A board's filter and sort choices are part of its address (UX-I7). tracker18's address
is its own, never tracker17's, so both can be open at once (PRD § Data & Privacy).

**One page replaces all of them** when the saved data cannot be read (UX-S9). That page carries
neither display control (UX-F11).

*(→ PRD § Core Features; § Key Use Cases 3–5; § UX Notes, first item; § Data & Privacy)*

## 5. Key Flows

Carried as tracker17's UXD states them at version 12 (§ 0): UX-F2 create a first project, UX-F3 add a
task, UX-F7 comment on a task, UX-F8 set the operator's name and keep the assignee list, UX-F9 edit
or delete a task, and UX-F10 rename or delete a project. The flows below are restated, carried with
additions, or new.

### 5.1 UX-F1 — From a fresh copy to tracker18 in the browser *(restated)* *(→ PRD § Key Use Cases 1; § Scope (In); § Data & Privacy; § Success Metrics, Simple to set up)*

- Steps: the reader opens the setup instructions (UX-S1) → reads, first, what tracker18 is and why it
  exists → checks the stated prerequisites → runs the stated commands, no more than three, in order →
  the last command starts the tracker, and the console names the address to open (UX-S2) → the reader
  opens that address → the Projects page (UX-S3) shows its first-run state.
- Decision points: one, and it is optional. The instructions say how to run tracker17 beside
  tracker18, for a reader who wants to compare the two (PRD § Data & Privacy, "a reader can compare
  them side by side"). The main path does not depend on it.
- Data the UI needs at each step: the console needs tracker18's own address and the location of its
  saved data, both known at start.
- Failure/recovery: as tracker17's UX-F1. A tracker17 already running does not stop tracker18 from
  starting, because the two have their own addresses and their own saved data (PRD § Data &
  Privacy).

### 5.2 UX-F4 — Move a task to its next status *(carried with additions)* *(→ PRD § Key Use Cases 3; § UX Notes, "What must stay effortless", "Motion never holds the operator back", "The design source and tracker17's rules"; § Core Features, "A control that pauses motion")*

tracker17's UX-F4 governs: which moves are offered, the confirmation for `cancelled`, every refusal
and where it sits. This flow adds what the operator sees move.

- **The slab offers its moves.** Every move allowed from the task's status is a button on its slab,
  always shown, never only on hover or focus (UX-I1). A slab in `done` or `cancelled` offers none,
  and no slab offers "Reopen" (PRD § UX Notes).
- **The slab travels.** Once the move is saved, the slab flies from its old lane to its new one,
  rising toward the reader at mid-flight and settling at its new depth (UX-I10). The confirmation
  line and the task's new status word are on the page from its first frame. The two lanes' counts
  roll to their new values as the slab lands. A refused or failed move does not travel: the slab
  stays where it was.
- **Finishing is celebrated.** A move to `done` adds a short burst of particles from the pressed
  button, the slab pops and settles, and the word "Done." appears on it. The status word and the
  confirmation line say the same in words, and stay after the burst has gone (UX-I10).
- **A second press works mid-flight.** A press on a travelling slab acts on the task's saved status,
  which is already the new one. The slab heads for the lane that second move leads to (UX-I11).
- **Under a status filter.** The task's new lane is one the filter hides (UX-F5). The slab leaves
  the board with an exit move, a small drop and a fade, instead of travelling. The confirmation names
  the task and its new status, as tracker17's UX-F4 says.
- **While motion is paused**, the travel and the burst still play, because each ends within five
  seconds (UX-I12). **Under reduced motion**, the slab appears in its new lane with a short fade, and
  there is no flight, trail, pop or burst. The status word, the border colour and "Done." still
  appear (UX-I13).
- Data the UI needs: everything tracker17's UX-F4 lists, and which lane each task sits in before and
  after the move. A move's travel is drawn between two saved states, so no extra state is kept for
  it.

### 5.3 UX-F5 — Narrow and sort a board *(carried with additions)* *(→ PRD § Key Use Cases 4; § UX Notes, "What must stay effortless"; § Core Features, the pinned Filtering and Sorting rules)*

tracker17's UX-F5 governs the controls, the defaults and the refusals. This flow adds how the board
shows the result.

- **The filter narrows every lane.** A task shows only when it matches every field set. The match
  count above the board counts every lane, and each lane shows its own count.
- **The sort orders each lane.** The chosen field and direction order the slabs within each lane.
  The default is tracker17's: due date ascending, with no due date last. So the overdue tasks in
  `todo` and `in-progress` sit at the top of those lanes. *(confirmed:
  `products/tracker18/docs/trail/uxd/cycle-1.md` § 2.3; why, RN-5)*
- **The keyboard follows the sort, not the lanes.** Tab moves through the slabs in the board's sort
  across all four lanes. That is the same sequence of tasks, with the same controls on each, as
  tracker17's list sorted the same way. Assistive technology reads the slabs in the same order. So
  moving any task by keyboard takes no more presses than in tracker17. The lanes add no Tab stop of
  their own (UX-I6). *(confirmed: `products/tracker18/docs/trail/uxd/cycle-1.md` § 2.3; why, RN-5)*
- **A status filter keeps all four lanes.** The lanes it hides stay on the board, show no slabs, and
  say in words that the status filter hides them. The board's shape does not change when a filter is
  set, so a moved task always has a lane to head for.
- **A lane with no tasks** says so in words, for example that no task is in `done`. It is never a
  blank column.
- **A filter that matches nothing** shows the no-match state in place of the board, with Clear in
  view (UX-S4).
- Seeing what is overdue takes one action from any board, the overdue filter, as in tracker17. Every
  overdue slab also carries the word "Overdue" and the breathing border (UX-I15).

### 5.4 UX-F6 — Open a project's summary *(carried with additions)* *(→ PRD § Key Use Cases 4; § Core Features, the pinned Project summary rule, and "A control that pauses motion", "the turning count display")*

tracker17's UX-F6 governs which counts show, in what order, which are links and how "today" is
read. This flow adds how six of them are drawn. *(confirmed:
`products/tracker18/docs/trail/uxd/cycle-1.md` § 2.4; why, RN-7)*

- **Six counts stand as towers** on one plate: the four status counts, then the overdue count, then
  the due-today count directly after it. Each tower is a 3D block as tall as its count. A zero is a
  thin tile, never a missing tower.
- **Heights scale to the largest count on the plate.** The tower with the largest of the six counts
  fills the plate's height, and every other tower is drawn to the same scale. The number under each
  tower carries its value, so a height is never the only way to read it (UX-A4).
- **Only three towers take a state colour.** The `done`, `in-progress` and overdue towers take the
  design system's state colour for done, in progress and overdue. The `todo`, `cancelled` and
  due-today towers take no state colour and no accent, so no tower's colour claims a meaning it does
  not have. The due-today tower never takes the overdue colour. Which colour those three take is
  `DESIGN.md`'s to choose. The word under each tower says what it counts (UX-A4).
- **The number and the word sit under each tower, flat to the reader**, and are on screen from the
  first frame. The towers rise when the page opens, and the plate turns slowly so the depth reads.
  The turning plate is long motion, and the pause control stills it (UX-I12).
- **Links stay as tracker17 sets them.** The status towers and the overdue tower are links to the
  project's board filtered to exactly that value, and the whole column is the target. The due-today
  tower is not a link, as tracker17's due-today count is not.
- **The other counts are plain numbers**: the total, the counts per priority, the count with no due
  date, and each assignee's open-task count with "(unassigned)".
- The 3D plate is decoration, hidden from assistive technology. The numbers and words are the
  content (UX-A13).

### 5.5 UX-F11 — Saved data that cannot be read *(carried with additions)* *(→ PRD § UX Notes, first item; § Core Features, "A control that pauses motion", "Two themes")*

tracker17's UX-F11 governs. It adds one thing: the page that replaces every page (UX-S9) carries no
motion that runs past five seconds, and shows neither display control. *(confirmed:
`products/tracker18/docs/trail/uxd/cycle-1.md` § 2.5; why, RN-8)*

- The display choices are kept in the saved data (PRD § Data & Privacy). That data cannot be read,
  and tracker17's rule is never to overwrite it (tracker17's UX-F11). So a pick made here would have
  nowhere to be kept.
- UX-S9 shows the theme that follows the machine's light or dark setting, and honours the machine's
  reduced-motion setting.
- With no long motion on the page, it has nothing for a pause control to still.
- If `DESIGN.md` puts the drifting background on this page, its lights hold still there, as they do
  under reduced motion. *(confirmed: `products/tracker18/docs/trail/uxd/cycle-1.md` § 2.5; why,
  RN-8)*

### 5.6 UX-F12 — Pause motion, and turn it back on *(new)* *(→ PRD § Core Features, "A control that pauses motion"; § Data & Privacy, display choices; § UX Notes, "Motion never holds the operator back")*

- Steps: on any page, the pause control says in words that motion is playing → the operator presses
  it → every motion that runs past five seconds stills at once (UX-I12) → the control says in words
  that motion is paused → the operator moves to another page, or stops and starts the tracker → the
  page opens with motion already paused → pressing the control again turns motion back on.
- What stays while paused: each stilled thing keeps showing what it showed while it moved (UX-I12).
- Data the UI needs: the saved motion setting, playing or paused, before the page is drawn.
- Failure/recovery: a save that fails shows UX-I5's message. The setting and the motion stay as they
  were, because a result is shown only once it is saved (UX-I4).
- Under reduced motion the control is still shown and still works. The machine's setting already
  stills every long motion, so the control's setting takes effect when reduced motion is turned off.
  *(why, RN-9)*

### 5.7 UX-F13 — Pick a theme *(new)* *(→ PRD § Core Features, "Two themes"; § Data & Privacy, display choices)*

- Steps: on the first visit, the page shows Night when the machine is set to dark and Day when it is
  set to light, and the theme control says in words which theme is shown and that it follows the
  machine → if the machine's setting changes, the open page follows it → the operator picks Night or
  Day → every page shows the pick from then on, and the control says in words which theme is picked.
- Once picked, the pick holds over every later change of the machine's setting, across pages and
  restarts (PRD § Core Features, "Two themes"). The control offers Night and Day, and no choice that
  returns to following the machine (§ 10).
- The change of theme is a short fade of the whole page, never a flash (UX-A10).
- Data the UI needs: the saved theme pick, or none, before the page is drawn; and the machine's light
  or dark setting.
- Failure/recovery: a save that fails shows UX-I5's message, and the theme stays as it was (UX-I4).

Key Use Case 2, reading the code and following one feature to its code and tests, has no flow here,
as in tracker17 (§ 10).

## 6. Screen Inventory & States

"Loading" on every page is the same state, and UX-I8 owns it. Every page also carries the two display
controls (UX-S11), except UX-S9. UX-S12 is not a page of the tracker: it is the lines a test run
prints, so it carries neither. Each cell below says where tracker18 departs from or adds to
tracker17's row of the same ID (`products/tracker17/docs/UXD.md` § 6, at version 12).

| ID | Screen | Empty | Loading | Error | Success |
|---|---|---|---|---|---|
| UX-S1 | **Setup instructions** *(restated)* — the written document a reader arrives at. Its sections, in order: what tracker18 is and why it exists: tracker17's task tracker with a new surface, built to show what Claude design can do (PRD § Purpose) · prerequisites, including the one-time network connection setup needs and what the tests need for each browser they drive: Chrome, Firefox and headless WebKit (RN-17) · the commands that take a fresh copy to the tracker in the browser · what the start prints, and the address to open · where the saved data is kept, and that it also keeps the theme and the pause setting · starting the tracker again · setting the saved data aside to start fresh, which also resets the theme and the pause · running tracker17 beside it, at its own address, to compare the two. | n/a — a written document has no empty state. | n/a — a static document. | n/a in the document itself, as tracker17's UX-S1. | The reader can follow it top to bottom with no section skipped. The one optional section, running tracker17 beside it, is last and says it is optional. |
| UX-S2 | **Start command** *(carried with additions)* | As tracker17. | As tracker17. | As tracker17. A tracker17 that is already running is not an error, because tracker18's address and saved data are its own. | tracker18's own address, and its saved data's location. |
| UX-S3 | **Projects** (home) *(carried with additions)* | As tracker17: no projects, an invitation to a first one, and the create form in view. | UX-I8. The page's entrance ends at the first input (UX-I11). | As tracker17. | As tracker17. |
| UX-S4 | **Project — Tasks** *(carried with additions)* — the board (§ 4) in place of tracker17's list. Each slab carries what tracker17's row carries: the title as a link to the task, the status word, the priority word, the assignee or "unassigned", the labels, the due date with "Overdue" beside it when it applies, and every move allowed from the status. A slab's thickness shows its priority, and a closed slab sits lower and fainter, each beside its word (UX-A4). The keyboard and assistive technology take the slabs in the board's sort across all four lanes, as tracker17's list orders the same tasks, and the lanes add no Tab stop (UX-I6). A focused slab rises toward the reader and turns flat to them (UX-A8). | Two states, as tracker17. **No tasks yet:** in place of the board, the page says the project has no tasks and invites a first one, with the add-task form in view. **No match:** in place of the board, the page says the filter matched nothing, names the filter as the reason, and shows Clear. Within a board that has tasks, an **empty lane** says in words that it has none, or that the status filter hides it (UX-F5). | UX-I8. The board's entrance ends at the first input, and as a whole within five seconds (UX-I10, UX-I11). | As tracker17. A refusal that tracker17 places beside a row's status sits beside the slab's status word. A refusal that tracker17 places above the results sits above the board. A refused or failed move does not travel (UX-F4). | The board as filtered and sorted, with the match count and each lane's count. After a move, the slab travels (UX-F4). After any action, UX-I4's confirmation line. |
| UX-S5 | **Project — Summary** *(carried with additions)* — the counts UX-F6 lists, six of them as towers on one turning plate. Their heights scale to the largest of the six counts, and only the `done`, `in-progress` and overdue towers take a state colour (UX-F6). | As tracker17: every count shows 0, each tower as a thin tile, with the invitation to add a first task. | UX-I8. The towers rise when the page opens. Every number is on screen from the first frame. | As tracker17. | The counts, as of today's local date. |
| UX-S6 | **Task** *(carried with additions)* — tracker17's task page. The status shows as its mark and its word: an open ring for `todo`, a turning arc for `in-progress`, a closed ring with a check for `done`, a struck-through ring and word for `cancelled`. A focused text field carries a beam of light that turns round its border, and the text inside never moves. | As tracker17. | UX-I8. The turning arc on `in-progress` is a status mark, never a loading state (UX-I8). | As tracker17. A refusal under a field replaces the field's beam with a still border, and the reason is in words under the field. | As tracker17. A move to `done` from this page plays the burst and the word "Done." (UX-F4). |
| UX-S7 | **All tasks** *(carried with additions)* — UX-S4's board across every project, each slab naming its project as a link. No add-task form. | As tracker17. **No tasks anywhere** and **No match** each show in place of the board. | As UX-S4. | As UX-S4. | As UX-S4, across projects. |
| UX-S8 | **People** *(carried)* | As tracker17. | UX-I8. | As tracker17. | As tracker17. |
| UX-S9 | **Saved data can't be read** *(carried with additions)* — replaces every page. It carries no motion that runs past five seconds, and neither display control (UX-F11). Its theme follows the machine's light or dark setting. A drifting background, if `DESIGN.md` puts one here, holds still (UX-F11). | As tracker17. | UX-I8. | As tracker17: the page is itself the error state. | As tracker17. |
| UX-S10 | **Not found** *(carried)* | As tracker17. | UX-I8. | As tracker17. | As tracker17. |
| UX-S11 | **Display controls** *(new)* — the pause control and the theme control, together, on every page but UX-S9 (UX-I14). Each says in words what is in effect now: motion playing or paused; the theme shown, and whether it follows the machine or was picked. | n/a — there is always a motion setting and a theme in effect. | Both choices are in effect from the page's first frame. No long motion plays while paused, and no other theme shows before a picked one (UX-I14). | A save that fails shows UX-I5's message, and the choice stays as it was. | The new choice is in effect on the page, and the control says so in words. |
| UX-S12 | **The end-to-end run's lines** *(new)* — the lines the end-to-end test run prints to the person who runs it, most often the reader (UX-U2) checking the Works bar. It is a state, not a screen of the tracker (§ 10). It has three forms: a browser that cannot start · the run's own tracker that cannot start · the release line of each browser that started. It covers those lines only, never the words the container runtime, the browser, the test framework or the tracker print around them. What the tests need before the run is UX-S1's prerequisites. *(stand-in answer, not the owner's: `products/tracker18/docs/trail/uxd/cycle-3.md` § 2.1; why, RN-16)* | A browser that did not start gets no release line. Its failure line stands in its place. | n/a — these are lines a finished run or a failed start prints, not a view that loads. | Two forms, each naming what failed and the one step that clears it. **A browser that cannot start:** one line per browser, so a run where several fail prints one for each. **The run's own tracker that cannot start:** one line, met at the same moment as a browser's, before any test can run. | One release line per browser that started, naming the release the run drove, and never saying that release is current. A run on an image built before a vendor's newer release names the older release, which is how the reader learns to rebuild. WebKit's line names its build and the library that drove it, because headless WebKit stands in for the released Safari (PRD § Success Metrics). |

## 7. Interaction Patterns

Carried as tracker17's UXD states them at version 12 (§ 0): UX-I2 irreversible actions confirmed in
place, UX-I3 refusals, UX-I4 the one-line confirmation, UX-I5 failures that are not refusals, and
UX-I7 filter and sort choices in the address.

- **UX-I1** *(carried with additions)* — **The status workflow is shown, never typed.** tracker17's
  UX-I1 governs, with a slab in the place of a row. Every move button on a slab is shown at rest,
  never only on hover or focus. No slab and no move button offers "Reopen", which the design system
  shows and tracker17's workflow does not allow. *(→ PRD § UX Notes, "The design source and
  tracker17's rules", "What must stay effortless")*
- **UX-I6** *(carried with additions)* — **The keyboard model is the browser's own, and a board's
  reading order is its sort.** tracker17's UX-I6 governs: Tab moves through every control in reading
  order, and the tracker adds no keyboard shortcuts. On a board, that reading order is the board's
  sort across all four lanes, not one lane at a time. It is the same sequence of tasks tracker17's
  list has, with the same controls on each. The order assistive technology reads and the Tab order
  agree. The lanes add no Tab stop of their own. A focused slab rises toward the reader and turns flat
  to them (UX-A8), so a sighted keyboard user sees focus cross from one lane to another. At 400% zoom
  the lanes stack (UX-A7), and each focused slab is scrolled into view. How the page is built to keep
  this order is for `DESIGN.md` and the SDD. *(confirmed: `products/tracker18/docs/trail/uxd/cycle-1.md`
  § 2.3; why, RN-5)* *(→ PRD § UX Notes, first item, "every action usable from the keyboard"; § UX
  Notes, "What must stay effortless", "must never make one of them take longer")*
- **UX-I8** *(carried with additions)* — **A page appears whole, or not at all.** tracker17's UX-I8
  governs. A page's entrance moves content that is already all there, so it is not partial content.
  The turning arc on an `in-progress` status is that status's mark, not a loading indicator. tracker18
  shows no spinner, skeleton or placeholder while data loads. *(→ PRD § UX Notes, first item;
  § Goals, "It is simple to read")*
- **UX-I9** *(carried with additions)* — **Pages do not update themselves.** tracker17's UX-I9
  governs the data. Two things on an open page follow the machine without a reload: the theme, until
  the operator picks one (UX-F13), and the reduced-motion setting (UX-I13). Neither changes what the
  page says about the operator's work. *(→ PRD § Core Features, "Two themes"; § UX Notes, "Under
  reduced motion, every function still works")*
- **UX-I10** — **Every change of state is a move, laid over a state already shown in words.** These
  are the moves, each with the event that starts it:
  - a page or a group entering, from depth;
  - a slab travelling between lanes when its status changes (UX-F4);
  - a status mark redrawing into its new shape;
  - a count rolling to its new value;
  - a burst and the word "Done." when a task is finished (UX-F4), and only then;
  - a control or a slab lifting toward the reader when the pointer or keyboard focus arrives, and
    the stage turning toward the pointer;
  - a press shrinking the control slightly, and a ripple from where it was pressed.

  Each move is drawn between two states the page already shows in words (UX-A4). Every move the
  operator's action or a page open starts ends within five seconds, however many items take part.
  So a long board's entrance is never carried past five seconds by its stagger. *(why, RN-10)*
  *(→ PRD § Core Features, "The tracker18 design surface"; § Core Features, "A control that pauses
  motion", "Only moves that end within five seconds still play while paused"; § UX Notes, "Every
  state is also a word")*
- **UX-I11** — **Motion never makes the operator wait.** Every control on screen accepts input while
  any motion runs, travelling slabs included. A page's entrance ends at the operator's first input,
  which also does what it was meant to do. A press during a move acts on the saved state the page
  holds, and the slab heads for where that second move leads (UX-F4). The operator may wait for a
  save, and never for a motion. *(→ PRD § UX Notes, "Motion never holds the operator back";
  `system/experience/visual_restrictions.md`, `effects-never-block`)*
- **UX-I12** — **The pause stills every long motion, and keeps what it showed.** While motion is
  paused, every motion that would still be running five seconds after it started is still. That
  includes motion that starts when the operator points at something or moves focus to it. These are
  the long motions the surface has:
  - the ambient ground's drifting lights;
  - the stage swaying when no pointer is over it;
  - the summary's turning plate of towers;
  - the turning arc on an `in-progress` status;
  - the breathing border on an overdue slab (UX-I15);
  - the beam turning round a focused text field.

  Each stilled thing keeps showing what it showed. The arc stays an arc beside its word. The focused
  field keeps a still focus ring. The overdue border holds still in the overdue colour, with the word
  "Overdue". The stage holds its resting tilt, and the towers stand at full height. Moves that end
  within five seconds still play (UX-I10). The pause holds until the operator turns motion back on,
  across pages and restarts (UX-F12). Any long motion the surface gains later is paused the same
  way. *(→ PRD § Core Features, "A control that pauses motion"; `system/experience/visual_restrictions.md`,
  `motion-can-pause`)*
- **UX-I13** — **Reduced motion is a full design, not an off switch.** When the machine asks for
  reduced motion, nothing travels, enters, sways, bursts, tips or follows the pointer. A change of
  state is a short fade, and the slab appears in its new place. The depth stays, as a still scene:
  slabs keep their thickness and their depth, and the stage keeps its resting tilt. Every long motion
  is still as UX-I12 describes it. Every function works as it does with motion on. A browser that
  cannot draw one of the moves shows that change as reduced motion does. *(why, RN-11)* *(→ PRD § UX
  Notes, "Under reduced motion, every function still works"; § Success Metrics, the three-browser
  paragraph; `system/experience/visual_restrictions.md`, `reduced-motion-honoured`)*
- **UX-I14** — **The display controls are always there, and add nothing to the effortless paths.**
  The pause control and the theme control sit together on every page but UX-S9. They are in view
  when the page opens, and never cover content or a focused control. They come last in the keyboard
  order, after the page's own content. They get there by coming last in the page's own order, so the
  order assistive technology reads and the Tab order agree, and nothing overrides the Tab order.
  Wherever `DESIGN.md` puts them on screen, they are never fixed over content or a focused control,
  at any zoom, 400% included (UX-A7, UX-A8). So moving a task, seeing what is overdue and narrowing a
  board take no more presses or Tab steps than in tracker17. *(confirmed:
  `products/tracker18/docs/trail/uxd/cycle-1.md` § 2.6; why, RN-6)* *(→ PRD § Core Features, "A control that pauses motion", "A
  visible control"; § Core Features, "Two themes"; § UX Notes, "What must stay effortless", "must
  never make one of them take longer")*
- **UX-I15** — **An overdue slab breathes, and says "Overdue".** A task is overdue under tracker17's
  rule: its due date is before today and it is neither `done` nor `cancelled`. Its slab carries a
  border in the overdue colour that slowly brightens and dims, and the word "Overdue" beside its due
  date. The border starts on the day the task becomes overdue, and stops when the task is `done` or
  `cancelled`. A task with no due date never carries it. While paused or under reduced motion the
  border holds still, and the word stays. It is the one long motion in front of a board's content;
  every other one stays behind it. *(→ PRD § Core Features, "A control that pauses motion", the
  breathing-border sentences; § UX Notes, "What must stay effortless", "seeing which tasks are
  overdue")*

## 8. Accessibility Requirements

The bar is WCAG 2.2 at Level AA in full, on every screen, in both themes, with reduced motion off
and on. Its sources are PRD § UX Notes, "The screen holds up when enlarged"; § Success Metrics,
Shows the design; and `system/experience/visual_restrictions.md`, `wcag-2-2-aa`. WCAG is the Web Content Accessibility
Guidelines. Carried as tracker17's UXD states them at version 12 (§ 0): UX-A1 keyboard, UX-A2 focus
visible, UX-A3 errors in text, and UX-A6 the target-size floor.

- **UX-A4** *(carried with additions)* — Status, priority and the overdue state are each shown in
  text, never by colour alone (SC 1.4.1 Use of Color). Nor are they shown by depth, thickness, glow
  or motion alone. A slab's thickness stands beside its priority word. A closed slab's lower depth
  stands beside its status word. The breathing border stands beside "Overdue". "Done." and the burst
  stand beside the status word and the confirmation line. Each word stays after every effect has
  ended. *(→ PRD § UX Notes, "Every state is also a word"; `system/experience/visual_restrictions.md`
  and `system/experience/voice_restrictions.md`, `effect-not-sole-carrier`)*
- **UX-A5** *(carried with additions)* — tracker17's UX-A5 governs. Its status messages (SC 4.1.3)
  include the confirmation after a move, which is announced once the move is saved, whether or not
  the travel is still playing. Each display control has a name in text that contains its visible
  label, and says what is in effect now (SC 2.5.3 Label in Name, SC 4.1.2 Name, Role, Value). *(→ PRD
  § UX Notes, "The screen holds up when enlarged"; `system/experience/voice_restrictions.md`,
  `wcag-2-2-aa`)*
- **UX-A7** *(restated)* — At 400% zoom of a 1280-pixel-wide browser window, every page reads without
  scrolling in two directions (SC 1.4.10 Reflow). tracker18 has no data table, so no page is exempt.
  At that width the board's four lanes stack one above another, in workflow order. The stage may
  flatten its tilt there, so no text sits at an angle the reader cannot read. This is not a phone
  layout. *(why, RN-12)* *(→ PRD § UX Notes, "The screen holds up when enlarged";
  `system/experience/visual_restrictions.md`, `wcag-2-2-aa`)*
- **UX-A8** — A control with keyboard focus is never hidden behind a slab, the stage, a glass sheet,
  the display controls or any effect (SC 2.4.11 Focus Not Obscured (Minimum)). A focused slab rises toward the reader and turns flat to them. *(→ PRD § Risks, "3D and
  zoom pull against each other"; `system/experience/visual_restrictions.md`, `wcag-2-2-aa`,
  `effects-never-hide`)*
- **UX-A9** — Every motion that starts on its own, runs past five seconds and sits beside content can
  be paused by the pause control (SC 2.2.2 Pause, Stop, Hide; UX-I12). *(→ PRD § Core Features, "A
  control that pauses motion"; `system/experience/visual_restrictions.md`, `motion-can-pause`)*
- **UX-A10** — Nothing on screen flashes more than three times in any one second (SC 2.3.1 Three
  Flashes or Below Threshold). This holds for the burst, glow, sheen, ripple, the breathing border and
  a change of theme. *(→ PRD § Goals, "It holds the instance's limits"; `system/experience/visual_restrictions.md`,
  `flashing-under-threshold`)*
- **UX-A11** — When the machine asks for reduced motion, the screen follows UX-I13, and every control
  still does what it did before. *(→ PRD § UX Notes, "Under reduced motion, every function still
  works"; `system/experience/visual_restrictions.md`, `reduced-motion-honoured`)*
- **UX-A12** — Text drawn over an effect meets the contrast ratios against every colour the effect
  shows behind it, at every moment, in both themes (SC 1.4.3 Contrast (Minimum), SC 1.4.11 Non-text
  Contrast). This includes text on a glass sheet over the drifting lights, text on a closed slab drawn
  fainter, and text beside a glow. *(→ PRD § Risks, "Some colour pairs fail the contrast floor";
  `system/experience/visual_restrictions.md`, `contrast-over-effects`)*
- **UX-A13** — Every image or effect that only decorates carries an empty text alternative and is
  hidden from assistive technology: the stage's floor, the ambient ground, the burst, the towers'
  plate and the slabs' thickness. What it decorates is text on the page: the counts, the words and
  the task's attributes (SC 1.1.1 Non-text Content). *(→ PRD § UX Notes, "Every state is also a
  word"; `system/experience/voice_restrictions.md`, `wcag-2-2-aa`)*

## 9. Design-System Direction

- Direction: **the tracker18 design system, at `system/projects/tracker18/material/tracker18-design-system/`,
  taken as reference previews and built from its own tokens and copied previews.** It ships as plain
  HTML, CSS and a few lines of script per component, with no component library or packaged bundle,
  so there is no official package to name (PRD § Assumptions, "The design system is reference
  material"). It is the one system for the product, and none of tracker17's visual choices carries
  over (PRD § Core Features, "The tracker18 design surface"; § Out of Scope). Where it shows a move
  or a screen tracker17 does not have, tracker18 leaves it out. Where it disagrees with an instance
  limit, the limit holds (PRD § UX Notes).
- Constraints the design language must satisfy:
  - **Nothing is loaded from outside the machine.** The three type families ship with the product,
    with each font's notice and licence beside it, and so does every other asset (PRD § Core
    Features, "Its fonts ship with it"; § Out of Scope).
  - **Two complete themes, Night and Day.** Every colour has a value in each, and the browser's own
    controls and pop-ups render in the theme shown: the date picker, select lists and scrollbars.
    *(why, RN-13)*
  - **The contrast floor UX-A12 sets**, in both themes and over every effect. The PRD names four pairs
    that fail it: three accents as text on the slabs' edge colour, and the lead accent as text on the
    page in Day. No screen uses them that way (PRD § Risks).
  - **Every state reads without colour, depth or motion** (UX-A4).
  - **A visible focus indicator in both themes** (UX-A2), which stays visible while motion is paused
    and under reduced motion, and is never hidden (UX-A8).
  - **The target-size floor UX-A6 sets**, on every control a pointer presses.
  - **Every motion fits the grammar of UX-I10 to UX-I15**: it is skippable or never blocking
    (UX-I11), paused when long (UX-I12), replaced under reduced motion (UX-I13), and under the flash
    threshold (UX-A10).
  - **Text at rest is readable.** Text sits on slabs, glass or flat surfaces, never on the stage's
    floor. Text at rest is never tilted or blurred past readable, and the ambient ground never sits
    behind a form or a long list. *(why, RN-14)*
  - **Built for a desktop browser window**, in all three supported browsers. No phone layout is
    designed. Every page reflows at 400% zoom as UX-A7 states.
  - **The board carries every attribute on the slab, at rest** (UX-S4, UX-I1).
  - **The board's layout keeps its reading order.** However the lanes are laid out, the page's own
    order takes the slabs in the board's sort across all four lanes (UX-I6).
  - **The display controls are never fixed over content or a focused control**, at any zoom (UX-I14).
  - **Only the `done`, `in-progress` and overdue towers take a state colour** (UX-F6). The colour of
    the other three is `DESIGN.md`'s, and it is never a state colour or an accent.
- Design language: `products/tracker18/docs/DESIGN.md` (authored by `product-design` off this
  direction; may trail the SDD).

## 10. Out of Scope

This UXD is scoped against the project's finish line, `system/projects/tracker18/finish_line.md`.
Done is the owner passing the PRD's four bars, Works, Simple to set up, Simple to read and Shows the
design, on one run-through. The finish line places two things outside done, and this UXD designs
neither:

- **Publishing, and an outside reader.** No public landing page, no "about" page, and no link to a
  download location (`system/projects/tracker18/finish_line.md`, "What this finish line does not
  require").
- **Re-checking the bars on later releases.** No in-app release notes or version display serves it.

What the PRD places out of scope, and therefore has no screen, control or state here:

- **Every exclusion tracker17's UXD § 10 lists for its PRD's scope**, carried as it stands at version
  12: no sign-in or account, no live updates or notifications, no export, no threaded replies, one
  value per filter field and one sort field, no move between projects, no summary across projects, no
  command-line interface, no package or installer, no phone layout, and no sample data or tour (PRD
  § Out of Scope, "Any feature or rule tracker17 does not have").
- **"Reopen" on a finished task, and a sign-in screen**, both of which the design system shows (PRD
  § UX Notes, "The design source and tracker17's rules").
- **The design system's cover and hero.** The cover image and the hero use of the ambient ground
  serve a landing page, which tracker17 does not have. No page here is a hero (PRD § UX Notes, "The
  design source and tracker17's rules").
- **A choice that returns the theme to following the machine** once the operator has picked one
  (PRD § Core Features, "Two themes": "Once the operator picks, their pick holds").
- **Loading fonts or anything else from the network** (PRD § Out of Scope).
- **A phone or touch layout** (PRD § Out of Scope).
- **Edge.** No browser-specific behaviour, fallback or check is designed for it (PRD § Out of
  Scope, "Edge").

What this UXD itself does not design:

- **Key Use Case 2, reading the code and following one feature to its code and tests.** It happens in
  the code and the documents, not in the tracker's interface. The same holds for the tests
  themselves (PRD § Core Features, "Tested throughout"), which no screen shows. The lines the
  end-to-end run prints to the person who runs it are a state, UX-S12, and not a screen of the
  tracker, so this stays true.
- **Undo, app-specific keyboard shortcuts, and filter or sort choices remembered between sittings**,
  as tracker17's § 10 says.
- **Sound.** The PRD names depth, 3D, motion and effects, and no sound (PRD § Goals).

## 11. Traceability

Inside a carried entry, a `PRD §` reference names tracker17's PRD at version 9, which tracker18's PRD
pins (§ 0). Carried entries trace as tracker17's UXD § 11 traces them.

| UXD entry | PRD source |
|---|---|
| UX-U1 | § Target Users, The operator; § UX Notes, "Where people use it", "Under reduced motion, every function still works"; § Core Features, "Two themes" |
| UX-U2 | § Target Users, The reader; § Why This; § Key Use Cases 1, 2; § Data & Privacy |
| UX-F1 | § Key Use Cases 1; § Scope (In); § Data & Privacy; § Success Metrics, Simple to set up |
| UX-F2, UX-F3, UX-F7, UX-F8, UX-F9, UX-F10 | § UX Notes, first item; § Core Features, opening paragraph; tracker17's UXD § 11, the same IDs |
| UX-F4 | § Key Use Cases 3; § UX Notes, "What must stay effortless", "Motion never holds the operator back", "The design source and tracker17's rules"; § Core Features, "A control that pauses motion" |
| UX-F5 | § Key Use Cases 4; § UX Notes, "What must stay effortless"; § Core Features, opening paragraph |
| UX-F6 | § Key Use Cases 4; § Core Features, opening paragraph, and "A control that pauses motion" |
| UX-F11 | § UX Notes, first item; § Core Features, "A control that pauses motion", "Two themes"; § Data & Privacy |
| UX-F12 | § Core Features, "A control that pauses motion"; § Data & Privacy |
| UX-F13 | § Core Features, "Two themes"; § Data & Privacy |
| UX-S1 | § Purpose; § Scope (In); § Data & Privacy; § Success Metrics, the three-browser paragraph |
| UX-S2 | § Key Use Cases 1; § Data & Privacy |
| UX-S3, UX-S8, UX-S10 | § UX Notes, first item; tracker17's UXD § 11, the same IDs |
| UX-S4, UX-S7 | § Key Use Cases 3, 4; § UX Notes, "What must stay effortless", "Every state is also a word"; § Core Features, "The tracker18 design surface" |
| UX-S5 | § Key Use Cases 4; § Core Features, "A control that pauses motion" |
| UX-S6 | § Key Use Cases 3, 5; § Core Features, "A control that pauses motion" |
| UX-S9 | § UX Notes, first item; § Data & Privacy |
| UX-S11 | § Core Features, "A control that pauses motion", "Two themes" |
| UX-S12 | § Success Metrics, Works, and the three-browser paragraph; § Core Features, "Tested throughout" |
| UX-I1 | § UX Notes, "The design source and tracker17's rules", "What must stay effortless" |
| UX-I2 to UX-I5, UX-I7 | § UX Notes, first item; tracker17's UXD § 11, the same IDs |
| UX-I6 | § UX Notes, first item, "every action usable from the keyboard"; § UX Notes, "What must stay effortless"; tracker17's UXD § 11, the same ID |
| UX-I8 | § UX Notes, first item; § Goals, "It is simple to read" |
| UX-I9 | § Core Features, "Two themes"; § UX Notes, "Under reduced motion, every function still works" |
| UX-I10 | § Core Features, "The tracker18 design surface", "A control that pauses motion"; § UX Notes, "Every state is also a word" |
| UX-I11 | § UX Notes, "Motion never holds the operator back" |
| UX-I12 | § Core Features, "A control that pauses motion" |
| UX-I13 | § UX Notes, "Under reduced motion, every function still works"; § Success Metrics, the three-browser paragraph |
| UX-I14 | § Core Features, "A control that pauses motion", "Two themes"; § UX Notes, "What must stay effortless" |
| UX-I15 | § Core Features, "A control that pauses motion"; § UX Notes, "What must stay effortless" |
| UX-A1, UX-A2, UX-A3, UX-A6 | § UX Notes, first item and "The screen holds up when enlarged"; tracker17's UXD § 11, the same IDs |
| UX-A4 | § UX Notes, "Every state is also a word" |
| UX-A5 | § UX Notes, "The screen holds up when enlarged" |
| UX-A7 | § UX Notes, "The screen holds up when enlarged" |
| UX-A8 | § UX Notes, "The screen holds up when enlarged"; § Risks, "3D and zoom pull against each other" |
| UX-A9 | § Core Features, "A control that pauses motion" |
| UX-A10 | § Goals, "It holds the instance's limits" |
| UX-A11 | § UX Notes, "Under reduced motion, every function still works" |
| UX-A12 | § Risks, "Some colour pairs fail the contrast floor"; § Goals, "It holds the instance's limits" |
| UX-A13 | § UX Notes, "Every state is also a word" |

---

## UXD Review Notes

- **RN-1:** *(added)* tracker18 carries tracker17's UXD at version 12 by pinned reference, and does
  not copy it — *because* PRD § UX Notes keeps tracker17's experience and changes only its look and
  motion, and tracker17's UXD is where that experience is defined at this tier. A copy would be a
  second home for over a thousand lines of settled decisions, free to drift from the first. The PRD makes
  the same call for tracker17's PRD, and the owner confirmed it (`products/tracker18/docs/trail/prd/cycle-2.md`
  § 2.1). The PRD pins only tracker17's PRD, so carrying its UXD is this document's call, and the
  owner confirmed it (`products/tracker18/docs/trail/uxd/cycle-1.md` § 2.1). The pin is version 12. A
  later change to tracker17's UXD reaches tracker18 only when this document says so, as the PRD says
  of its own pin (PRD § Core Features, opening paragraph). *(re: § 0 and every carried entry; PRD
  source: § UX Notes, first item)*
- **RN-2:** *(added)* Two citations inside carried entries bind nothing here — *because* they name
  entries this instance's fence does not hold. tracker17's UX-I8 and its § 9 cite
  `no-placeholder-delivery`, and its RN-20 cites `role-visibility`, in
  `system/experience/visual_restrictions.md`. That file holds neither, and never has (checked
  2026-11-17, in the file and its git history). tracker17's UXD came into this instance in the
  KensaiApp 0.1.0 commit, so it was most likely written against another instance's fence. The
  carried entries stand on their PRD traces. *(re: § 0, UX-I8; PRD source: § UX Notes, first item)*
- **RN-3:** *(changed)* tracker17's "Reduced motion: n/a" is not carried — *because* tracker17
  animated nothing, and tracker18 is built on a motion-first system. UX-I13 and UX-A11 take its place.
  *(re: § 8, UX-I13, UX-A11; PRD source: § UX Notes, "Under reduced motion, every function still
  works")*
- **RN-4:** *(added)* The Design Read and the four dial values are a taste call the owner confirmed
  (`products/tracker18/docs/trail/uxd/cycle-1.md` § 2.2) — *because* the PRD sets their direction but
  not their level. It says the surface is motion-first, with depth, 3D and effects, and that the
  words stay plain. MOTION stops at 9 because reading and typing happen on still surfaces, which the
  design system's own rule "Loud at the moments, calm in between" also asks for
  (`system/projects/tracker18/material/tracker18-design-system/README.md`). *(re: § 1, § 2; PRD
  source: § Purpose, § Goals, § Core Features, § UX Notes)*
- **RN-5:** *(added)* A project's Tasks view and All tasks show a board of four status lanes, with the
  sort applied within each lane — *because* the PRD names "a task travelling to its new status"
  (PRD § Core Features, "A control that pauses motion"). A task can only travel to a status that has a
  place on screen. The design system's signature move is that travel between lanes. A single list
  sorted by due date gives a status change nowhere to go. A status filter keeps all four lanes, so a
  move always has a destination and the board's shape does not jump. The grouping is a presentation:
  the operator still picks one sort field, as tracker17 requires. The owner confirmed the board,
  because it changes how tracker17's list is laid out (`products/tracker18/docs/trail/uxd/cycle-1.md`
  § 2.3). The same answer sets the board's keyboard and reading order to the board's sort across all
  four lanes. Read one lane at a time, an `in-progress` task would sit behind every slab in the `todo`
  lane, and moving it by keyboard could take more presses than in tracker17. That would make an
  effortless action take longer, which PRD § UX Notes forbids, and it would break the SRS's count of
  inputs by keyboard (SRS FR-56). *(re: § 4, UX-F4, UX-F5, UX-S4, UX-S7, UX-I6; PRD source: § Core
  Features, "A control that pauses motion"; § UX Notes, first item, "What must stay effortless")*
- **RN-6:** *(added)* The display controls are in view when every page opens, and last in the
  keyboard order — *because* the three effortless actions must never take longer (PRD § UX Notes,
  "What must stay effortless"). Two controls placed before the page's
  content would add two Tab steps to each of those paths for a keyboard user. "A visible control"
  (PRD § Core Features) rules out hiding them. The owner confirmed this, and added how "last" is
  reached (`products/tracker18/docs/trail/uxd/cycle-1.md` § 2.6). The controls come last in the
  page's own order, so the reading order and the Tab order agree with no override, as WCAG 2.2's
  Focus Order criterion allows. They are never fixed over content or a focused control at any zoom,
  because at 400% a fixed group would cover what the operator is reading or has focused. Where they
  sit on screen is the design language's call within that. *(re: § 4, UX-I14, UX-S11; PRD source: § Core Features, "A control that pauses motion", "Two
  themes"; § UX Notes, "What must stay effortless")*
- **RN-7:** *(added)* Six summary counts stand as towers on one turning plate: the four statuses,
  overdue, and due today — *because* the PRD names "the turning count display" among the motion the
  pause control covers. The design system's towers take up to six counts on one plate. tracker17 puts
  due today directly after overdue, so the two stand together. One plate keeps one long motion in the
  foreground. The owner confirmed the six, and added their colour and their height
  (`products/tracker18/docs/trail/uxd/cycle-1.md` § 2.4). The design system has state colours only
  for done, in progress and overdue, and its accents never mean a state. So the `todo`, `cancelled`
  and due-today towers take neither, and due today never takes the overdue colour, because a task
  due today is not overdue. Heights scale to the largest of the six counts, so a plate with 400 done
  tasks and 1 overdue task still draws both. *(re: UX-F6, UX-S5, § 9; PRD source: § Core Features, "A
  control that pauses motion"; § UX Notes, "Every state is also a word")*
- **RN-8:** *(added)* The unreadable-data page carries no long motion and no display controls —
  *because* the display choices are kept in the saved data. tracker17's rule is never to write to
  saved data it could not read. A pick made on that page could not be kept. With no long motion there,
  the instance's pause limit asks for nothing. The owner confirmed this
  (`products/tracker18/docs/trail/uxd/cycle-1.md` § 2.5), and the SRS states the same exception
  (SRS RN-7). The same answer holds a drifting background still on this page, if `DESIGN.md` puts
  one there. The design system suggests it for sparse screens, and its lights drift for far longer
  than five seconds, so moving lights would bring back the long motion this page does not have. *(re:
  UX-F11, UX-S9; PRD source: § UX Notes, first item; § Data &
  Privacy)*
- **RN-9:** *(added)* The pause control stays shown and working under reduced motion — *because* the
  operator's saved setting must still be readable and changeable on every page. A control that
  vanished would make the setting look lost. *(re: UX-F12; PRD source: § Core Features, "A control
  that pauses motion")*
- **RN-10:** *(added)* Every move the operator or a page open starts ends within five seconds,
  however many items take part — *because* the PRD lets only moves that end within five seconds play
  while paused. A staggered entrance of a long board would otherwise run past five seconds and fall
  under the pause, which no one asked for. *(re: UX-I10; PRD source: § Core Features, "A control
  that pauses motion")*
- **RN-11:** *(added)* A browser that cannot draw a move shows it as reduced motion does —
  *because* the automated checks run in Chrome, Firefox and headless WebKit, and none runs in the
  released Safari (PRD § Success Metrics, the three-browser paragraph; § Out of Scope, "Automated
  checks in the released Safari"). Safari stays a supported browser on a Mac, and the owner's own
  pass/fail calls may be made in it. So a move the released Safari cannot draw is one no automated
  check would catch, and reduced motion is already a full design in which every function works.
  *(re: UX-I13; PRD source: § Success Metrics, the three-browser paragraph; § Out of Scope, "Automated
  checks in the released Safari"; § UX Notes, "Under reduced motion, every function still works")*
- **RN-12:** *(changed)* tracker17's UX-A7 exempted the task tables from reflow, and tracker18 exempts
  nothing — *because* the board is not a data table. Its lanes can stack at a narrow width without
  losing their meaning, so the exemption the criterion gives data tables does not reach it. The PRD
  names the pull between 3D and zoom as a risk. *(re: UX-A7; PRD source: § UX Notes, "The screen holds
  up when enlarged"; § Risks, "3D and zoom pull against each other")*
- **RN-13:** *(added)* The browser's own controls render in the theme shown — *because* a date
  picker drawn in the other theme breaks the theme the operator chose. tracker17's § 9 held the same constraint for its one mode. *(re: § 9; PRD
  source: § Core Features, "Two themes")*
- **RN-14:** *(added)* Text at rest is readable, and the ambient ground never sits behind a form
  or a long list — *because* the limit `effects-never-hide` asks that all text be readable once a
  transition ends. The design system's own rules say the
  same: text never rests beyond its resting tilt, and the ambient ground is for sparse screens. *(re:
  § 9; PRD source: § Goals, "It holds the instance's limits")*
- **RN-15:** The supported browsers are the current release of Chrome, Firefox and, on a Mac,
  Safari, and Edge is not supported — *because* the owner chose to drop Edge if it could not be set up
  for the automated checks without trouble on an Apple-silicon Mac, and it could not
  (`products/tracker18/docs/trail/uxd/cycle-2.md` § 3.1; verified:
  `products/tracker18/docs/adr/0008-drive-chrome-and-firefox-from-published-images-and-safari-on-the-mac-and-drop-edge.md`).
  The PRD makes the same change at version 4. Nothing in the experience depended on Edge, so no flow,
  screen or pattern changes beyond the list itself. *(re: UX-U1, UX-I13, § 9, § 10, RN-11; PRD source:
  § UX Notes, "Where people use it"; § Success Metrics, the three-browser paragraph; § Out of Scope,
  "Edge")*
- **RN-16:** *(added)* The lines the end-to-end run prints to the person who runs it are a state,
  UX-S12, with three forms: a browser that cannot start, the run's own tracker that cannot start, and
  the release line of each browser that started — *because* the Works bar has the owner run the full
  automated suite and read whether it passed in each browser (PRD § Success Metrics, Works, and the
  three-browser paragraph), and these lines are how they read it. They are words the product says to
  a person at a moment when they are stuck and have one step to take, which is a failure state with
  recovery. So each failure line names what failed and the one step that clears it. The release line
  says what the run drove and never that it is current, because a run on an older image names the
  older release, and that is how the reader learns to rebuild. WebKit's line names its build and the
  library that drove it, because headless WebKit stands in for the released Safari (PRD § Success
  Metrics). The state traces to the Works bar and to § Core Features, "Tested throughout", not to
  Key Use Case 1 or UX-F1, which end at the tracker open in the browser and do not run the suite. It
  is a state and not a screen, so § 10's line that no screen shows the tests stays true. It covers
  those lines only, not the words the container runtime, the browser, the test framework or the
  tracker print around them. A stand-in answered this in the owner's seat, and the owner has not
  confirmed it (`products/tracker18/docs/trail/uxd/cycle-3.md` § 2.1). *(re: UX-S12, § 10, § 11; PRD
  source: § Success Metrics, Works, and the three-browser paragraph; § Core Features, "Tested
  throughout")*
- **RN-17:** UX-S1's prerequisites say what the tests need for each browser they drive, and those
  are Chrome, Firefox and headless WebKit — *because* PRD version 5 runs the automated checks in
  headless WebKit in place of the released Safari (PRD § Success Metrics, the three-browser paragraph;
  § Out of Scope, "Automated checks in the released Safari"). The supported browsers do not change
  (UX-U1, RN-15), so no flow, screen or pattern beyond UX-S1's prerequisites and RN-11's reason
  changes. *(re: UX-S1, RN-11; PRD source: § Success Metrics, the three-browser paragraph; § Out of
  Scope, "Automated checks in the released Safari")*

---

## Open Questions

- [OPEN: Whether a board of up to 1,000 slabs on the 3D stage can enter, lift and travel within the
  carried bar that every action shows its result within one second. The SDD settles how; this UXD
  holds that the whole result is one page, with no pagination, as tracker17's does.]
- [OPEN: The words on the move buttons. UX-I1 has each button name the status it moves to. The design
  system's voice says "Start" and "Done", and calls itself "a little playful", while PRD § UX Notes
  says the words stay plain. `CONTENT.md` settles the words within UX-I1, with the PRD governing.]
