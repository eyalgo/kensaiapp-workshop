# Self-answer report — DESIGN.md

## Header

- **Companion:** products/tracker18/docs/DESIGN_open_issues.md
- **Document:** products/tracker18/docs/DESIGN.md
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-17
- **Sources re-read:**
  - W3C, Understanding SC 2.4.3 Focus Order
    (`https://www.w3.org/WAI/WCAG22/Understanding/focus-order.html`): focus must move "in an order
    that preserves meaning and operability", and "does not necessarily need to follow the visual
    layout". Its passing example is a page whose navigation comes after the main content in the
    HTML and is drawn elsewhere. The page also says "it is not necessarily true that all CSS
    positioning would" pass. It says nothing about focus moving from the end of the content back to
    the top. § 2.4 rests on this.

## Items worked

### 2.1 — The stage is a floor one window tall plus an angle each slab carries, not one tilted plane

- **Bucket:** 2. Choices to confirm
- **Verdict:** confirmed with addition
- **Why:** The draft holds, for the reason it gives. I checked its numbers. A plane tilted 14 degrees
  moves a point 3,000px from its axis about 726px toward or away from the reader (3,000 × sin 14°).
  Under a 1,400px perspective that draws it at 1,400 / 674, about 2.1 times its size, on one side, and
  at 1,400 / 2,126, about 0.66, on the other. That is "twice" and "two thirds", as the item says. A
  board can hold 1,000 tasks (SRS NFR-1, carried), so a single plane under it would break UXD § 9,
  "text at rest is readable". A slab tilted about its own centre is only about 150px tall, and its
  worst point is drawn about 1.3 percent larger, which nobody sees. Keeping the sway off the slabs
  also keeps UX-I15's rule that the overdue breath is the one long motion in front of a board.

  **The addition: the pointer's turn must stay inside the text angle rule.** The draft has each slab
  "follow the pointer's turn". The design system's Stage preview turns its angle between 9 and 19
  degrees as the pointer moves (`rotateX(14 - ny × 10)`, `components/Stage/preview.html`), and its sway
  goes to 17. If the slabs copy that turn, slab text sits at up to 19 degrees while the pointer is over
  the board. DESIGN.md's own § Typography says text sits "at the stage's resting angle, never
  steeper", and § Do's and Don'ts says the same. The design system's own rule is "Text never rests
  beyond `tilt-rest`" (`README.md`). So the slabs may turn toward the pointer, flatter or sideways,
  but never further from flat than `tilt-rest`. The floor carries no text and may turn the full
  `tilt-reach`.

  Failure paths. Reduced motion: no turn at all, and the floor and slabs rest at `tilt-rest` (§ Motion,
  already stated). Paused: the sway stills, and the pointer turn still plays, because it stops when
  the pointer stops (§ Motion, "Pointer-driven motion is not a long motion"). A slab under the pointer
  turns flat to the reader, so its 44px buttons are pressed at full size, well above UX-A6's 24px
  floor. The one-column layout flattens everything to 0.

  I was not close to overriding. The override would bring back the distortion the draft measured, or
  a scroll area that changes UX-S4's "one page, no pagination". Both cost more than the change to the
  design system's signature scene.

### 2.2 — Slabs carry no flare: forward moves are a quiet move button, and the cancel move is a danger button

