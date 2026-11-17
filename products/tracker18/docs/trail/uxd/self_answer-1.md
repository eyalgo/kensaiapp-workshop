# Self-answer report — UXD.md

## Header

- **Companion:** products/tracker18/docs/UXD_open_issues.md
- **Document:** products/tracker18/docs/UXD.md
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-17
- **Sources re-read:**
  - W3C, Understanding SC 2.2.2 Pause, Stop, Hide
    (`https://www.w3.org/WAI/WCAG22/Understanding/pause-stop-hide.html`): the criterion asks for a
    way to pause, stop or hide moving content only where it "starts automatically", "lasts more than
    five seconds" and "is presented in parallel with other content". Content that lasts five seconds
    or less is outside it. The page gives no rule for where the pause control sits or where it falls
    in the keyboard order. It asks only that the control not "tie up the user or the focus". § 2.5
    and § 2.6 rest on this.
  - W3C, Understanding SC 2.4.3 Focus Order
    (`https://www.w3.org/WAI/WCAG22/Understanding/focus-order.html`): focus must move "in an order
    that preserves meaning and operability", and "does not necessarily need to follow the visual
    layout". The page says focus order should generally reinforce the reading order, though the
    criterion does not require it. Its passing example is navigation placed after the main content
    in the page's source and drawn elsewhere, with no tab-order override. Its failing example is a
    form whose tab order skips between sections. § 2.3 and § 2.6 rest on this.

## Items worked

### 2.1 — tracker18 carries tracker17's UXD at version 12, and states only what changes

- **Bucket:** 2. Choices to confirm — the CDO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** The draft holds, for the reason it gives. PRD § UX Notes keeps tracker17's experience and
  changes only its look and motion. tracker17's UXD is where that experience is defined, and it runs
  to 1,041 lines of answered rounds. A copy would be a second home for each of those decisions, free
  to drift. The PRD made the same call for tracker17's PRD and the owner confirmed it
  (`products/tracker18/docs/trail/prd/cycle-2.md` § 2.1). The SRS made it for tracker17's SRS, and the
  owner confirmed that too (SRS RN-1). Carrying the UXD the same way keeps all three documents built
  alike, so a reader can lay each beside its tracker17 counterpart, which is what PRD § Why This asks
  for. tracker17's UXD is Settled at version 12 and has no open companion beside it, so the pin names
  a version that is not moving.

  The addition covers what happens if tracker17's UXD ever changes. § 0 takes each entry "as that
  document states it at version 12", which pins the version, but it never says what a later version
  does. The PRD states it for its own pin: "A later change to tracker17's PRD reaches tracker18 only
  when this document says so" (PRD § Core Features). § 0 should carry the same sentence for
  tracker17's UXD. Without it, a reader who finds tracker17's UXD at version 13 cannot tell whether
  tracker18 moved with it.

  I was not close to overriding. Restating every carried entry would change no experience, by the
  item's own account. It would only add the copy the PRD and the SRS each chose not to make.

### 2.2 — The Design Read and the four dials

- **Bucket:** 2. Choices to confirm — the CDO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed
- **Why:** Each value holds for the reason the draft gives, and the design system says the same
  thing in its own words.

  - **MOTION 9.** The design system's fourth rule is "Loud at the moments, calm in between", with
    reading and typing kept still (design system `README.md`, § The idea in four rules). A 10 would
    move the surfaces the operator reads and types on. That breaks the rule and PRD § UX Notes,
    "Motion never holds the operator back". This instance asks its products to go "as far as Claude
    design takes them" (`kensaiapp.md` § What this is about). Claude design's own system stops here,
    so 9 is as far as it goes.
  - **DENSITY 4.** A slab is a card with thickness (2 to 10 pixels by priority) and room around it to
    lift toward the reader (design system `README.md` § Depth). That takes more room than tracker17's
    table row, which sat at 6. UX-S4 still puts every attribute on the slab, at rest.
  - **VARIANCE 6.** The stage is tilted and the slabs sit at different depths. The lanes, pages and
    areas stay tracker17's, so the operator never hunts for a control.
  - **TYPOGRAPHY 7.** The display family, Unbounded, is "wide and heavy" and used for titles. The body
    family, Manrope, is for "everything you read" (design system `README.md` § Type). So headings
    carry character and reading text stays plain.

  The dials are a taste call, so I checked whether the owner had kept it for themselves. They have
  not. The owner's own taste is the "Shows the design" bar, which they judge as pass or fail at the
  end (PRD § Success Metrics). The dial values are the UXD's to set, and this run sits in the UXD's
  seat. If the owner tries the product and wants more drama, MOTION and VARIANCE are the dials to
  turn. The item's own "If overridden" says what each change would reach.

### 2.3 — A project's tasks show as a board of four status lanes, sorted within each lane

