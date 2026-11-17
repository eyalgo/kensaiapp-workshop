# UXD open issues — tracker18

> Companion to `UXD.md`. The CDO authored the UXD non-interactively; this file holds
> what it could not settle from the inputs (the PRD, the project's finish line and its doctrine, the
> SRS when present, and any context the owner handed over) — and, when a design run has produced
> output for this product, the pointer to it. **Answer inline** — fill each **Answer** / **Confirm-or-override**
> slot — **commit this file**, then re-run `product-uxd`. It folds your answers into the UXD
> and drops the resolved items. When nothing is left open, `product-uxd` **deletes this file**:
> no file = the UXD is done.
>
> **Commit before re-running.** The run that finishes a round removes this file, and git
> refuses to remove a file with uncommitted edits in it — so an uncommitted answer stops
> that run before it can commit anything, and the round's work is left on the floor.
>
> Your answers are never thrown away. Each time the CDO folds them in, it first copies this
> file whole to `docs/trail/uxd/` — so what you decided, and why, stays readable and citable
> for good.
>
> **A third source of items, and it is not the CDO.** § 3 holds what a seat downstream of the UXD
> found missing while working from documents the UXD fed. It is answered here and folded by the same
> run, but it was never this run's question.

---

## 1. Open issues — experience questions with no answer yet

None. The PRD is Settled at version 3, the finish line is declared, and every experience question
the PRD left open has a drafted answer in § 2.

## 2. Choices to confirm — the CDO drafted a best-effort answer; confirm or override

### 2.1 tracker18 carries tracker17's UXD at version 12, and states only what changes
- **Drafted into the UXD:** § 0 takes tracker17's UXD (`products/tracker17/docs/UXD.md`, Settled at
  version 12) by pinned reference, reading "tracker17" as "tracker18". Each entry is carried as
  written, carried with additions, restated, or not carried, and a table in § 0 says which. tracker17's
  flows, refusals, confirmations and keyboard model stay as tracker17's owner answers set them. The
  rest of the UXD states only what the new surface changes and adds.
- **Rationale:** PRD § UX Notes says "tracker17's experience stays, and only its look and motion
  change". tracker17's UXD is where that experience is defined at this tier, and it is over a
  thousand lines of answered rounds. Copying it would make a second home for every one of those
  decisions, free to drift. The PRD made the same call for tracker17's PRD, and you confirmed it
  (`products/tracker18/docs/trail/prd/cycle-2.md` § 2.1). The SRS made it for tracker17's SRS. The
  PRD pins tracker17's PRD, not its UXD, so this step is mine and needs your word. The alternative is
  to restate every carried flow, screen and pattern in tracker18's own words.
- **If overridden:** § 0 goes. Every entry the § 0 table lists as carried or carried with additions
  is written out in full under its own ID: UX-F2 to UX-F11, UX-S2 to UX-S10, UX-I1 to UX-I9 and UX-A1
  to UX-A6. Their trace tags then point at tracker18's PRD directly. § 11 grows by the same rows.
  No experience changes either way; only where it is written.
- **Confirm or override:** confirm, with one addition. § 0 also says that a later change to
  tracker17's UXD reaches tracker18 only when this UXD says so, as the PRD says of tracker17's PRD.
  tracker17's UXD is Settled at version 12 with no companion open, so the pin names a version that
  is not moving. Reasoning: `products/tracker18/docs/trail/uxd/self_answer-1.md` § 2.1.

### 2.2 The Design Read and the four dials
- **Drafted into the UXD:** § 1 reads tracker18 as tracker17's task tracker made a working design
  showcase, cinematic and depth-first, loud at the moments and calm while reading, built on the
  tracker18 design system. § 2 sets VARIANCE 6, MOTION 9, DENSITY 4 and TYPOGRAPHY 7.
- **Rationale:** The PRD sets the direction of each: a motion-first system with depth, 3D and effects
  (PRD § Purpose), tracker17's pages kept (PRD § UX Notes), every attribute still on each task, and
  the design system's wide display type for titles. It does not set how far each goes, which is
  taste. MOTION stops at 9 because the operator reads and types on still surfaces. DENSITY drops from
  tracker17's 6 to 4 because a slab with thickness takes more room than a table row. VARIANCE sits at
  6 because the stage is tilted and layered, while the lanes and pages stay regular.
- **If overridden:** only § 1 and § 2 change, with RN-4. A MOTION below about 7 would also reach
  UX-I10, the list of moves, and § 9's motion constraint. A DENSITY above about 6 would ask whether
  slabs can still carry every attribute at rest (UX-S4).
- **Confirm or override:** confirm. Each value holds for the reason given, and MOTION stops at 9 for
  the design system's own reason too: loud at the moments, still while reading and typing.
  Reasoning: `products/tracker18/docs/trail/uxd/self_answer-1.md` § 2.2.

### 2.3 A project's tasks show as a board of four status lanes, sorted within each lane
- **Drafted into the UXD:** where tracker17 shows a task list, tracker18 shows a board: four lanes on
  the 3D stage, one per status, in workflow order (§ 4). Each task is a slab in its status's lane. The
  chosen sort orders the slabs within each lane, with tracker17's default of due date ascending
  (UX-F5). A status filter keeps all four lanes, and the hidden ones say so in words. A moved task
  travels to its new lane, or leaves the board with a fade when the filter hides that lane (UX-F4).
  All tasks shows the same board across every project.
