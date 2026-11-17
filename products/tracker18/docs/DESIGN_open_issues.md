# DESIGN open issues — tracker18

> Companion to `DESIGN.md`. The CDO authored the design language non-interactively; this file
> holds the calls it made and wants your sign-off on — each with the reason behind it, and what
> moves underneath it if you override — plus the few things it genuinely could not settle, and,
> when a design run has produced output for this product, the pointer to it.
> **Answer inline** — fill each **Answer** / **Confirm-or-override** slot — **commit this file**, then
> re-run `product-design`. It folds your answers into `DESIGN.md` and drops the resolved
> items. When nothing is left open, `product-design` **deletes this file**: no file = the
> design language is done.
>
> **Commit before re-running.** The run that finishes a round removes this file, and git
> refuses to remove a file with uncommitted edits in it — so an uncommitted answer stops
> that run before it can commit anything, and the round's work is left on the floor.
>
> Your answers are never thrown away. Each time the CDO folds them in, it first copies this
> file whole to `docs/trail/design/` — so what you decided, and why, stays readable and citable
> for good.
>
> **§ 3 is not the CDO asking.** The design language is read by everything built after it, and a
> seat downstream can find a rule missing that the authoring run had no occasion to write. That item
> lands in § 3 and is folded by the same run.

---

## 1. Open issues

None. The design system supplies every colour, type family, spacing step, radius, depth and motion
value, and the UXD, PRD and SRS agree with each other on everything this document rules on. The
calls below are the places where the CDO chose between readings, or departed from the design
system's previews.

## 2. Choices to confirm

### 2.1 The stage is a floor one window tall plus an angle each slab carries, not one tilted plane
- **Drafted into DESIGN.md:** § Elevation & Depth, "The stage is a floor and an angle". The floor is
  a 3D scene one window tall, behind the lanes and kept in view while the board scrolls. It is tilted
  at `tilt-rest`, sways slowly, and turns toward the pointer. Each slab rests at the same angle on its
  own, follows the pointer's turn, and does not follow the sway. In the one-column layout both
  flatten to 0. RN-4.
- **Grounds:** a board holds up to 1,000 tasks. Tilting the whole board as one plane, as the design
  system's Stage preview does with a short scene, distorts text further down the page: about 3,000px
  from the plane's axis it is drawn at two thirds of its size on one side and twice its size on the
  other. UXD § 9 requires text at rest to be readable. Keeping the sway off the slabs also keeps the
  overdue breath the one long motion in front of a board (UX-I15). This is the aesthetic risk I want
  explicit cover for: it is the design system's signature scene, rebuilt so it works at any length.
- **If overridden:** the board becomes one tilted plane, as the preview draws it. Then the board
  needs a height limit and its own scroll area to keep text readable, which changes UX-S4's "one page,
  no pagination" in practice, and the sway moves the text. § Elevation & Depth, § Motion's sway row
  and RN-4 change.
- **Confirm or override:** <"confirm", or "override: <what to do instead>">

### 2.2 Slabs carry no flare: forward moves are a quiet move button, and the cancel move is a danger button
- **Drafted into DESIGN.md:** § Colors, flare's first rule; § Components, "The move buttons on a
  slab"; the `button-move` and `button-move-cancel` tokens. Flare fills one control per view, which
  on a board is the add-task button. A forward move is `{colors.surface-3}` with `{colors.ink}` text.
  A move to `cancelled` is the danger kind, alarm on the slab. RN-5.
- **Grounds:** the design system's Button rule says "One primary button per view. It is the only
  flare fill on the screen". Its TaskSlab and LaneMove previews break that rule, because each shows
  one slab alone with a flare button on it. A board of fifty tasks would carry fifty lead buttons. A
  move to `cancelled` cannot be undone (UX-F4, carried from tracker17), so it takes the danger kind.
- **If overridden:** every forward move is a flare button, as in the previews. Then the add-task
  button is no longer the one lead control on a board, and § Colors needs a second rule for where
  flare may repeat. The cancel move's style is a separate question you can answer on its own.
- **Confirm or override:** <"confirm", or "override: <what to do instead>">

### 2.3 State colours mean only their state: priority takes none, and the three uncoloured towers are ink-muted
- **Drafted into DESIGN.md:** § Colors, "A state colour means its state, and nothing else". Priority
  words are `{colors.ink}`, bold for high and critical, and never wait or alarm. § Components, the
  towers: `todo`, `cancelled` and due today take `{colors.ink-muted}` (`tower-neutral`). RN-7.