- **Bucket:** 2. Choices to confirm — the CDO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** The board holds. The PRD names "a task travelling to its new status" as a move that still
  plays while paused (PRD § Core Features, "A control that pauses motion"). That only means something
  if each status has a place on screen. The design system calls the travel between lanes its
  "signature motion" (`components/LaneMove/README.md`), and its second rule says "A task that changes
  lane travels there" (`README.md`). Without lanes, the PRD's own example of a move would point at
  nothing. The board also makes overdue work easier to see, which PRD § UX Notes allows ("The
  surface may make each of them more visible"). tracker17's default due-date sort lets a `done` or
  `cancelled` task with an earlier due date sit above the overdue ones (tracker17's UX-F5). On the
  board, closed tasks sit in their own lanes, so overdue tasks rise to the top of `todo` and
  `in-progress`. Sorting within a lane loses no choice the operator has. tracker17 sorts by due date,
  priority, created time or title, never by status (tracker17's PRD § Core Features, Sorting).

  **The addition is the keyboard order, and the draft does not reach it.** Carried UX-I6 has Tab move
  "in reading order", and a board of four columns reads one lane at a time. In that order, an
  `in-progress` task sits behind every slab in the `todo` lane. Take a `todo` task due next month and
  an `in-progress` task due tomorrow. In tracker17's list, sorted by due date, the `in-progress` task
  comes first. On a board read lane by lane, Tab first passes the `todo` slab's title and its two
  move buttons (`todo` moves to `in-progress` or `cancelled`). That is three more presses to move the
  `in-progress` task than tracker17 takes. FR-56 forbids exactly that, as the owner confirmed it:
  inputs are counted by keyboard alone as well as by pointer, and tracker18 takes no more than
  tracker17 on either path (`products/tracker18/docs/trail/srs/cycle-1.md` § 2.9, checked by the
  owner's run-through in AC-30).

  So the board's keyboard order, and the order assistive technology reads it in, is the board's sort
  across all four lanes. That is the same sequence of tasks tracker17's list has, with the same
  controls on each. Every task's moves are then the same number of presses from the page open as in
  tracker17, for every task the owner might pick. The lanes add no Tab stop of their own. A focused
  slab rises and turns flat to the reader (UX-A8), so a sighted keyboard user sees focus cross from
  one lane to another. Each slab carries its status word, so a screen reader user hears what tracker17
  read out: each task with its status, in the chosen order. For them the board is tracker17's list,
  which is what "only the look and motion change" asks for. At 400% zoom the lanes stack (UX-A7), and
  the browser scrolls each focused slab into view as focus moves between stacked lanes.

  This order rests on WCAG 2.2's SC 2.4.3, which I re-read at the source. Focus must move "in an order
  that preserves meaning and operability" and "does not necessarily need to follow the visual
  layout". The sort is the order the operator chose, so it carries meaning. I was close to keeping
  lane-by-lane order. The same page says focus order should generally follow the reading order, and
  its failing example is a form whose Tab order skips between sections. What tipped it is that
  lane-by-lane order breaks FR-56 for any board whose `todo` lane is not empty, and FR-56 is the
  owner's own measure. If the owner would rather keep lane-by-lane order, FR-56 has to change first,
  and that is the SRS's change, not this document's.

  The `product-uxd` run that folds this states the order under UX-S4 and UX-F5. It also says under
  UX-I6 that a board's reading order is its sort. `DESIGN.md` and the SDD then decide how the page is
  built to keep that order.

### 2.4 — Six summary counts stand as towers on one turning plate

- **Bucket:** 2. Choices to confirm — the CDO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** The choice of six holds. The design system's towers take "up to six counts"
  (`components/Tower/README.md`). The four statuses, overdue, and due today make six. Due today
  stands directly after overdue, as tracker17's UX-F6 sets it. The links match tracker17's: status
  and overdue link to the filtered board, and due today does not, because no filter gives the same
  number (tracker17's UX-F6). One plate also keeps the design system's rule of "One loop per view in
  the foreground" (`README.md` § Motion, rule 4). A summary has no board, so no overdue border runs
  there, and the turning plate is that page's one loop.

  **One argument in the item does not hold as written, and the conclusion stands anyway.** The
  "If overridden" says a priority plate would need its own words for its colours, "because priorities
  have no state colour in the design system". That is true, but it is just as true of three of the six
  towers chosen. The design system has three state colours. `go` is for done, `wait` for in progress
  and `alarm` for overdue. Its accents "never mean a state" (`README.md` § Colour). `todo`,
  `cancelled` and due today have none. The real reasons to keep priorities off the plate are the
  six-count limit and the one-loop rule, not colour.

  Two additions follow, and the draft leaves both open.

  - **Colour.** The tower component expects "each [count] with its word and its state colour". The
    `todo`, `cancelled` and due-today towers take no state colour and no accent, so no tower's colour
    claims a meaning it does not have. Due today in particular never takes `alarm`, because a task due
    today is not overdue (tracker17's UX-F6). Which colour they do take is `DESIGN.md`'s to choose.
    The word under each tower carries what it counts (UX-A4).
  - **Height.** "As tall as its count" needs a scale once counts differ widely. Take 400 `done` tasks
    and 1 overdue. Heights scale to the largest of the six counts on the plate, so the tallest fills
    the plate's height and a zero stays the thin tile. The number under each tower carries the
    value. Its height is never the only way to read it (UX-A4).

  I was not close to overriding. A second plate would add a second loop in front of the page, which
  the design system's own rule rules out.

### 2.5 — The unreadable-data page shows no pause control and no theme control

- **Bucket:** 2. Choices to confirm — the CDO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** The draft holds, and a reason it did not give makes it stronger. The display choices are
  kept in the saved data (SRS DR-7). On this page the saved data cannot be read, and tracker17's rule,
  which tracker18 keeps, is never to write to data it could not read (tracker17's UX-F11, SRS AC-7).
  So a pick made here has nowhere to go. The reason the draft did not give is that a broken display
  choice is itself one of the ways the data becomes unreadable (SRS DR-8). So the saved pick cannot
  even be trusted to show. Following the machine's light or dark setting and its reduced-motion
  setting is the only choice this page can rest on.

  The pause control's absence holds at the source. WCAG 2.2's SC 2.2.2 asks for a way to pause only
  motion that starts on its own, lasts more than five seconds and sits beside other content. Motion
  of five seconds or less is outside it (re-read at the W3C page in the Header). The instance's limit
  `motion-can-pause` reaches only "every screen with motion that runs past five seconds"
  (`system/experience/visual_restrictions.md`). This page has no such motion, so nothing asks for the
  control.

  The override would be worse on its own terms. Controls that work "for the open page only" break
  FR-52 and FR-59, which say a choice holds across page loads. They also add words to a page whose
  whole job is to say one thing plainly (tracker17's UX-S9). So the SRS needs a change whichever way
  this goes, and confirming needs the smaller one.

  **Additions.**

  - **The SRS is told.** The settled SRS asks for both controls on every screen and every page
    (FR-48, FR-57, FR-59, § 5.1, AC-25). This document cannot change that. So this run opened
    `products/tracker18/docs/SRS_open_issues.md` § 2.1, asking the CTO to except this one page and
    to add a check for it. The SRS's own open question on which screens "every screen" covers
    already leaves the list of screens to the UXD.
  - **The drifting background stays still here.** The design system suggests its ambient ground,
    Aurora, for sparse screens, and this page is one (`components/Aurora/README.md`). Its lights drift
    for far longer than five seconds. If `DESIGN.md` puts Aurora on this page, its lights hold still,
    as they do under reduced motion. Otherwise the page would gain the long motion this answer says
    it does not have.

  The other failure paths hold. An operator who had paused motion meets only moves of five seconds
  or less here, the ones the pause lets play everywhere else. An operator who had picked a theme sees
  the machine's theme. That is the honest result when the pick cannot be read, and the page is
  replaced by the real tracker once the data is set aside (tracker17's UX-F11).

### 2.6 — The display controls are in view on every page, and last in the keyboard order

- **Bucket:** 2. Choices to confirm — the CDO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** The draft holds, for the reason it gives. FR-56, as the owner confirmed it, counts Tab
  presses: no control tracker18 adds may add an input to the three effortless actions
  (`products/tracker18/docs/trail/srs/cycle-1.md` § 2.9). Two controls placed before the content
  would add two presses to every one of them. "A visible control" (PRD § Core Features) rules out
  tucking them into a menu. Neither WCAG criterion puts them earlier. SC 2.2.2 sets no place for a
  pause control, and asks only that it not tie up the user or the focus. SC 2.4.3 allows a focus
  order that differs from the visual layout where meaning is kept (both re-read at the W3C pages in
  the Header). This answer and § 2.3 were decided together. Both keep FR-56's count, one for the
  board and one for the controls around it.

  **The addition is how "last" is reached, and the draft does not say.** SC 2.4.3's own passing
  example puts navigation after the main content in the page's source, and draws it elsewhere, with
  no tab-order override. The same page warns that not every way of moving things on screen passes.
  So the controls come last in the page's own order. The order assistive technology reads and the
  Tab order then agree, and no override of the Tab order puts them there.

  A second case the draft leaves open is zoom. "In view when the page opens" tempts a design to fix
  the controls to a corner of the window. At 400% zoom (UX-A7), a fixed group can cover content or a
  focused control as the page scrolls. UX-I14 forbids the first, and UX-A8 and SC 2.4.11 forbid the
  second. So wherever `DESIGN.md` puts them, they are never fixed over content, at any zoom.

  I was not close to overriding. Placing them first costs every keyboard path two presses, which
  FR-56 rules out. Placing them only at the foot of the page hides them on a long board, which "a
  visible control" rules out.

## Left for the owner

None this run.

## Skipped

None this run.

## Companions opened

- **products/tracker18/docs/SRS_open_issues.md** — **opened** — companion to `SRS.md`, landed in
  commit `717ed6a`

## Launchers owed

- **products/tracker18/docs/UXD.md** — `<CORE>/launchers/skill/launcher.sh product-uxd tracker18`
- **products/tracker18/docs/SRS.md** — `<CORE>/launchers/companion-self-answer/launcher.sh tracker18 SRS`
