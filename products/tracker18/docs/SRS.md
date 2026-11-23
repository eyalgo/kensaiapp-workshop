# SRS — tracker18

**Status:** Settled
**Owner:** CTO
**Version:** 5 — the answer in `products/tracker18/docs/trail/srs/cycle-4.md` § 3.1 folded in, the owner's ruling of 2026-11-23 as the PM recorded it, with PRD v5: the end-to-end layer runs in the released Chrome and Firefox and in headless WebKit, Safari's engine run with no window, in place of the released Safari. It runs all three on whatever machine the suite runs on, and names the WebKit build it drove (NFR-11, RN-23). NFR-16, § 8's first rule, FR-44, § 5.3, AC-2, the note on requirements with no criterion, RN-11 to RN-13 and RN-22 follow. Safari stays a supported browser (NFR-13), and owner calls and inspections may still be made in it. At 4: the owner's answer folded in (`products/tracker18/docs/trail/srs/cycle-3.md` § 3.1): the supported browsers are Chrome, Firefox and, on a Mac, Safari, on the owner's ruling of 2026-11-20 (`products/tracker18/docs/trail/architecture/cycle-12.md` § 3.1) and the measurement ADR-0008 records, and Edge is dropped (NFR-13). NFR-11, § 8's three rules, AC-2, AC-32 and RN-11 count the browsers NFR-13 names rather than four. Nobody installs a browser on the machine for the end-to-end layer, and C-8 does not fix the browsers or their drivers (§ 5.3). The setup instructions say how to bring the browsers up to their current release (FR-44). The first Open Question is removed, and RN-22 records the narrowing. At 3: the owner's answer folded in (`products/tracker18/docs/trail/srs/cycle-2.md` § 2.1): the page shown when the saved data cannot be read carries neither the pause control nor the theme control and no motion that runs past five seconds, reads and applies no saved display choice, and follows the machine's light or dark and reduced-motion settings (FR-48, FR-52, FR-57, FR-59, FR-63, NFR-15, § 5.1, AC-25, RN-7); AC-7 checks it on every kind of break. At 2: the owner's nine answers folded in (`products/tracker18/docs/trail/srs/cycle-1.md`): the cross-reference rule in § 3.1 stops at IDs and section numbers; a page opens with the saved display choices already in effect, and another browser's open page sees a change on its next load (FR-63, FR-64, AC-35); a machine with no light or dark setting shows Day (FR-58); characters the shipped fonts do not carry may fall back (FR-62); a hand-made limit check whose result depends on how the browser draws the page runs in all four browsers (§ 8, AC-32); the end-to-end run names each browser's release (NFR-11); inputs are counted by pointer and by keyboard (FR-56). At 1: first authoring, from PRD v3. It carries tracker17's requirements by pinned reference and adds the requirements of tracker18's new surface: the design surface, the pause control, the breathing border, reduced motion, the two themes and the shipped fonts.
**Inputs read:** PRD Settled (v5; no companion) · PRD trail cycle 5 and self-answer report 4 (answered rounds, no Status line) · SRS trail cycle 1 (§§ 2.5 to 2.7), cycle 3's opening, cycle 4 and self-answer report 4 (answered rounds, no Status line; cycle 4 holds the owner's ruling this revision folds) · finish line no Status line (`finish_line_template.md` carries none) · UXD Settled (version 3; a sibling, read for collisions, not a source) · SDD Settled (version 7; downstream, its status line only, not a source) · tracker18 doctrine no Status line (stamped, unfilled)

> The SRS is the technical source of truth: the system-level **what**, derived from the PRD and
> read cold by the Principal PM (Delivery Plan / FDR) and the Principal Architect (ADR / NFDR).
> It is updated in place with versioning (bump the line above on each material change); every
> delta in a revision traces to an owner answer/directive or a change in the upstream PRD, and
> the Version line names what changed and why.
> Every requirement traces back to a PRD feature or goal — no requirement without a source. Keep the
> **how** — architecture, component design, delivery sequencing — out; that belongs downstream
> (the SDD you write, with the CPO's and the CDO's calls folded in, the ADRs/NFDR the Principal Architect owns, the Delivery
> Plan). Give every item a stable typed ID (`FR-n`, `NFR-n`, `DR-n`, `C-n`, `AC-n`) so downstream
> documents can reference it. Omit a section only when it genuinely does not apply; do not pad
> one to fill it.

This document says what the tracker18 system must do and hold, so the design, the plan and the
tests can be written against it. Paths in it are written from the instance root. SRS means Software
Requirements Specification, and PRD means Product Requirements Document: tracker18's is
`products/tracker18/docs/PRD.md`, and every requirement here traces to it.

**How this document is built.** tracker18 has exactly tracker17's features and rules (PRD § Core
Features). tracker17's SRS, `products/tracker17/docs/SRS.md` at its version 8, already states them
as requirements. So this document carries those requirements by reference, under the same IDs, and
does not copy them (§ 3.1). It writes out in full only what tracker18 changes or adds. A reader can
put the two documents side by side and see that the same ID means the same requirement.