- **Grounds:** the TaskSlab preview colours "high" in wait and "critical" in alarm, while the design
  system's colour table gives alarm to overdue and wait to in progress. A critical task that is not
  overdue would read as overdue at a glance. Your PRD answer already found that preview tying the
  breathing border to "critical" in error (`products/tracker18/docs/trail/prd/cycle-3.md` § 2.1). For
  the towers, the UXD left the colour to this document (UX-F6). `ink-muted` is the design system's
  colour for the `todo` ring. It is neither a state colour nor an accent, and it holds at least 6.5:1
  against the ground in both themes.
- **If overridden:** for priority, high and critical take a colour. It cannot be a state colour or
  an accent under UX-F6's rule, so it would need a new token. For the towers, name the colour, and it
  is checked against the same rule.
- **Confirm or override:** <"confirm", or "override: <what to do instead>">

### 2.4 The display controls are last in the page's source and drawn at the right end of the header row
- **Drafted into DESIGN.md:** § Layout, "The page". The pause and theme controls come last in the
  page's source, so Tab and assistive technology reach them after the content. They are drawn in the
  header's grid area, at the top right of every page. They are not fixed or sticky, and they scroll
  away with the header. When the header cannot fit them on its row, they drop to a row of their own
  under it. RN-8.
- **Grounds:** UX-I14 asks for three things together: in view when the page opens, last in the
  reading and Tab order with no override, and never fixed over content at any zoom. The top of the
  page is the one place in view on every page when it opens, and a grid placement is the one way to
  put a source-last element there without fixing it. The cost is that a keyboard user's focus jumps
  from the end of the content back to the top. WCAG 2.2's focus-order criterion allows it when the
  order keeps its meaning.
- **If overridden:** the controls sit at the end of the page, where they also sit in the source.
  Then on a long board they are out of view when the page opens, and UX-I14's "in view when the page
  opens" would need the UXD to change.
- **Confirm or override:** <"confirm", or "override: <what to do instead>">

### 2.5 The ambient ground appears only in invitation panels, Not found and the unreadable-data page
- **Drafted into DESIGN.md:** § Layout, "Where the ambient ground goes". It fills the glass panel of
  the first-run state on Projects, a project's "no tasks yet" state and All tasks' "no tasks anywhere"
  state, held to the panel's own box with the form outside it. It fills the whole of the Not found
  page and the unreadable-data page, and holds still on the latter. It is never behind a board, a
  list, a form, a comment or a filter. RN-12.
- **Grounds:** UXD § 9 keeps it from behind a form or a long list, and the design system says it is
  "for sparse screens". These are tracker18's sparse places. The design system's other uses, a
  sign-in screen and a hero, do not exist in tracker18. UX-F11 holds its lights still on the
  unreadable-data page.
- **If overridden:** name where it should appear or not appear. Anywhere it is added, it must stay
  out from behind a form or a long list (UXD § 9), and the pause control stills it. The no-match
  state is the obvious candidate to add, and I left it out so that "nothing here yet" and "your
  filter matched nothing" look different.
- **Confirm or override:** <"confirm", or "override: <what to do instead>">

### 2.6 Four lanes side by side from a 1040px board width, one stacked column below
- **Drafted into DESIGN.md:** § Layout, "The board". The board is one list of slabs in its sort,
  placed into four equal lanes by status when it is at least 1040px wide. Below that the lanes stack
  in workflow order, using CSS `order`, and the stage flattens. Rows across lanes share a height in
  the four-lane layout. Reading pages hold to a 720px column. RN-13.
- **Grounds:** a lane must fit a slab's title, its attribute line and two 44px move buttons side by
  side. At 1040px a lane is 242px wide. A 1280px window gives a 1184px board, so four lanes hold up
  to about 113% zoom. The shared row height is the cost of keeping the page's source in sort order
  (UX-I6) without a script that places each slab by hand: a short slab leaves space under it.
- **If overridden:** name the width, or ask for a two-by-two layout between four lanes and one. A
  two-by-two layout puts `done` beside `todo` in reading position, which is why I did not draft it.
  Removing the shared row height needs a script to place slabs, which the SDD would have to
  carry.
- **Confirm or override:** <"confirm", or "override: <what to do instead>">

## 3. Raised from downstream — an item from a seat that did not write the design language

None.