- **Rationale:** The PRD names "a task travelling to its new status" (PRD § Core Features, "A control
  that pauses motion"). A task can only travel to a status that has a place on screen, so the PRD
  implies lanes. The design system's signature move is that travel. A single list sorted by due date
  would give a status change nowhere to go. The board also makes overdue tasks easier to see: they
  sit at the top of the `todo` and `in-progress` lanes by default. It waits for you because it
  changes how tracker17's one list is laid out, though the operator still picks one sort field.
- **If overridden:** tracker18 keeps one list of slabs per view, ordered by the sort alone. Then
  UX-F4 loses the travel: the slab's status mark redraws in place and the slab stays where the sort
  puts it. § 4's board paragraph, UX-F5's lane bullets, UX-S4's and UX-S7's empty-lane state, UX-A7's
  stacked lanes and RN-5 go. The status filter needs no hidden-lane wording.
- **Confirm or override:** confirm, with one addition. The board's keyboard order, and the order
  assistive technology reads it in, is the board's sort across all four lanes. That is the same
  sequence of tasks tracker17's list has, not one lane at a time. Read lane by lane, an
  `in-progress` task sits behind every slab in the `todo` lane, so moving it by keyboard can take more
  presses than in tracker17, which FR-56 forbids. The lanes add no Tab stop of their own, and a
  focused slab rises and turns flat (UX-A8), so the move between lanes can be seen. UX-S4, UX-F5 and
  UX-I6 state it. Reasoning: `products/tracker18/docs/trail/uxd/self_answer-1.md` § 2.3.

### 2.4 Six summary counts stand as towers on one turning plate
- **Drafted into the UXD:** the project summary draws six counts as 3D towers on one slowly turning
  plate: `todo`, `in-progress`, `done`, `cancelled`, overdue, and due today directly after overdue
  (UX-F6, UX-S5). The total, the priority counts, the no-due-date count and the per-assignee counts
  stay plain numbers. Links stay as tracker17 sets them: the status and overdue towers link to the
  filtered board, and due today does not.
- **Rationale:** The PRD names "the turning count display" among the motion the pause control
  covers, so the summary carries the design system's towers. Those take up to six counts on one
  plate. tracker17 puts due today directly after overdue, so the two stand together. One plate keeps
  one long motion in the front of the page. Which six stand is my call.
- **If overridden:** only UX-F6's tower bullets, UX-S5 and RN-7 change. A second plate, for example
  for the four priorities, would add a second long motion in the front of the page. It would also
  need its own words for what the plate's colours mean, because priorities have no state colour in
  the design system.
- **Confirm or override:** confirm, with two additions. The `todo`, `cancelled` and due-today
  towers take no state colour and no accent, because the design system gives state colours only to
  done, in progress and overdue. Due today never takes the overdue colour, and `DESIGN.md` picks
  their colour. Tower heights scale to the largest of the six counts on the plate, a zero stays the
  thin tile, and the number under each tower carries the value (UX-A4). Reasoning:
  `products/tracker18/docs/trail/uxd/self_answer-1.md` § 2.4.

### 2.5 The unreadable-data page shows no pause control and no theme control
- **Drafted into the UXD:** the page that replaces every page when the saved data cannot be read
  (UX-S9) carries no motion that runs past five seconds. It shows neither display control, follows
  the machine's light or dark setting, and honours reduced motion (UX-F11).
- **Rationale:** The theme pick and the pause setting are kept in the saved data (PRD § Data &
  Privacy). tracker17's rule, which tracker18 keeps, is never to write to saved data it could not
  read. So a pick made on that page would have nowhere to be kept. With no long motion on the page,
  the instance's pause limit, `motion-can-pause`, asks for nothing there.
- **If overridden:** UX-S9 shows both controls, working for the open page only and saving nothing.
  Each then has to say in words that the choice is not kept, and UX-S11's states grow by that case.
- **The SRS reads differently, whichever you pick.** The settled SRS asks for both controls on every
  screen (FR-48, FR-59) and on every page (§ 5.1). Confirming this item
  leaves those requirements naming one page the UXD does not give them. Its seat, the CTO, would need
  to narrow them through the SRS's own companion file. Overriding asks the SRS to say that the
  choices on that page are not saved.
- **Confirm or override:** confirm, with two additions. The SRS change is carried in
  `products/tracker18/docs/SRS_open_issues.md` § 2.1, which asks the CTO to except this page from
  FR-48, FR-57, FR-59, § 5.1 and AC-25 and to add a check for it. And if the design language puts the
  drifting background on this page, its lights hold still there. Reasoning:
  `products/tracker18/docs/trail/uxd/self_answer-1.md` § 2.5.

### 2.6 The display controls are in view on every page, and last in the keyboard order
- **Drafted into the UXD:** the pause control and the theme control sit together on every page but
  UX-S9. They are in view when the page opens, never cover content or a focused control, and come
  last in the keyboard order, after the page's own content (UX-I14, § 4).
- **Rationale:** PRD § UX Notes says the surface "must never make" moving a task, seeing what is
  overdue or narrowing a list "take longer". Two controls placed first in the keyboard order would add
  two Tab steps to each of those paths. "A visible control" (PRD § Core Features) rules out tucking
  them away. Where on screen they sit is the design language's call.
- **If overridden:** if they come first in the keyboard order, the three effortless actions each take
  two more Tab steps by keyboard than in tracker17, and UX-I14 and RN-6 change. If they sit only at
  the end of each page, a long board hides them until the operator scrolls, and UX-I14's "in view
  when the page opens" goes.
- **Confirm or override:** confirm, with one addition. The controls come last in the page's own
  order, so the order assistive technology reads and the Tab order agree, with no override of the
  Tab order. Wherever `DESIGN.md` puts them on screen, they are never fixed over content or a focused
  control, at 400% zoom included (UX-A7, UX-A8). Reasoning:
  `products/tracker18/docs/trail/uxd/self_answer-1.md` § 2.6.

## 3. Raised from downstream — an item from a seat that did not write the UXD

None.