- **Bucket:** 2. Choices to confirm
- **Verdict:** overridden
- **Why:** The item has two halves, both mine to answer, and I answered them separately, as the item
  allows. **The first half, no flare on a slab, is kept as drafted.** The design system's Button rule
  is "One primary button per view. It is the only `flare` fill on the screen"
  (`components/Button/README.md`). Its TaskSlab preview puts a flare "Start" button on every slab
  (`components/TaskSlab/preview.html`, the `.go` class), but that preview draws one slab alone. On a
  board of fifty tasks the rule and the preview cannot both hold, and the rule is the stated intent.

  **The second half, the cancel move at rest, is overridden.** The draft gives it the danger kind
  "because a move to `cancelled` cannot be undone". That reason does not hold by itself. A move to
  `done` cannot be undone either. Both are final, and nothing offers "Reopen" (tracker17's PRD,
  Status workflow; UX-I1). What really sets `cancelled` apart is tracker17's UX-I2: a move to
  `cancelled` takes "a second, confirming press", shown where the first press was made, and a move
  to `done` "takes effect on the first press" (tracker17's UXD, UX-F4 and UX-I2, carried). So the
  first press on the cancel button changes nothing. It opens a confirmation with a way to back out.
  The press that really cancels is the confirming control. That is where the danger kind belongs.

  Check against the rest of this document. The draft rejects fifty flare buttons because the
  add-task button "would stop standing out". The same reasoning applies to alarm. Every `todo` and
  `in-progress` slab carries a cancel move (tracker17's PRD: `todo` → `in-progress` or `cancelled`;
  `in-progress` → `done`, `cancelled` or back to `todo`). As drafted, then, every open slab would
  carry a 1px alarm border and alarm text at rest (§ Shapes, "A danger button's border is 1px
  `{colors.alarm}`"). On a board, alarm's own job is overdue: the slab's alarm border, its breath,
  the dot and the word (UX-I15). Seeing what is overdue is one of the PRD's effortless actions. A
  board covered in alarm-outlined buttons makes it harder, which is the same failure § 2.3 rules out
  for priority words in alarm. Keeping the cancel move quiet at rest leaves alarm to overdue on a
  board. It also keeps the warning where tracker17 puts it, in the confirmation sentence and its
  confirming control.

  What changes in DESIGN.md: § Components, "The move buttons on a slab" (the cancel move is
  `button-move` at rest, with `button-move-cancel-hover` on hover and focus, and its confirming
  control is `button-move-cancel`); § Colors, flare's first rule, unchanged; RN-5's second sentence.
  The tokens stay as they are, and only where `button-move-cancel` is used moves.

  Failure paths. Keyboard: a focused cancel move fills with alarm, one at a time, so a user moving
  by Tab still sees the warning before pressing. Reduced motion and paused: nothing here moves. A
  status filter that hides `cancelled`: the confirmation is the same, and only the slab's exit after
  it changes (UX-F4). The back-out control of the confirmation is `button-move`.

  What would have tipped me to confirm: if the owner wants the warning visible before the first
  press, on every slab, the draft gives exactly that. It costs alarm across the board.

### 2.3 — State colours mean only their state: priority takes none, and the three uncoloured towers are ink-muted

- **Bucket:** 2. Choices to confirm
- **Verdict:** confirmed
- **Why:** Both halves hold, for the reasons the draft gives, and I checked each one at its source.

  **Priority.** The TaskSlab preview colours "high" in wait and "critical" in alarm
  (`components/TaskSlab/preview.html`, `.high .prio{color:var(--wait)}` and
  `.crit .prio{color:var(--alarm)}`). The design system's own colour table gives `go`, `wait` and
  `alarm` to "Done, in progress, overdue. Always beside the word" (`README.md`, § Colour). So the
  preview breaks the table. A critical task that is not overdue would carry overdue's colour on its
  attribute line. The PRD's answered round already settled the same preview's breathing border on
  overdue rather than critical. I read that round, and it says so
  (`products/tracker18/docs/trail/prd/cycle-3.md` § 2.1). Priority is still shown twice without
  colour: by its word (UX-A4) and by the slab's thickness, 7px for high and 10px for critical
  (§ Elevation & Depth).

  **The towers.** UX-F6 says the three take "no state colour and no accent", and leaves the colour
  to this document. `ink-muted` is neither. I measured the draft's contrast claim with the WCAG 2.2
  relative-luminance formula. `ink-muted` against `void` is 9.40:1 in Night and 6.54:1 in Day.
  Against `surface-1`, the plate it actually stands on, it is 8.63:1 and 7.45:1. "At least 6.5:1"
  holds. The three towers share one colour and are told apart by the word and number under each,
  which is on screen from the first frame (UX-F6). The plate is decoration, hidden from assistive
  technology (UX-A13).

  Failure paths. A board with every task critical and none overdue shows no alarm on it, which is
  correct. A summary of all zeros shows three muted tiles and three coloured ones, each with its
  word. A due-today count never takes alarm, as UX-F6 requires.

  Decided together with § 2.2. Its reason for keeping the cancel move quiet at rest is this item's
  reason applied to a button. The two answers agree.

  I was not close to overriding. An override needs a new colour that is neither a state colour nor
  an accent, which the design system does not have.

### 2.4 — The display controls are last in the page's source and drawn at the right end of the header row

- **Bucket:** 2. Choices to confirm
- **Verdict:** confirmed with addition
- **Why:** The draft holds, for the reason it gives. UX-I14 asks for three things together: in view
  when the page opens, last in the reading and Tab order with nothing overriding it, and never fixed
  over content at any zoom. A control that is not fixed can only be in view at the start of every
  page if it sits at the top. Being last in the source and drawn at the top takes a grid placement:
  the page's header, content and controls are siblings in one grid, and the controls take a cell in
  the header's row. I re-read WCAG 2.2's focus-order criterion at its source. Focus must move "in an
  order that preserves meaning and operability" and "does not necessarily need to follow the visual
  layout". Its own passing example is navigation that comes after the main content in the HTML and
  is drawn elsewhere, which is this design's shape. The page also warns that not every CSS placement
  passes. This one does, because the controls change nothing about the meaning of the content before
  them, and they are reached once, at the end.

  **The addition is the stale case: a page that opens somewhere other than its top.** The browser
  keeps the scroll position on Back, Forward and reload. A long board reopened that way opens below
  the header, and the controls are out of view. UX-I14 cannot be met there by any placement that is
  not fixed, and fixed placement is ruled out. Forcing a scroll to the top would break what UXD § 4
  requires, that the browser's back, forward and reload work on every page. So DESIGN.md should say
  what the draft only implies: "in view when the page opens" is met at the page's top, and the
  browser's restored position is left alone. I did not raise this on the UXD. Its two requirements
  agree once "opens" is read this way, and the UXD has no open companion. Reopening a settled
  document for a reading the design language can record is not worth a cycle.

  **A citation to correct in the same fold.** RN-8 says "the UXD's answered round accepted the same
  kind of jump between stacked lanes", and cites `products/tracker18/docs/trail/uxd/cycle-1.md`
  § 2.6. That section is the display controls item. The lanes' keyboard order, with focus crossing
  from one lane to another, was settled in § 2.3 of the same file. I read both. The jump claim is
  true, but its source is § 2.3.

  Failure paths. 400% zoom: the header wraps, the controls drop to a row of their own under it, and
  they are still not fixed (§ Layout). The unreadable-data page has no controls (UX-F11). A failed
  save on a control shows UX-I5's message, and nothing about the placement changes.

  I was not close to overriding. The override puts the controls at the foot of the page, out of view
  on any long board, which the item says would need a UXD change.

### 2.5 — The ambient ground appears only in invitation panels, Not found and the unreadable-data page

- **Bucket:** 2. Choices to confirm
- **Verdict:** confirmed with addition
- **Why:** The list of places holds, and the ground stays off the no-match state for the reason the
  draft gives: "nothing here yet" and "your filter matched nothing" should look different. But the
  argument leaves out one of the design system's uses, and the list leaves two cases unstated.

  **The reason that was missing.** The draft says the design system's "other uses" are "a sign-in
  screen and a hero". The design system says: "Use Aurora for empty states, the sign-in screen, a
  hero, and behind a stage" (`components/Aurora/README.md`). "Behind a stage" is left out of the
  draft's account. Leaving it out is right: a board is a long list of up to 1,000 slabs with a filter
  form above it, so UXD § 9 rules it out. The same README also says "Do not put Aurora behind a
  dense list or a form", which contradicts its own "behind a stage" once the stage holds a real
  board. RN-12 should say this, or a later reader who finds "behind a stage" in the design system
  will think it was missed.

  **Addition one: whole-page use and the header's text.** The draft fills "the whole of" Not found and
  the unreadable-data page. Not found carries the header, which UXD § 4 puts on every page, and the
  display controls (UX-S11, on every page but UX-S9). The UXD does not say whether the
  unreadable-data page keeps the header, so the addition covers it only where it does. Their text is set on the plain ground (`header-link`
  and `wordmark` are `{colors.ink}` on `{colors.void}`). With the lights behind them it would sit
  over pink, cyan and orange light, and UX-A12 needs it measured at every moment, in both themes.
  The simple answer is to keep that text off the lights: the ground fills the page below the header,
  and the only text over it is on glass, which § Colors already sets in `{colors.ink}` for this
  reason. On the unreadable-data page the lights hold still (UX-F11), which helps but does not
  remove the measurement.

  **Addition two: the summary's empty state.** UX-S5's empty state is "every count shows 0, each
  tower as a thin tile, with the invitation to add a first task". That is an invitation, so a reader
  applying "invitation-shaped place" could add the ground there. The draft's "only in" list leaves it
  out, which is right: the tower plate is the page's content, and its turn is already the one long
  motion in front of it. Lights behind it would put a second loop on a screen whose plate is meant to
  carry the depth. Naming the case keeps the next run from adding it.

  Failure paths. Paused or reduced motion: the lights rest (§ Motion, long-motion table). A first-run
  Projects page at 400% zoom: the panel and the create form stack, and the form stays outside the
  panel's box, so the ground is still never behind it.

  I was not close to overriding. Each place on the list is a sparse one, and each place left off has
  a list, a form or a plate in front of it.

### 2.6 — Four lanes side by side from a 1040px board width, one stacked column below

- **Bucket:** 2. Choices to confirm
- **Verdict:** confirmed with addition
- **Why:** The breakpoint and the layout hold, but one of the reasons the draft gives for 1040px is
  wrong, and correcting it adds a rule the slab needs.

  **The arithmetic I checked.** Four lanes at 1040px with three 24px gaps are (1040 − 72) / 4 = 242px
  each. A 1280px window minus two 48px gutters leaves 1184px, so four lanes hold until the window is
  about 1,136 CSS pixels wide, about 113% zoom. Browsers step from 110% to 125%, so four lanes hold at
  110% and stack at 125%. All of that matches the item.

  **The reason that does not hold.** The draft says a lane must fit "two 44px move buttons side by
  side". tracker17's workflow gives a `todo` task two moves, to `in-progress` or `cancelled`, and an
  `in-progress` task three: `done`, `cancelled` or back to `todo` (tracker17's PRD, Status workflow,
  carried). tracker17 labels each button with the status it moves to (tracker17's `CONTENT.md`: "a
  move button whose visible label is `in-progress`"). tracker18's `CONTENT.md` is not written yet
  (UXD, Open Questions), so the words may change. With tracker17's words, a slab's inside at 1040px
  is 242px minus 16px padding on each side, 210px. Setting `button-sm` (Manrope 14px 700) at roughly
  8px a character, plus 16px padding on each side and a 1px border: "in-progress" and "cancelled" come
  to about 240px with the 8px gap, and "done", "cancelled" and "todo" to about 255px. Those widths are
  my estimate from the font's size, not a measurement in a browser. Either way, neither row fits. The
  attribute line has the same problem: a 32px status chip, the priority word, the assignee, and the
  due date with "Overdue" will not fit in 210px on one line, and § Layout calls it "one attribute
  line".

  **The addition.** Every row inside a slab wraps, and nothing shrinks below 44px or loses part of
  its word. The move buttons wrap onto a further row, and so does the attribute line. Wrapping is the
  better answer than a wider breakpoint. Lanes wide enough for three buttons in a row would need a
  board of about 4 × 289 + 72 = 1,228px, more than the 1184px a 1280px window gives at 100% zoom, so
  the four lanes would never show on the window this product is built for. The cost of wrapping is
  that an `in-progress` slab is taller. With rows shared across lanes, its row grows in all four lanes,
  which is the cost the draft already accepted.

  **The rest checks out.** The grid places each slab in its status's column, and `grid-auto-flow: row
  dense` fills each column from the top in source order, so the source order stays the board's sort
  (UX-I6). In one column, `order` stacks the lanes in workflow order without touching the source, and
  UX-I6 already says each focused slab is scrolled into view there. A two-by-two layout would put
  `done` beside `todo`, and the draft is right to leave it out.

  Failure paths. An empty lane keeps its `lane-empty` plate, so a column is never blank. A board of
  one slab in each lane has four rows' worth of nothing below, which is correct. A long title wraps
  at any character, as § Typography sets for page titles. The slab title should do the same, and the
  wrap rule above covers it.

  I was not close to overriding. Both alternatives in the item cost more: a different width loses
  four lanes on a 1280px window, and dropping the shared row height needs a script the SDD would
  carry.

## Left for the owner

None this run.

## Skipped

None this run. Every item in § 2 was open, and § 1 and § 3 hold no items.

## Companions opened

None this run.

## Launchers owed

- **products/tracker18/docs/DESIGN.md** — `<CORE>/launchers/skill/launcher.sh product-design tracker18`