**How to read the markers.** A requirement marked *(confirmed: `products/tracker18/docs/trail/srs/cycle-1.md`
§ 2.n)* is a call the PRD does not make. The CTO drafted it, and the owner confirmed it in that item of
that file, sometimes with an addition the requirement now carries. A requirement marked *(changed by
the owner's answer: … § n.n)* is one whose drafted or settled meaning the owner's answer changed. The
reasoning behind each answer is in the self-answer report of the same number, under the same item:
`products/tracker18/docs/trail/srs/self_answer-1.md` for `cycle-1.md`,
`products/tracker18/docs/trail/srs/self_answer-2.md` for `cycle-2.md`, and
`products/tracker18/docs/trail/srs/self_answer-3.md` for `cycle-3.md`. `cycle-4.md` carries the
owner's ruling and its reasons in the item itself. Its answer slot was written by the PM, quoting the
owner, so a marker citing it says *as the PM recorded it*.

---

## 1. Purpose

tracker18 is tracker17's single-operator task tracker, rebuilt on the tracker18 design system. It
runs on the operator's own machine and is used in a desktop browser (PRD § Blurb). The system must
keep every feature and rule tracker17 has, unchanged, and keep everything on the machine with no
outside service. Its surface must carry depth, 3D, motion and effects as the design system
describes them. It must also hold the instance's accessibility and motion limits for every person,
including people who ask for less motion (PRD § Goals). The product intent it serves is to show what
Claude design can do with a whole working product. A reader must be able to compare it with
tracker17 and see that only the surface changed (PRD § Purpose, § Why This).

## 2. Scope

**What this SRS covers.** Every tracker17 feature and rule as tracker18 keeps it, and the five
surface items PRD § Core Features adds: the design surface, the pause control, the two themes, the
shipped fonts, and the three test layers. It also covers the written setup instructions, persistence,
running beside tracker17, and the failure states (PRD § Scope (In), § UX Notes, § Data & Privacy).

**What the system deliberately does not do** (PRD § Out of Scope):

- any feature or rule tracker17 does not have, which includes hosting and use over a network, login
  or accounts, real-time collaboration and notifications, export, a command-line interface, and a
  package, an installer or a hosted demo
- every list and task feature tracker17's own SRS § 2 leaves out, such as threaded comment replies
  and filters with more than one value per field
- a redesign of the product itself: tracker17's product definition stays as it is
- loading fonts, or anything else, from the network
- tracker17's visual choices
- a phone or touch layout
- a move or a screen the design system shows that tracker17 does not have, such as "Reopen" on a
  finished task or a sign-in screen (PRD § UX Notes)

The full ambition, a tracker a team shares over a network with the showcase surface on every screen
size, is outside this version (PRD § Goals).

**The terminus this SRS is scoped against** is the project's finish line,
`system/projects/tracker18/finish_line.md`. Done is reached when the owner passes the PRD's four bars,
**Works**, **Simple to set up**, **Simple to read** and **Shows the design**, on one run-through. The
finish line places two things outside done, and this SRS specifies neither:

- **Publishing tracker18, or a trial by an outside reader.** No requirement here serves a public
  release, a download location or an outside reader's environment.
- **Re-checking the four bars "again on every later release"** (PRD § Success Metrics). The finish
  line calls that upkeep after done. The acceptance criteria in § 8 can be run again, and no
  requirement here schedules or automates the re-check.

## 3. Functional Requirements

### 3.1 What tracker18 carries from tracker17's SRS

tracker18 meets each requirement listed below as `products/tracker17/docs/SRS.md` states it at its
version 8, reading "tracker17" as "tracker18" throughout. Inside a carried requirement, a
cross-reference to a requirement, data, constraint or acceptance ID, such as "C-8", or to a section
number, such as "§ 5.3", names the item of the same ID or section in this document, and only those
references do. A review note or a trail path inside a carried requirement's markers, such as "why,
RN-24" or `trail/srs/cycle-2.md` § 2.1, names tracker17's own, under `products/tracker17/docs/`, and
the reading of "tracker17" as "tracker18" does not reach it. Where this document restates an item
under the same ID, this document's text governs.
*(traces to: PRD § Core Features, "tracker18 has exactly tracker17's features and rules"; § Goals,
"It works the same as tracker17"; § UX Notes, "tracker17's experience stays")*
*(confirmed: `products/tracker18/docs/trail/srs/cycle-1.md` § 2.1)*

| Kind | Carried as tracker17's SRS v8 states them | Restated in this document | Not carried |
|---|---|---|---|
| Functional | FR-1 to FR-40 | none | FR-41 (RN-2) |
| Non-functional | NFR-1 to NFR-5, NFR-7, NFR-8, NFR-10, NFR-12, NFR-14 | NFR-6, NFR-9, NFR-11, NFR-13 | none |
| Data | DR-1 to DR-6 | none | none |
| Constraints | C-1 to C-4, C-6 to C-8 | C-5 | none |
| Acceptance | AC-3, AC-4, AC-6, AC-8 to AC-10, AC-12 to AC-16, AC-18 to AC-20 | AC-1, AC-2, AC-5, AC-7, AC-11, AC-17 | AC-21 (RN-2) |

The carried functional requirements cover starting and setting up the tracker (FR-1 to FR-4), saved
data (FR-5 to FR-9), projects, tasks and the status workflow (FR-10 to FR-19), assignees, labels,
due dates and overdue (FR-20 to FR-26), the operator's name and comments (FR-27 to FR-30), task
lists, the project summary and refusals (FR-31 to FR-39), and the length of typed text (FR-40).

### 3.2 Running beside tracker17

- **FR-42:** tracker18 opens at a local address of its own, never tracker17's, which is
  `http://127.0.0.1:8017`. Starting tracker18 while tracker17 runs succeeds. Starting tracker17 while
  tracker18 runs succeeds. *(traces to: PRD § Data & Privacy, "tracker18 opens at a browser address of
  its own, never tracker17's")*
- **FR-43:** tracker18's saved data is its own. Its location differs from tracker17's, and tracker18
  never reads, writes or deletes tracker17's saved data. Because the locations differ, the
  one-running-tracker check in NFR-3 never makes one tracker refuse to start because the other is
  running. *(traces to: PRD § Data & Privacy, "tracker18's saved data is its own")*

### 3.3 Setup instructions

- **FR-44:** Beyond what FR-4 lists, the written setup instructions state:
  - that the display choices DR-7 describes are kept in the saved data, so setting the saved data
    aside also resets them
  - that the end-to-end tests run in Chrome, Firefox and headless WebKit (NFR-11), what each needs on
    the machine, and how to bring Chrome and Firefox up to their current release before a run
  - that the full automated suite, once set up, runs with the machine's network turned off

  *(traces to: PRD § Scope (In), "say where the saved data is kept and how to set it aside"; § Data &
  Privacy, Deletion; § Success Metrics, Works)* *(the display-choice line confirmed:
  `products/tracker18/docs/trail/srs/cycle-1.md` § 2.2)* *(changed by the owner's answer:
  `products/tracker18/docs/trail/srs/cycle-3.md` § 3.1, which adds bringing the browsers current;
  why, RN-22)* *(changed by the answer in `products/tracker18/docs/trail/srs/cycle-4.md` § 3.1, the
  owner's ruling as the PM recorded it, which puts headless WebKit in place of the Safari leg; why,
  RN-23)*

### 3.4 The design surface

- **FR-45:** Every screen is built on the tracker18 design system at
  `system/projects/tracker18/material/tracker18-design-system/`. Its colours, type, spacing, radius,
  shadow, glow, depth and motion come from that design system's tokens. None of tracker17's visual
  choices carries over. *(traces to: PRD § Core Features, "The tracker18 design surface"; § Out of
  Scope, "tracker17's visual choices")*
- **FR-46:** Where the design system shows a move, a control or a screen that tracker17's rules do
  not have, tracker18 leaves it out. A task in `done` or `cancelled` offers no "Reopen", and no move
  label offers one. tracker18 has no sign-in screen. *(traces to: PRD § UX Notes, "The design source
  and tracker17's rules")*
- **FR-47:** Every state the surface shows is also a word. Each task shown carries its status word.
  An overdue task carries the word "Overdue". No status, overdue state or finished state is shown by
  colour, depth or motion alone. Each word stays on screen after every effect has ended. *(traces to:
  PRD § UX Notes, "Every state is also a word")*

### 3.5 Motion and the pause control

- **FR-48:** Every page but the one shown when the saved data cannot be read carries a visible
  control that pauses motion. The control works from the keyboard, and it says in words whether
  motion is playing or paused. The page shown when the saved data cannot be read carries no motion
  that runs past five seconds, and no pause control (FR-63). *(traces to: PRD § Core Features, "A
  control that pauses motion": "A visible control pauses all of it")* *(changed by the owner's
  answer: `products/tracker18/docs/trail/srs/cycle-2.md` § 2.1, which excepts that page)*
- **FR-49:** While motion is paused, every motion that keeps running for more than five seconds is
  still, whatever started it. A motion counts when, left with no further input from the operator, it
  is still moving five seconds after it started. That includes motion that starts when the operator
  points at something or moves focus to it. It includes each motion PRD § Core Features names under
  "A control that pauses motion", and any other motion of that kind the surface has. *(traces to: PRD
  § Core Features, "A control that pauses motion")*
- **FR-50:** While motion is paused, a move that ends within five seconds still plays, such as a task
  travelling to its new status. *(traces to: PRD § Core Features, "A control that pauses motion":
  "Only moves that end within five seconds still play while paused")*
- **FR-51:** While motion is paused, each stilled thing still shows what it showed while it moved.
  A focused text field still shows that it has focus. An in-progress status still shows its mark and
  its word. *(traces to: PRD § UX Notes, "Every state is also a word"; § UX Notes, "The screen holds
  up when enlarged", which binds WCAG 2.2 Level AA and so its focus-visible criterion)*
- **FR-52:** The pause holds until the operator turns motion back on. It holds on every page but the
  one shown when the saved data cannot be read, across page loads, and after the tracker is stopped
  and started again. That page applies no saved pause (FR-63). *(traces to: PRD § Core Features, "The
  pause stays in effect until the operator turns motion back on, including after the tracker is
  stopped and started again")* *(where it is kept confirmed:
  `products/tracker18/docs/trail/srs/cycle-1.md` § 2.2)* *(changed by the owner's answer:
  `products/tracker18/docs/trail/srs/cycle-2.md` § 2.1, which excepts that page)*

### 3.6 The breathing border on overdue tasks

- **FR-53:** A task that is overdue under FR-25 carries the breathing border on its card. No task
  that is not overdue carries it. So the border starts on the day the task becomes overdue, with
  "today" as FR-25 defines it. It stops when the task is `done` or `cancelled`, even if its due date
  has passed, and a task with no due date never carries it. While motion is paused, or when the
  machine asks for reduced motion, the border holds still in the design system's overdue colour,
  `alarm`, and the word "Overdue" stays on the card. *(traces to: PRD § Core Features, "A control that
  pauses motion", the breathing-border sentences)*

### 3.7 Reduced motion

- **FR-54:** When the machine asks for reduced motion, nothing on screen travels, enters, sways,
  bursts or follows the pointer, and nothing moves except by a fade. A change of state is shown as an
  opacity fade no longer than the design system's `dur-fast` token. The depth stays, as a still
  scene. Every function works as it does with motion on. *(traces to: PRD § UX Notes, "Under reduced
  motion, every function still works")*

### 3.8 Motion never holds the operator back

- **FR-55:** Every control on screen accepts input while any motion runs. A second action during a
  move works, including a second status move while a task is still travelling. Motion that plays when
  a screen opens ends at the operator's first input. The operator may wait for the work itself, such
  as a save, and never for a motion. *(traces to: PRD § UX Notes, "Motion never holds the operator
  back")*
- **FR-56:** Three actions take no more operator inputs in tracker18 than in tracker17: moving a task
  to its next status, seeing which tasks are overdue, and narrowing a list. The inputs are counted
  from the page open, once by pointer and once by keyboard alone, and tracker18 takes no more than
  tracker17 on either path. So no control tracker18 adds, the pause control and the theme control
  included, adds an input to either path for any of the three actions. The result of each can be read
  within NFR-1's bar, whether or not a motion it started is still running. *(traces to: PRD § UX
  Notes, "What must stay effortless": "must never make one of them take longer")* *(confirmed:
  `products/tracker18/docs/trail/srs/cycle-1.md` § 2.9)*

### 3.9 Two themes

- **FR-57:** tracker18 offers the design system's two themes, Night and Day, on every page but the
  one shown when the saved data cannot be read. That page shows the theme the machine's light or dark
  setting gives (FR-63). *(traces to: PRD § Core Features, "Two themes")* *(changed by the owner's
  answer: `products/tracker18/docs/trail/srs/cycle-2.md` § 2.1, which excepts that page)*
- **FR-58:** Until the operator picks a theme, the tracker shows Day when the machine's setting is
  light, and Night when it is dark. A browser reports a machine with no light or dark setting as
  light, so that machine shows Day. An open page follows a change of that setting without being
  reloaded. *(traces to: PRD § Core Features, "Two themes": "Until the operator picks one, it follows
  the machine's light or dark setting, including when that setting changes")* *(changed by the
  owner's answer: `products/tracker18/docs/trail/srs/cycle-1.md` § 2.3, which drops the drafted
  no-preference case)*
- **FR-59:** The operator picks Night or Day with a control that works from the keyboard, on every
  page but the one shown when the saved data cannot be read. Once they pick, the pick holds over every
  later change of the machine's setting, across page loads, and after the tracker is stopped and
  started again, on every page but that one. That page carries no theme control and applies no saved
  pick (FR-63). The tracker offers no way back to following the machine's setting, except setting the
  saved data aside. *(traces to: PRD § Core Features, "Two themes": "Once the operator picks, their
  pick holds … and the tracker keeps it")* *(confirmed: `products/tracker18/docs/trail/srs/cycle-1.md`
  § 2.2, where the pick is kept; § 2.3, no way back)* *(changed by the owner's answer:
  `products/tracker18/docs/trail/srs/cycle-2.md` § 2.1, which excepts that page)*

### 3.10 The fonts ship with the product

- **FR-60:** The design system's three type families, Unbounded, Manrope and JetBrains Mono, are files
  inside every copy of tracker18. Setup fetches none of them. Every page loads them only from the
  tracker itself. *(traces to: PRD § Core Features, "Its fonts ship with it"; § Out of Scope, "Loading
  fonts or anything else from the network")*
- **FR-61:** Each shipped font carries its copyright notice and the SIL Open Font License 1.1 beside
  it in the product. *(traces to: PRD § Core Features, "Its fonts ship with it": "tracker18 carries each
  font's notice and licence beside the font")*
- **FR-62:** On every screen, every character of text that one of the three shipped families carries
  is drawn in one of them, loaded from the shipped files, and none falls back to another font. A
  screen need not use all three families. Text the tracker itself writes uses only characters one of
  the families carries. A character the operator types that none of them carries, such as an emoji or
  a letter of a script they do not cover, may be drawn in one of the machine's own fonts. So may text
  the browser draws outside the page, such as its own date picker. *(traces to: PRD § Success
  Metrics, Works: "every screen shows the design system's own three type families")* *(confirmed:
  `products/tracker18/docs/trail/srs/cycle-1.md` § 2.4)*

### 3.11 The display choices on every page

- **FR-63:** A page opens with the saved display choices DR-7 describes already in effect. While
  motion is paused, no motion of FR-49's kind plays at any point while the page opens. While a theme
  is picked, no other theme shows at any point before the page is drawn in the pick. The page shown
  when the saved data cannot be read (carried FR-8) is the one exception. It reads and applies no
  saved display choice. It shows the theme FR-58 gives from the machine's light or dark setting, and
  honours the machine's reduced-motion setting (FR-54), even when a theme pick or a pause was saved
  before the data became unreadable. It carries neither the pause control nor the theme control, and
  nothing on it is still moving five seconds after it started. *(traces to: PRD § Core Features, "A
  control that pauses motion": "The pause stays in effect until the operator turns motion back on";
  "Two themes": "their pick holds"; § UX Notes, "tracker17's experience stays", which keeps
  tracker17's failure states)* *(confirmed: `products/tracker18/docs/trail/srs/cycle-1.md` § 2.2)*
  *(changed by the owner's answer: `products/tracker18/docs/trail/srs/cycle-2.md` § 2.1, which adds
  the exception)*
- **FR-64:** A display choice changed in one browser reaches a page already open in another browser
  only when that page is loaded again, as carried NFR-3 says of all saved data. When pages in two
  browsers change the same choice, the change saved last is the one kept. *(traces to: PRD § Data &
  Privacy, "It also keeps the operator's display choices")* *(confirmed:
  `products/tracker18/docs/trail/srs/cycle-1.md` § 2.2)*

## 4. Non-Functional Requirements

The carried non-functional requirements, NFR-1 to NFR-5, NFR-7, NFR-8, NFR-10, NFR-12 and NFR-14,
are tracker17's SRS v8 § 4 (§ 3.1). The items below are restated or new.

### 4.1 Performance

NFR-1 is carried: up to 1,000 tasks and 20 comments per task, and every operator action shows its
result within 1 second. FR-56 says what "shows its result" means while a motion runs.

### 4.2 Availability & Reliability

NFR-2 and NFR-3 are carried. FR-43 keeps NFR-3's one-running-tracker check from reaching across to
tracker17.

### 4.3 Security & Privacy

NFR-4 and NFR-5 are carried. NFR-5's rule that the pages load nothing from outside the machine
reaches the fonts, which FR-60 ships.

- **NFR-6:** *(restated)* The saved data holds only what DR-1 to DR-5 and DR-7 describe. It holds
  nothing else about any person, and no record of requests, addresses or usage. *(traces to: PRD
  § Data & Privacy, "tracker18 holds only the names the operator types in" and "It also keeps the
  operator's display choices")* *(the display choices confirmed:
  `products/tracker18/docs/trail/srs/cycle-1.md` § 2.2)*

### 4.4 Scalability

NFR-7 is carried: one operator on one machine.

### 4.5 Observability

NFR-8 is carried: the console messages on start and on a failure that is not a refusal.

### 4.6 Maintainability

NFR-10 is carried: the code and tests are plain enough for the owner, reading cold, to judge simple.

- **NFR-9:** *(restated)* For every Core Feature the operator uses, a reader reaches the code that
  builds it and the tests that check it from tracker18's product definition documents. They follow
  what the documents and the code point to, without searching. This holds for tracker17's features as
  tracker18 keeps them, and for the surface features PRD § Core Features adds. A trace that passes
  through tracker17's documents still ends at tracker18's own code and tests, never tracker17's.
  *(traces to: PRD § Success Metrics, Simple to read; § Key Use Cases 2)*
- **NFR-11:** *(restated)* The automated test suite has three layers: unit, integration and
  end-to-end. The end-to-end layer drives the tracker through the browser interface the operator
  uses. It runs in three: the released Chrome and the released Firefox, each at the release current
  on the day it runs, and headless WebKit, the engine Safari is built on, run with no window, in place
  of the released Safari. No automated check runs in the released Safari. Every end-to-end run drives
  all three, whatever machine it runs on. Each run names the release of Chrome and of Firefox it
  drove, and the WebKit build it drove. The whole suite passes again with the machine's network
  turned off. *(traces to: PRD § Core Features, Tested throughout; § Success Metrics, Works, and the
  paragraph on where an automated check passes; § Out of Scope, "Automated checks in the released
  Safari")* *(the released browser itself, and the named release, confirmed:
  `products/tracker18/docs/trail/srs/cycle-1.md` § 2.6)* *(changed by the owner's answer:
  `products/tracker18/docs/trail/srs/cycle-3.md` § 3.1, which drops Edge from the browsers it runs
  in; why, RN-22)* *(changed by the answer in `products/tracker18/docs/trail/srs/cycle-4.md` § 3.1,
  the owner's ruling as the PM recorded it, which puts headless WebKit in place of the released
  Safari; why, RN-23)*

### 4.7 Usability & Accessibility

NFR-12 and NFR-14 are carried: every action in Key Use Cases 3, 4 and 5 works from the keyboard
alone, and dates show as calendar dates in the machine's local day. FR-48 and FR-59 add the pause
and theme controls to what works from the keyboard.

- **NFR-13:** *(restated)* The interface is in English and is built for a desktop browser. The
  supported browsers are the current release of Chrome, Firefox and Safari on a desktop computer,
  where "current" means current on the day a check runs. Safari is supported where the machine is a
  Mac. A phone layout is not a requirement. *(traces to: PRD § UX Notes, "Where people use it", as the
  owner's ruling of 2026-11-20 narrows it, `products/tracker18/docs/trail/architecture/cycle-12.md`
  § 3.1; § Success Metrics, the supported-browsers paragraph)* *(changed by the owner's answer:
  `products/tracker18/docs/trail/srs/cycle-3.md` § 3.1, which drops Edge; why, RN-22)*
- **NFR-15:** Every limit in `system/experience/visual_restrictions.md` and
  `system/experience/voice_restrictions.md` passes its own check on every screen. The checks run in
  both themes, and with the machine's reduced-motion setting off and on. On the page shown when the
  saved data cannot be read, which carries no theme control, the two themes are reached through the
  machine's light or dark setting (FR-63). Among those limits is the instance's accessibility floor,
  the Web Content Accessibility Guidelines (WCAG) 2.2 at Level AA. *(traces to: PRD § Success
  Metrics, Shows the design, second part; § Goals, "It holds the instance's limits"; § UX Notes, "The
  design source and the limits" and "The screen holds up when enlarged")* *(the unreadable-data page
  confirmed: `products/tracker18/docs/trail/srs/cycle-2.md` § 2.1)*
- **NFR-16:** In each supported browser every function works. Every automated check passes in each of
  the three the end-to-end layer drives (NFR-11): Chrome, Firefox and headless WebKit. Where a browser,
  or headless WebKit, cannot draw a motion the surface uses, it may show the change of state as
  reduced motion would (FR-54). *(traces to: PRD § Success Metrics, the paragraph on where an
  automated check passes; § UX Notes, "Where people use it" and "Under reduced motion, every function
  still works")* *(confirmed: `products/tracker18/docs/trail/srs/cycle-1.md` § 2.7)* *(changed by the
  answer in `products/tracker18/docs/trail/srs/cycle-4.md` § 3.1, the owner's ruling as the PM
  recorded it, which moves the automated checks from the released Safari to headless WebKit; why,
  RN-23)*

## 5. Interfaces

### 5.1 User Interface

- The browser is the only interface, as tracker17's SRS § 5.1 states. The tracker serves pages at
  its own local address (FR-42), and every operation in § 3 is reached through those pages.
- Every page but the one shown when the saved data cannot be read offers the pause control (FR-48)
  and the theme control (FR-59). That page offers neither, and follows the machine's settings (FR-63).
- The page reads two settings of the machine through the browser: light or dark (FR-58), and
  reduced motion (FR-54). It changes neither.
- The console the tracker was started from carries what tracker17's SRS § 5.1 lists.

### 5.2 API

- The system exposes no programmatic interface for outside use, as tracker17's SRS § 5.2 states.

### 5.3 External Services

- **At run time: none** (PRD § Dependencies / Integrations, "No outside service"). The tracker reads
  the machine's clock and disk, as tracker17's SRS § 5.3 states. The fonts are part of the copy
  (FR-60), so no font service is reached at run time or at setup.
- **At setup:** a fresh copy may fetch its declared dependencies from public sources that need no
  account, key or sign-up, as tracker17's SRS § 5.3 states. Nobody installs a browser on the machine
  for the end-to-end layer. A setup step, run with the network on, fetches the current Chrome and
  Firefox releases and their drivers from the vendors' public sources, which need no account, key or
  sign-up (C-2). The browsers and their drivers are not declared dependencies, so C-8 does not fix
  them: NFR-11 asks for the current release. The same setup, run with the network on, fetches the
  headless WebKit build NFR-11 drives, from a public source that needs no account, key or sign-up
  (C-2), so the network-off run NFR-11 requires finds it already on the machine. NFR-11 asks for no particular WebKit release. Where the build arrives
  with a declared dependency, C-8 fixes it with that dependency. The released Safari is not driven.
  FR-44 has the instructions say what each of the three needs and how to bring Chrome and Firefox
  current. How the browsers and the WebKit build are fetched and run is the SDD's (§ 4 RT-4).
  *(changed by the owner's answer: `products/tracker18/docs/trail/srs/cycle-3.md` § 3.1; why, RN-22)*
  *(changed by the answer in `products/tracker18/docs/trail/srs/cycle-4.md` § 3.1, the owner's
  ruling as the PM recorded it; why, RN-23)*

## 6. Data Requirements

DR-1 to DR-6 are carried from tracker17's SRS v8 § 6: project, task, comment, assignee list, operator
name, and the rule for saved data read at start.

- **DR-7:** **Display choices.** One theme pick, which is none, Night or Day, and none until the
  operator picks. One motion setting, which is playing or paused, and playing until the operator
  pauses. They belong to the tracker, not to a browser, so every browser on the machine shows the
  same choices. They say nothing about any person. *(traces to: PRD § Data & Privacy, "It also keeps
  the operator's display choices"; § Core Features, "Two themes" and "A control that pauses motion")*
  *(confirmed: `products/tracker18/docs/trail/srs/cycle-1.md` § 2.2)*
- **DR-8:** **A broken display choice.** A saved theme pick or motion setting outside DR-7's values
  is a break of a data rule under DR-6. The saved data then counts as unreadable under FR-8. *(traces
  to: PRD § UX Notes, "tracker17's experience stays", which keeps tracker17's failure states)*
  *(confirmed: `products/tracker18/docs/trail/srs/cycle-1.md` § 2.2)*

## 7. Constraints

C-1 to C-4 and C-6 to C-8 are carried from tracker17's SRS v8 § 7: the tracker runs on the operator's
machine and is never hosted, asks for no account, key or payment, has the browser as its only
interface, ships as source code, is built test-first, reaches the browser in three commands and ten
minutes, and fixes its declared dependencies to exact versions.

- **C-5:** *(restated)* tracker18's features and rules are the ones tracker17's PRD,
  `products/tracker17/docs/PRD.md`, states at its version 9 under § Core Features, and tracker18 adds
  none. tracker17's working code and tests, under `products/tracker17/`, are the preferred starting
  point. A later change to tracker17's PRD or SRS reaches tracker18 only when tracker18's PRD or this
  SRS says so. *(traces to: PRD § Core Features, its opening paragraph; § Dependencies / Integrations,
  tracker17)*
- **C-9:** The design system is reference material, and its previews are written to be copied. Three
  rules bound what tracker18 takes from it:
  - Where it disagrees with an instance limit, the limit holds.
  - Where it shows a move or a screen tracker17 does not have, tracker17's rules hold (FR-46).
  - Where it says to load its fonts from Google Fonts, tracker18 ships them instead (FR-60).

  *(traces to: PRD § Assumptions, "The design system is reference material"; § UX Notes, "The design
  source and the limits" and "The design source and tracker17's rules"; § Out of Scope, "Loading fonts
  or anything else from the network")*

## 8. Acceptance Criteria

Each criterion names how it is verified. Owner checks are the PRD's own pass/fail calls, and no
automated test replaces them. Three rules govern where each criterion runs, the carried ones included:

- A criterion verified by an automated test that drives the browser passes in each of the three
  NFR-11's end-to-end layer drives: Chrome, Firefox and headless WebKit. A test that drives no browser
  runs once.
- An owner run-through or an owner pass/fail call may be made in any one of the browsers NFR-13
  names.
- A limit check no machine can decide, made by the owner's inspection, is made in any one browser
  only when its result cannot differ between browsers, such as whether a label describes its
  control. Every other inspected check depends on how the browser draws the page and is made in each
  of the browsers NFR-13 names, with Safari where the machine is a Mac. Examples are whether zoomed
  content is hidden or crowded, whether focus stays visible and unhidden beside a tilted or deep
  element, and whether text over glass or glow keeps its contrast.

*(traces to: PRD § Success Metrics, the supported-browsers paragraph)* *(the inspected limit checks
confirmed: `products/tracker18/docs/trail/srs/cycle-1.md` § 2.5)* *(changed by the owner's answer:
`products/tracker18/docs/trail/srs/cycle-3.md` § 3.1, which drops Edge from the browsers the three
rules name; why, RN-22)* *(the first rule changed by the answer in
`products/tracker18/docs/trail/srs/cycle-4.md` § 3.1, the owner's ruling as the PM recorded it,
which puts headless WebKit in place of the released Safari; why, RN-23)*

### 8.1 Restated from tracker17's SRS v8

- **AC-1:** **Works, in the browser.** The owner runs Key Use Cases 3, 4 and 5 in the browser with no
  error and no wrong result. A right result is the one tracker17's rules give. Verified by an owner
  run-through. *(covers: FR-10 to FR-39, FR-46, NFR-12)*
- **AC-2:** **Works, in the suite.** The full automated suite passes, with unit, integration and
  end-to-end layers all present. The end-to-end layer passes in Chrome, Firefox and headless WebKit,
  as NFR-11 names them, and each run's result names the release of Chrome and of Firefox and the
  WebKit build it drove. The same suite then passes again with the machine's network turned off.
  Verified by running the suite as FR-4 instructs, once with the network on and once with it off.
  *(covers: NFR-11, NFR-13, NFR-16, C-6)* *(changed by the owner's answer:
  `products/tracker18/docs/trail/srs/cycle-3.md` § 3.1, which drops Edge; why, RN-22)* *(changed by
  the answer in `products/tracker18/docs/trail/srs/cycle-4.md` § 3.1, the owner's ruling as the PM
  recorded it, which puts headless WebKit in place of the released Safari; why, RN-23)*
- **AC-5:** **The trace.** At check time, the owner picks any one Core Feature the operator uses,
  tracker17's or one tracker18 adds. They reach tracker18's code that builds it and the tests that
  check it from tracker18's product definition documents, by following what the documents and the
  code point to, without searching. Verified by the owner's pass/fail call. *(covers: NFR-9)*
- **AC-7:** **Unreadable saved data.** With saved data that cannot be read, or that breaks a rule in
  DR-6 or DR-8, a start shows a plain message naming the data's location, and no empty tracker is
  presented. In each run, a theme pick opposite to the machine's light or dark setting and a pause
  are saved before the data is broken. The page then shows neither the pause control nor the theme
  control, shows the theme the machine's setting gives, and has nothing still moving five seconds
  after it started. The saved data's bytes are unchanged afterwards. Verified by automated tests, one
  per kind of break DR-6 and DR-8 name. *(covers: FR-8, DR-6, DR-8, FR-48, FR-57, FR-59, FR-63)*
  *(the display checks confirmed: `products/tracker18/docs/trail/srs/cycle-2.md` § 2.1)*
- **AC-11:** **Nothing leaves the machine.** In the network-off run, the end-to-end layer records
  every request each page makes, and none goes to an address outside the machine. Verified by
  automated tests. *(covers: NFR-5, C-2, FR-60)*
- **AC-17:** **What is stored.** The saved data holds only the fields DR-1 to DR-5 and DR-7 describe.
  Verified by inspection of the saved data after the AC-1 run-through. *(covers: NFR-6)*

### 8.2 New for tracker18

- **AC-22:** **Side by side with tracker17.** With tracker17 running, tracker18 starts and opens at
  its own address. With tracker18 running, tracker17 starts. Each tracker's saved data is unchanged
  by the other's run. Verified by an owner run-through, and by inspection that tracker18's address
  and saved-data location differ from tracker17's. *(covers: FR-42, FR-43)*
- **AC-23:** **The fonts, with the network off.** In the network-off run, on every screen, the
  tracker's own text, and test data written in characters the shipped families carry, is drawn in
  those families, loaded from the shipped files, with no fallback face. Verified by automated tests.
  *(covers: FR-60, FR-62)*
- **AC-24:** **The font licences.** Each shipped font file has its copyright notice and the SIL Open
  Font License 1.1 beside it. Verified by inspection of the copy. *(covers: FR-61)*
- **AC-25:** **The pause control.** On every page but the one shown when the saved data cannot be
  read, which AC-7 checks, the control is present, works from the keyboard
  and says whether motion is playing or paused. With motion paused, no motion of FR-49's kind is still
  moving five seconds after it started, a focused text field and an overdue task's border included.
  A task's travel to its new status still plays. The pause holds after a reload and after a stop and
  a start, and a page opened while motion is paused plays no motion of FR-49's kind at any point
  while it opens. Verified by automated tests. *(covers: FR-48 to FR-52, FR-63)*
- **AC-26:** **The breathing border's boundary.** With today's date set by the test, an open task due
  yesterday carries the breathing border. A task due today does not. A task due yesterday in `done`
  or `cancelled` does not, and a task with no due date does not. With motion paused, and again with
  reduced motion on, the overdue task's border is still, in `alarm`, with "Overdue" on the card.
  Verified by automated tests. *(covers: FR-53, FR-25)*
- **AC-27:** **Reduced motion.** With the reduced-motion setting on, Key Use Cases 3, 4 and 5 are run
  through the browser. No element's position, rotation or scale animates. Each change of state is an
  opacity fade no longer than `dur-fast`. Every action has the same result as with the setting off.
  Verified by automated tests. *(covers: FR-54)*
- **AC-28:** **Every state is a word.** On every screen, once every effect has ended, each task shown
  carries its status word, and each overdue task carries "Overdue". Verified by automated tests.
  *(covers: FR-47)*
- **AC-29:** **Input during motion.** A control used while a task travels does what it does at rest.
  A second status move made during a travel is applied. A screen's opening motion ends at the first
  input. Verified by automated tests. *(covers: FR-55)*
- **AC-30:** **The three effortless actions.** For each of the three actions FR-56 names, the owner
  counts the inputs it takes from the page open in tracker18 and in tracker17, once by pointer and
  once by keyboard alone, and tracker18 takes no more on either path. The result can be read without
  waiting for a motion to end. Verified by an owner run-through. *(covers: FR-56)*
- **AC-31:** **The themes.** With no pick made, a dark machine setting shows Night and a light one
  shows Day. An open page follows a change of the setting. Once the operator picks, a change of the
  machine's setting leaves the pick in place, and the pick holds after a reload and after a stop and a
  start. A page opened with a pick made shows no other theme at any point before it is drawn in the
  pick. After the saved data is set aside, the tracker follows the machine's setting again. Verified
  by automated tests. *(covers: FR-57 to FR-59, FR-63, DR-7)*
- **AC-32:** **The limits.** Every limit NFR-15 names passes its own check on every screen, in both
  themes, with the reduced-motion setting off and on. Verified by automated tests wherever a machine
  can decide the check, and by the owner's inspection for the rest. An inspected check whose result
  cannot differ between browsers is made in any one browser. Every other inspected check is made in
  each of the browsers NFR-13 names, as § 8's third rule says. *(covers: NFR-15, FR-47, FR-54,
  FR-55)* *(confirmed: `products/tracker18/docs/trail/srs/cycle-1.md` § 2.5)* *(changed by the
  owner's answer: `products/tracker18/docs/trail/srs/cycle-3.md` § 3.1, which drops Edge; why, RN-22)*
- **AC-33:** **Shows the design.** The owner uses tracker18 and judges that it shows what Claude
  design can do, with depth, 3D, motion and effects as the design system describes them. Verified by
  the owner's pass/fail call. *(covers: FR-45, FR-57)*
- **AC-34:** **What the design source left out.** No done or cancelled task offers "Reopen", and no
  sign-in screen exists. The surface's colours, type, spacing, depth and motion come from the design
  system's tokens, and no tracker17 style is present. Verified by inspection of the code, and by the
  AC-1 run-through for the first sentence. *(covers: FR-45, FR-46, C-9)*
- **AC-35:** **A display choice across two browsers.** With the tracker open in two browsers, a
  display choice changed in the first does not change the page open in the second until that page
  is loaded again, and then shows there. When each browser changes the same choice in turn, the
  change saved last is the one every page shows after a reload. Verified by automated tests.
  *(covers: FR-64, DR-7)*

**Requirements with no criterion of their own.** FR-44's three lines are checked where they are used:
by AC-8 for setting the saved data aside, and by AC-2 for running the suite. NFR-16 is checked by
AC-2 and AC-32 passing in Chrome, Firefox and headless WebKit. Its promise that every function works
in the released Safari has no automated check, because PRD § Success Metrics says the automated
checks do not show what only the released Safari does. An owner call or inspection made in Safari,
which § 8's second and third rules allow, is the only check that reaches it. NFR-1 to NFR-14 keep the criteria tracker17's SRS v8 gives
them, with AC-1, AC-2, AC-5, AC-11 and AC-17 as restated here.

---

## SRS Review Notes

- **RN-1:** *(added)* § 3.1 carries tracker17's SRS v8 by reference under the same IDs, instead of
  restating it. *Because* the PRD keeps tracker17's features and rules "exactly" and points at
  tracker17's PRD rather than copying it (PRD § Core Features; `products/tracker18/docs/trail/prd/cycle-2.md`
  § 2.1). A copy here would be a second statement of each rule that could drift from tracker17's.
  Carrying the SRS-level rules as well, such as the 200-character limit, the sort orders and the
  1-second bar, follows from PRD § Goals: "Every feature and rule behaves as tracker17 defines it".
  Keeping the IDs lets a reader compare the two documents line by line, which PRD § Why This names as
  the point. The owner confirmed it, adding that the cross-reference rule covers requirement, data,
  constraint and acceptance IDs and section numbers only. A review note or trail path inside a
  carried requirement names tracker17's own, because read as tracker18's it would land on an
  unrelated note or on this SRS's own trail (`products/tracker18/docs/trail/srs/cycle-1.md` § 2.1).
  *(re: § 3.1, every carried ID; PRD source: § Core Features, § Goals, § Why This)*
- **RN-2:** *(added)* tracker17's FR-41 and AC-21 are not carried. *Because* they serve tracker17's PRD
  § Purpose, which has the README name tracker17's two purposes. tracker18's PRD § Purpose states a
  different purpose and asks nothing of the README's opening. tracker18 keeps tracker17's features and
  rules, and a purpose is neither. *(re: § 3.1; PRD source: § Purpose)*
- **RN-3:** *(added)* FR-42 names tracker17's address and leaves tracker18's own to the design.
  *Because* the PRD asks only for "a browser address of its own". tracker17's address is
  `http://127.0.0.1:8017`, as `products/tracker17/README.md` § What the start prints states it. The self-answer
  report that settled the PRD line says the address itself is the CTO's to choose
  (`products/tracker18/docs/trail/prd/self_answer-1.md` § 2.5). Which address is a design fact, so it is
  the SDD's. *(re: FR-42, AC-22)*
- **RN-4:** *(added)* DR-7 keeps the display choices in the tracker's saved data, not in each
  browser. *Because* PRD § Data & Privacy lists them among what tracker18 holds, then says the
  operator "removes all of it by deleting the tracker's saved data". Choices kept per browser would
  survive that deletion. FR-44's reset line, FR-52, FR-59, NFR-6 and DR-8 follow from the same call.
  The owner confirmed it, adding two cases: a page opens with the saved choices already in effect
  (FR-63), and a choice changed in one browser reaches another browser's open page only on its next
  load, with the change saved last kept (FR-64)
  (`products/tracker18/docs/trail/srs/cycle-1.md` § 2.2). *(re: DR-7, DR-8, FR-44, FR-52, FR-59,
  FR-63, FR-64, NFR-6, AC-7, AC-17, AC-25, AC-31, AC-35)*
- **RN-5:** *(added)* FR-58 shows Day on a machine with no light or dark setting, and FR-59 offers no
  way back to following the machine. *Because* the browser's light-or-dark setting has two values,
  and it reports light when the machine states no preference, so such a machine is a light one under
  FR-58. That is the owner's answer, which replaced a drafted Night for that case. The PRD says a pick
  "holds", and it names no third option, so the owner confirmed that only setting the saved data
  aside goes back to following the machine (`products/tracker18/docs/trail/srs/cycle-1.md` § 2.3).
  *(re: FR-58, FR-59, AC-31)*
- **RN-6:** *(added)* FR-49 decides which motion the pause covers by one test: with no further input,
  is it still moving five seconds after it started? *Because* the PRD's rule is "any motion that keeps
  running for more than five seconds, whatever started it", and a check needs a way to apply it. The
  test is derived from that sentence and adds nothing to it. So a stage turning toward the pointer
  stops when the pointer stops, and the pause does not cover it. The same stage swaying with no
  pointer over it keeps moving, and the pause covers it. *(re: FR-49, AC-25)*
- **RN-7:** *(added)* FR-48 puts the pause control on every screen but one, and FR-51 keeps the meaning of
  each stilled thing. *Because* the PRD's list of motion the control pauses includes the drifting
  background, which the design system puts behind empty states and stages
  (`components/Aurora/README.md`). It also includes the beam round any focused text field. A control
  missing from one screen would leave that screen's motion unpaused. FR-51 follows from PRD § UX Notes,
  "Every state is also a word", and from WCAG 2.2's focus-visible criterion, which the instance's floor
  includes. The page shown when the saved data cannot be read is the exception, and carries neither
  the pause control nor the theme control (FR-63). That page has no motion that runs past five
  seconds, so it leaves the pause control nothing to still. WCAG 2.2's success criterion 2.2.2, Pause,
  Stop, Hide, asks for a pause only for motion that starts on its own, lasts more than five seconds
  and sits beside other content, and the instance's `motion-can-pause` limit in
  `system/experience/visual_restrictions.md` reaches only screens with motion that runs past five
  seconds. The display choices are kept in the saved data (DR-7). On that page the saved data cannot
  be read and is never written (carried FR-8, AC-7), and a broken display choice is itself one way
  the data becomes unreadable (DR-8). So a choice made there would have nowhere to be kept, and a
  saved one cannot be trusted, which is why the page follows the machine's settings even when a
  choice was saved before the break. FR-45, FR-62 and NFR-15 still reach that page. The owner
  confirmed the exception, adding that it reaches FR-52, FR-59 and FR-63 and that AC-7 checks it on
  every kind of break (`products/tracker18/docs/trail/srs/cycle-2.md` § 2.1). *(re: FR-48, FR-51,
  FR-52, FR-57, FR-59, FR-63, NFR-15, § 5.1, AC-7, AC-25)*
- **RN-8:** *(added)* FR-53 ties the border to FR-25 and so to FR-25's "today". *Because* the PRD says
  the border "follows tracker17's overdue rule". Under carried NFR-3, a page shows the data as it
  stood when it was loaded. So a page left open across midnight shows a newly overdue task's border
  only once it is loaded again. The overdue marking, the filter and the summary behave the same way. *(re: FR-53,
  AC-26; PRD source: § Core Features, the breathing-border sentences)*
- **RN-9:** *(added)* FR-54 bounds the fade by the design system's `dur-fast` token, which is 160
  milliseconds in its `tokens.css` as read 2026-11-17. *Because* the PRD's "a short fade" cites the
  design system's `README.md` § Motion, rule 1, and that rule sets the fade at `dur-fast`. FR-54 also
  stops the pointer-following tilt, because the same rule lists "no pointer tilt" and the instance's
  `reduced-motion-honoured` limit allows nothing to move except by a fade. *(re: FR-54, AC-27)*
- **RN-10:** *(added)* FR-62 reads "every screen shows the design system's own three type families"
  as: all text on every screen is drawn in the shipped families, and a screen need not use all three.
  *Because* the check exists to prove the fonts ship (`products/tracker18/docs/trail/prd/cycle-2.md` § 2.7:
  "a missing font falls back to another one"). A failure-state page may carry no counts or dates, so
  the strict reading would make a design call for the PRD. The owner confirmed it, adding that the
  rule covers every character the three families carry: a typed character none of them carries, and
  text the browser draws outside the page, may use a machine font, and AC-23 checks the tracker's own
  text and test data in characters the families carry
  (`products/tracker18/docs/trail/srs/cycle-1.md` § 2.4). FR-62's line that the tracker's own text
  uses only characters the families carry follows from that answer: AC-23 checks that text, so it
  must not fall back. *(re: FR-62, AC-23)*
- **RN-11:** *(added)* § 8's three rules say where each criterion runs. *Because* PRD § Success
  Metrics says an automated check passes in Chrome, Firefox and headless WebKit, and an owner's call
  may be made in any one of the supported browsers. A unit test drives no browser, so it runs once. The PRD does not say where a
  limit check runs when no machine can decide it, such as parts of a WCAG audit. The owner answered:
  in any one browser only when its result cannot differ between browsers, and in each of the browsers
  NFR-13 names when it depends on how the browser draws the page
  (`products/tracker18/docs/trail/srs/cycle-1.md` § 2.5). Which browsers those are is RN-22's, and
  where the automated checks run is RN-23's. *(re: § 8, AC-32)*
- **RN-12:** *(added)* NFR-11 has the end-to-end layer drive the released Chrome and Firefox, not
  engine builds that stand in for them. *Because* the PRD says each check passes in those two "at the
  release of each that is current on the day the bar is checked". tracker17's tests drive a Chromium
  build fetched for testing (`products/tracker17/README.md` § Running the tests). Such a build of
  Firefox is not that browser's release. The owner confirmed it, adding that each run names the
  release of each browser it drove, so a pass on an older release left on the machine cannot read as
  a pass at the current one (`products/tracker18/docs/trail/srs/cycle-1.md` § 2.6). The note's Safari
  half is reversed: the third leg is headless WebKit, an engine build, in place of the released Safari
  (`products/tracker18/docs/trail/srs/cycle-4.md` § 3.1, the owner's ruling as the PM recorded it;
  why, RN-23). *(re: NFR-11, AC-2)*
- **RN-13:** *(added)* NFR-16 lets a browser that cannot draw a motion show the change as reduced
  motion would. *Because* the PRD promises each automated check in Chrome, Firefox and headless
  WebKit, and the owner's design judgement in any one supported browser. A motion one browser cannot draw then breaks no bar, provided every function
  and check holds. The owner confirmed it (`products/tracker18/docs/trail/srs/cycle-1.md` § 2.7).
  *(re: NFR-16, AC-2, AC-32)*
- **RN-14:** *(added)* No requirement sets a smoothness bar, such as a frame rate. *Because* the PRD's
  risk that "on a slower machine the effects may stutter" names what it would undercut: the Shows the
  design bar, which is the owner's own pass/fail call (AC-33). A number here would be the CTO's taste
  on that judgement. The owner confirmed that none is set
  (`products/tracker18/docs/trail/srs/cycle-1.md` § 2.8). *(re: AC-33; PRD source: § Risks)*
- **RN-15:** *(added)* FR-56 makes "must never make one of them take longer" testable as two things:
  no more operator inputs than tracker17 needs, and a result readable within NFR-1's bar while motion
  runs. *Because* "longer" can mean steps or time, and a motion the operator waited for would be time.
  The comparison runs against tracker17, which the PRD keeps as the product's base. The owner
  confirmed it, adding that inputs are counted from the page open, once by pointer and once by
  keyboard alone, so neither the pause control nor the theme control adds an input to either path
  (`products/tracker18/docs/trail/srs/cycle-1.md` § 2.9). *(re: FR-56, AC-30)*
- **RN-16:** *(added)* NFR-15 keeps WCAG 2.2 Level AA's resize-text and reflow criteria while the PRD
  makes no commitment to a phone layout. *Because* PRD § UX Notes binds AA "on every screen" and says
  the screens "stay usable when the browser is zoomed in". Reflow is met in a desktop browser zoomed
  in. No phone layout means no promise about phones or touch, not a waiver of reflow. The PRD's risk
  that tilt and depth crowd zoomed content is where this bites, and AC-32 checks it. *(re: NFR-15,
  AC-32; PRD source: § UX Notes, "The screen holds up when enlarged"; § Risks)*
- **RN-17:** *(added)* No requirement names the colour pairs that fail the contrast floor. *Because*
  PRD § Risks names them, and NFR-15's WCAG floor already refuses text in those pairs. A list here would
  copy the design's facts, which can change. *(re: NFR-15, AC-32; PRD source: § Risks)*
- **RN-18:** *(added)* NFR-9 requires a trace through tracker17's documents to end at tracker18's code.
  *Because* tracker18's PRD points at tracker17's PRD for every feature, and tracker17's own documents
  point at tracker17's code. A reader following them would reach the wrong product. So tracker18's own
  documents carry the pointers to tracker18's code. *(re: NFR-9, AC-5; PRD source: § Success Metrics,
  Simple to read)*
- **RN-19:** *(added)* FR-58 has an open page follow the machine's light or dark setting, though
  carried NFR-3 says pages do not update themselves. *Because* NFR-3 is about the saved data, and the
  machine's setting is not saved data. The PRD asks the tracker to follow the setting "including when
  that setting changes". *(re: FR-58, NFR-3)*
- **RN-20:** *(added)* C-9 gathers the three places the PRD sets the design system aside. *Because*
  PRD § Assumptions calls the design system reference material, and FR-46, FR-60 and NFR-15 each meet
  one disagreement with it. One constraint lets a design reader find all three. *(re: C-9, FR-46,
  FR-60, NFR-15)*
- **RN-21:** Reverse-walk drop-lines. These PRD items land as no requirement, each for the stated
  reason:
  - PRD § Blurb, § Purpose and § Problem Statement are carried by § 1. They set intent and require no
    behaviour.
  - PRD § Why This, "Not yet proven", is a risk to the owner's reading, checked by carried AC-4.
  - PRD § Goals, the full ambition, is outside this version, as § 2 states.
  - PRD § Success Metrics, "again on every later release", is upkeep after done under the finish line,
    as § 2 states.
  - PRD § UX Notes, "The words stay plain", is the product's wording. The wording is `CONTENT.md`'s,
    and NFR-15 holds the instance's voice limits over it.
  - PRD § Assumptions: the reader's comfort with a repository bounds what carried FR-4 may assume.
    "tracker18 is public from its first commit" adds no behaviour. It is why FR-61's licence files
    matter, since the copy is published as it is built. "tracker17's rules are a sound base" is C-5's
    ground.
  - PRD § Risks are carried where they bear: readability by carried NFR-10 and AC-4, behaviour drift
    by AC-1, AC-2 and the carried AC-12 to AC-14, contrast by RN-17, zoom by RN-16, stutter by RN-14,
    and the single judge by AC-4, AC-5 and AC-33 staying the owner's calls.
- **RN-22:** *(changed)* NFR-13's supported browsers are Chrome, Firefox and, on a Mac, Safari, and
  Edge is not among them. PRD § UX Notes, *Where people use it*, names Edge as well. *Because* the
  owner ruled on 2026-11-20 that the end-to-end layer's Chrome, Edge and Firefox come from a
  container image rather than the machine's own installs, that Safari stays the Mac's own, and that
  Edge is dropped from the suite and from the supported browsers if its image does not set up
  without trouble on Apple-silicon Macs
  (`products/tracker18/docs/trail/architecture/cycle-12.md` § 3.1). It does not. As read on
  2026-11-20, Edge's image is published for amd64 Linux only, and Microsoft publishes no Edge for
  arm64 Linux; on an Apple-silicon Mac, under emulation, Edge opened a WebDriver session only in a
  single-process mode Chromium does not support for use
  (`products/tracker18/docs/adr/0008-drive-chrome-and-firefox-from-published-images-and-safari-on-the-mac-and-drop-edge.md`,
  *Alternatives ruled out*). The owner answered that the SRS narrows on that ruling, without waiting
  for the PRD's own wording to change (`products/tracker18/docs/trail/srs/cycle-3.md` § 3.1). The
  count follows into NFR-11, § 8's three rules, AC-2, AC-32 and RN-11, which name the browsers NFR-13
  names. NFR-11, § 8's first rule and AC-2 now name the three legs RN-23 gives instead. NFR-11's reading of "current" stays as the owner confirmed it
  (`products/tracker18/docs/trail/srs/cycle-1.md` § 2.6): a run on a browser older than the vendor's
  current release does not meet NFR-11, and its release line shows it. Since nobody installs a
  browser for the end-to-end layer, § 5.3 says the browsers and their drivers are fetched at setup and
  are not declared dependencies under C-8, and FR-44 has the instructions say how to bring them
  current. Edge returns only through a new change that starts at the PRD.
  *(re: NFR-11, NFR-13, NFR-16, FR-44, § 5.3, § 8, AC-2, AC-32, RN-11; PRD source: § UX Notes, "Where
  people use it"; § Success Metrics, the supported-browsers paragraph)*
- **RN-23:** *(added)* NFR-11's end-to-end layer runs in the released Chrome and Firefox and in
  headless WebKit, in place of the released Safari, and no automated check runs in the released
  Safari. *Because* the owner ruled on 2026-11-23, "Use WebKit.": on the owner's Mac the Safari leg,
  driven through `safaridriver`, passes only while Safari's window stays in front and nobody touches
  the machine, so it cannot run unattended. The ruling is recorded in the item's answer slot by the
  PM, quoting the owner (`products/tracker18/docs/trail/srs/cycle-4.md` § 3.1). PRD v5 states the
  same bar (PRD § Success Metrics; § Out of Scope, "Automated checks in the released Safari"). The
  ruling says nothing about Firefox, so Firefox stays the released browser. Three points the ruling
  leaves open are read from PRD v5 and from settled content:
  - **Where the WebKit leg runs.** On every machine the suite runs on. PRD v5 puts no machine
    condition on headless WebKit, and keeps "where the machine is a Mac" only for Safari as a
    supported browser (§ UX Notes, "Where people use it"). The Mac condition NFR-11 carried came from
    Safari running only on a Mac.
  - **What each run names for it.** The WebKit build it drove. The owner's addition in
    `products/tracker18/docs/trail/srs/cycle-1.md` § 2.6 has each run name the release of each
    browser it drove, so a pass cannot be read as a pass at another release. The WebKit leg is driven
    the same way, so the rule reaches it.
  - **Whether it must be current.** No. PRD v5 binds "current on the day the bar is checked" to
    Chrome and Firefox only. So NFR-11 asks for no particular WebKit release, and where the build
    arrives with a declared dependency, C-8 fixes it with that dependency (§ 5.3).
  What the automated checks no longer show is what only the released Safari does (PRD § Success
  Metrics). That is the case `products/tracker18/docs/trail/srs/cycle-1.md` § 2.6 named in its *If
  overridden*: NFR-13's support promise stays, and no automated check proves it for Safari. So NFR-13
  keeps Safari as a supported browser on a Mac, and NFR-16's Safari part is left to the owner's calls
  and inspections, which § 8's second and third rules let the owner make in the released Safari.
  *(re: NFR-11, NFR-16, FR-44, § 5.3, § 8, AC-2, RN-11, RN-12, RN-13, RN-22; PRD source: § Success
  Metrics; § Out of Scope, "Automated checks in the released Safari"; § UX Notes, "Where people use
  it")*

---

## Open Questions

- [OPEN: Which screens "every screen" ranges over. FR-45, FR-48, FR-57, FR-62, NFR-15 and AC-23 to
  AC-32 each check every screen, including failure-state pages. FR-48 and FR-57 range over every one
  but the page shown when the saved data cannot be read (FR-63). The UXD names the screens, and the
  tests enumerate that list.]
