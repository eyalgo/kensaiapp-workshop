---
version: alpha
name: tracker18
description: The design language of tracker18's browser surface, Night and Day, built on the tracker18 design system.
colors:
  primary: "#ff5a36"
  void: "#070b14"
  surface-1: "#0f1626"
  surface-2: "#18223a"
  surface-3: "#243152"
  line: "#5c6f9e"
  ink: "#f3f6ff"
  ink-muted: "#a8b3d1"
  flare: "#ff5a36"
  on-flare: "#160503"
  ion: "#2fe6ff"
  pulse: "#ff4fb0"
  on-accent: "#06101a"
  go: "#b6f24a"
  wait: "#ffc247"
  alarm: "#ff6b78"
typography:
  display-lg:
    fontFamily: Unbounded
    fontSize: 44px
    fontWeight: 700
    lineHeight: 1.0
    letterSpacing: -0.01em
  display-md:
    fontFamily: Unbounded
    fontSize: 26px
    fontWeight: 700
    lineHeight: 1.15
  title:
    fontFamily: Manrope
    fontSize: 19px
    fontWeight: 700
    lineHeight: 26px
  slab-title:
    fontFamily: Manrope
    fontSize: 17px
    fontWeight: 700
    lineHeight: 1.3
  body:
    fontFamily: Manrope
    fontSize: 16px
    fontWeight: 500
    lineHeight: 24px
  small:
    fontFamily: Manrope
    fontSize: 14px
    fontWeight: 600
    lineHeight: 20px
  button:
    fontFamily: Manrope
    fontSize: 16px
    fontWeight: 700
    lineHeight: 20px
  button-sm:
    fontFamily: Manrope
    fontSize: 14px
    fontWeight: 700
    lineHeight: 18px
  data-lg:
    fontFamily: JetBrains Mono
    fontSize: 40px
    fontWeight: 700
    lineHeight: 1.0
    fontFeature: '"tnum" 1'
  data-md:
    fontFamily: JetBrains Mono
    fontSize: 26px
    fontWeight: 700
    lineHeight: 1.0
    fontFeature: '"tnum" 1'
  data:
    fontFamily: JetBrains Mono
    fontSize: 14px
    fontWeight: 500
    lineHeight: 20px
    fontFeature: '"tnum" 1'
  meta:
    fontFamily: JetBrains Mono
    fontSize: 13px
    fontWeight: 500
    lineHeight: 18px
    fontFeature: '"tnum" 1'
  label:
    fontFamily: JetBrains Mono
    fontSize: 12px
    fontWeight: 700
    lineHeight: 16px
    letterSpacing: 0.1em
rounded:
  xs: 6px
  sm: 10px
  md: 16px
  lg: 28px
  pill: 999px
spacing:
  space-1: 4px
  space-2: 8px
  space-3: 12px
  space-4: 16px
  space-6: 24px
  space-8: 32px
  space-12: 48px
  space-16: 64px
components:
  page:
    backgroundColor: "{colors.void}"
    textColor: "{colors.ink}"
    typography: "{typography.body}"
    padding: "{spacing.space-12}"
  page-text-muted:
    backgroundColor: "{colors.void}"
    textColor: "{colors.ink-muted}"
    typography: "{typography.small}"
  page-title:
    backgroundColor: "{colors.void}"
    textColor: "{colors.ink}"
    typography: "{typography.display-lg}"
  section-heading:
    backgroundColor: "{colors.void}"
    textColor: "{colors.ink}"
    typography: "{typography.title}"
    padding: "{spacing.space-16}"
  wordmark:
    backgroundColor: "{colors.void}"
    textColor: "{colors.ink}"
    typography: "{typography.display-md}"
  header-link:
    backgroundColor: "{colors.void}"
    textColor: "{colors.ink}"
    typography: "{typography.button-sm}"
    height: 44px
    padding: "{spacing.space-3}"
  button-primary:
    backgroundColor: "{colors.primary}"
    textColor: "{colors.on-flare}"
    typography: "{typography.button}"
    rounded: "{rounded.sm}"
    height: 52px
    padding: "{spacing.space-6}"
  button-secondary:
    backgroundColor: "{colors.surface-2}"
    textColor: "{colors.ink}"
    typography: "{typography.button}"
    rounded: "{rounded.sm}"
    height: 52px
    padding: "{spacing.space-6}"
  button-danger:
    backgroundColor: "{colors.surface-2}"
    textColor: "{colors.alarm}"
    typography: "{typography.button}"
    rounded: "{rounded.sm}"
    height: 52px
    padding: "{spacing.space-6}"
  button-danger-hover:
    backgroundColor: "{colors.alarm}"
    textColor: "{colors.on-accent}"
  button-move:
    backgroundColor: "{colors.surface-3}"
    textColor: "{colors.ink}"
    typography: "{typography.button-sm}"
    rounded: "{rounded.sm}"
    height: 44px
    padding: "{spacing.space-4}"
  button-move-cancel:
    backgroundColor: "{colors.surface-2}"
    textColor: "{colors.alarm}"
    typography: "{typography.button-sm}"
    rounded: "{rounded.sm}"
    height: 44px
    padding: "{spacing.space-4}"
  button-move-cancel-hover:
    backgroundColor: "{colors.alarm}"
    textColor: "{colors.on-accent}"
  stage-floor:
    backgroundColor: "{colors.surface-1}"
    rounded: "{rounded.lg}"
    padding: "{spacing.space-6}"
  lane-header:
    backgroundColor: "{colors.surface-1}"
    textColor: "{colors.ink-muted}"
    typography: "{typography.label}"
    rounded: "{rounded.md}"
    padding: "{spacing.space-4}"
  lane-count:
    backgroundColor: "{colors.surface-1}"
    textColor: "{colors.ink}"
    typography: "{typography.data-md}"
  lane-empty:
    backgroundColor: "{colors.surface-1}"
    textColor: "{colors.ink-muted}"
    typography: "{typography.small}"
    rounded: "{rounded.md}"
    padding: "{spacing.space-4}"
  slab:
    backgroundColor: "{colors.surface-2}"
    textColor: "{colors.ink}"
    typography: "{typography.slab-title}"
    rounded: "{rounded.md}"
    padding: "{spacing.space-4}"
  slab-meta:
    backgroundColor: "{colors.surface-2}"
    textColor: "{colors.ink-muted}"
    typography: "{typography.meta}"
  slab-thickness:
    backgroundColor: "{colors.surface-3}"
  slab-overdue-word:
    backgroundColor: "{colors.surface-2}"
    textColor: "{colors.alarm}"
    typography: "{typography.meta}"
  slab-done-word:
    backgroundColor: "{colors.surface-2}"
    textColor: "{colors.go}"
    typography: "{typography.display-md}"
  status-chip:
    backgroundColor: "{colors.surface-1}"
    textColor: "{colors.ink}"
    typography: "{typography.label}"
    rounded: "{rounded.pill}"
    height: 32px
    padding: "{spacing.space-2}"
  task-label:
    backgroundColor: "{colors.surface-3}"
    textColor: "{colors.ink}"
    typography: "{typography.meta}"
    rounded: "{rounded.xs}"
    padding: "{spacing.space-1}"
  field:
    backgroundColor: "{colors.surface-1}"
    textColor: "{colors.ink}"
    typography: "{typography.body}"
    rounded: "{rounded.sm}"
    height: 52px
    padding: "{spacing.space-4}"
  field-frame:
    backgroundColor: "{colors.line}"
    rounded: "{rounded.sm}"
  field-label:
    backgroundColor: "{colors.void}"
    textColor: "{colors.ink-muted}"
    typography: "{typography.label}"
  field-label-focus:
    backgroundColor: "{colors.void}"
    textColor: "{colors.ion}"
    typography: "{typography.label}"
  error-message:
    backgroundColor: "{colors.void}"
    textColor: "{colors.alarm}"
    typography: "{typography.small}"
  confirmation-line:
    backgroundColor: "{colors.surface-1}"
    textColor: "{colors.ink}"
    typography: "{typography.body}"
    rounded: "{rounded.sm}"
    padding: "{spacing.space-3}"
  glass-sheet:
    backgroundColor: "{colors.surface-1}"
    textColor: "{colors.ink}"
    typography: "{typography.body}"
    rounded: "{rounded.lg}"
    padding: "{spacing.space-8}"
  tower-plate:
    backgroundColor: "{colors.surface-1}"
    rounded: "{rounded.lg}"
  tower-done:
    backgroundColor: "{colors.go}"
  tower-in-progress:
    backgroundColor: "{colors.wait}"
  tower-overdue:
    backgroundColor: "{colors.alarm}"
  tower-neutral:
    backgroundColor: "{colors.ink-muted}"
  tower-number:
    backgroundColor: "{colors.void}"
    textColor: "{colors.ink}"
    typography: "{typography.data-lg}"
  tower-word:
    backgroundColor: "{colors.void}"
    textColor: "{colors.ink-muted}"
    typography: "{typography.label}"
  count-plain:
    backgroundColor: "{colors.void}"
    textColor: "{colors.ink}"
    typography: "{typography.data}"
  pause-control:
    backgroundColor: "{colors.surface-2}"
    textColor: "{colors.ink}"
    typography: "{typography.button-sm}"
    rounded: "{rounded.pill}"
    height: 44px
    padding: "{spacing.space-4}"
  theme-segment:
    backgroundColor: "{colors.surface-2}"
    textColor: "{colors.ink}"
    typography: "{typography.button-sm}"
    rounded: "{rounded.pill}"
    height: 44px
    padding: "{spacing.space-4}"
  theme-segment-picked:
    backgroundColor: "{colors.ion}"
    textColor: "{colors.on-accent}"
  theme-caption:
    backgroundColor: "{colors.void}"
    textColor: "{colors.ink-muted}"
    typography: "{typography.label}"
---

# DESIGN — tracker18

**Status:** Settled
**Owner:** CDO
**Version:** 4 — the owner's answer folded in (`products/tracker18/docs/trail/design/cycle-3.md`): a press during a travel ends the running travel, and the next travel starts from the lane the slab landed in, not from where it is in mid-flight, because the travel is a cross-document view transition; RN-24 records this as a departure from the design system's LaneMove README. At 3: the owner's answer folded in (`products/tracker18/docs/trail/design/cycle-2.md`): the pause control is a plain button with no pressed state, since its label and name already change with the setting; it has three labels, the one shown when the machine asks for reduced motion takes the playing icon, and no label is cut off or shrunk; the new label is announced as a status message once the setting is saved, and a failed save leaves it as it was. At 2: the owner's six answers folded in (`products/tracker18/docs/trail/design/cycle-1.md`): the stage, the colour rules, the display controls' placement, the ambient ground and the four-lane breakpoint are confirmed; a slab's turn toward the pointer never sets its text steeper than `tilt-rest`; the cancel move is a quiet move button at rest that fills with alarm on hover and focus, and the danger kind goes on the confirming control of its in-place confirmation; "in view when the page opens" is met at the page's top, and a position the browser restores is left alone; on Not found and the unreadable-data page the lights fill the page below the header, and the summary's empty state takes none; every row inside a slab wraps, and nothing is shrunk or cut off. At 1: first authoring, from UXD version 2. It carries the tracker18 design system's tokens as they stand, adapts its stage to a board of any length, keeps the lead colour to one control per view, and changes four effect strengths so text keeps its contrast while an effect plays.
**Inputs read:** UXD Settled (version 2) · DESIGN trail cycles 1–3 and self-answer reports 1–3 (answered rounds, no Status line) · SDD Draft (version 1) (§ 4 MO-3, MO-4 and § 9 TO-2, for the travel; a sibling read for collisions, not a source) · CONTENT Settled (version 2) (§ Message patterns, Display controls, and § Accessibility of text, for the pause control's labels) · UXD trail cycle 1 (answered round, no Status line) · UXD self-answer report 1, PRD trail cycles 1–3 and SRS trail cycles 1–2 (answered rounds, no Status line; searched for the design calls they settle) · PRD Settled (version 3) · SRS Settled (version 3) (a sibling; read for collisions, not a source) · finish line no Status line (`finish_line_template.md` carries none) · tracker18 doctrine no Status line (stamped, unfilled) · visual_direction Settled (version 2) · visual_restrictions Settled (version 2) · tracker17 UXD Settled (version 12) (UX-A2 and UX-A6 only, carried by the UXD) · tracker18 design system no Status line (reference material)

> The design language is the visual source of truth: the tokens are normative, the prose says
> how to apply them. It is authored off the UXD's § Design-System Direction — that section names
> the system and the constraints; **this document holds every value**. A token value that also
> appears in the UXD is a defect of whichever document copied it. Unlike the UXD, this document
> may legitimately trail the SDD: structural UX must be settled before the architecture locks,
> visual language iterates. Updated in place with versioning (bump the line above whenever a value
> or the prose changes); on a revision it is **stable by
> default** — every changed value traces to an owner answer, a brand change, or an upstream UXD
> change, never a silent re-derivation. Evidence binds where it exists (the product's own
> source, its brand assets, the UXD's direction); where it is silent the value is the CDO's call,
> written here with a stated reason, and the load-bearing calls go to the companion file for
> sign-off. Declare a genuinely inapplicable category in `omitted:` rather than leaving it
> silently absent.

The design system this document is built on is kept at
`system/projects/tracker18/material/tracker18-design-system/`. It is called "the design system"
below. `UX-…` IDs name entries in `products/tracker18/docs/UXD.md`. Paths are written from the
instance root.

---

## Overview

tracker18 is a small task tracker that one person runs on their own machine, made into a working
showcase of what Claude design can do. A developer opens it to see depth, 3D, motion and effects
carry a real product from end to end, and may open tracker17 in the next tab to see that only the
surface changed. So the surface has two jobs at once, and neither gives way. It is cinematic at the
moments: a page arriving from depth, a task flying to its new lane, a finished task bursting. It is
still while the operator reads and types. Nothing the showcase does makes a task slower to move,
an overdue task harder to see, or a board slower to narrow than in tracker17.

**The one system is the tracker18 design system, built from its own primitives.** It ships as
tokens and copied previews: plain HTML, CSS and a few lines of script per component. There is no
component library, no package and no framework theme. Every value an implementer needs is in this
file. Each is a CSS custom property of the same name, set per theme on the root element with
`data-theme="night"` or `data-theme="day"`, exactly as the design system's own `tokens.css` names
them (`--void`, `--surface-1`, `--dur-slow`, `--z-3`). Nothing from tracker17's look carries over.

**Night is the first theme, and Day is a whole second one.** Night is near-black with three
saturated lights: flare orange, ion cyan and pulse pink. Day is cool paper with the same three
lights darkened until they hold their contrast on white. Neither is an inversion of the other.

**The signature is the lane move.** A task that changes status flies across the board to its new
lane, rises toward the reader at mid-flight, and lands at its new depth. Every other effect is
quieter than that one, and supports it.

**Where no rule here covers a case**, take the answer that puts depth and motion on a short,
event-driven move and keeps the resting screen still. Put the words first, then the effect. A new
surface is a slab, glass or a flat plate, never bare text on the stage's floor. A new colour use is
a role from § Colors, never a new value.

## Colors

The token values in the front matter are Night's. Day's are in the table below. Both themes define
every role, and nothing else changes between them. Set `color-scheme: dark` in Night and
`color-scheme: light` in Day, and set `accent-color` to `{colors.ion}`. Then the browser's own date
picker, select lists, checkboxes and scrollbars render in the theme shown.

| Role | Token | Night | Day | Where it is used |
|---|---|---|---|---|
| Ground | `void` | `#070b14` | `#eef0f6` | The page, behind everything. |
| Floor | `surface-1` | `#0f1626` | `#ffffff` | The stage floor, lane headers, fields, glass, chips, the confirmation line. |
| Slab | `surface-2` | `#18223a` | `#f6f7fb` | A slab, a secondary button, the display controls. |
| Edge | `surface-3` | `#243152` | `#e3e7f2` | A slab's thickness, the floor's grid lines, the move button, task labels. |
| Lines | `line` | `#5c6f9e` | `#6b7896` | Borders on slabs and controls, the field's resting frame, the cancelled ring. |
| Text | `ink` | `#f3f6ff` | `#0b1020` | All reading text, on every surface. |
| Quiet text | `ink-muted` | `#a8b3d1` | `#4a556f` | Attributes, labels, lane names, captions. The three uncoloured towers. |
| Lead | `flare`, `primary` | `#ff5a36` | `#cf3410` | The one primary button in a view. Nothing else. |
| On lead | `on-flare` | `#160503` | `#ffffff` | Text on flare. |
| Light | `ion` | `#2fe6ff` | `#00788a` | Focus, selection, a picked theme, the focused field's label. |
| Highlight | `pulse` | `#ff4fb0` | `#bd126c` | Effects only: the ambient lights, the burst, gradient stops. |
| On accent | `on-accent` | `#06101a` | `#ffffff` | Text on ion, on alarm, and on any state colour. |
| Done | `go` | `#b6f24a` | `#3c7400` | The `done` status mark, the word "Done.", the done tower. |
| In progress | `wait` | `#ffc247` | `#8f5600` | The `in-progress` status mark, the in-progress tower. |
| Overdue, danger | `alarm` | `#ff6b78` | `#c2182f` | The overdue border, the word "Overdue", the overdue tower, errors, refusals, danger buttons. |

`primary` is the format's required name for the lead colour. It holds the same value as `flare`.
Treat them as one token: change both or neither.

**The rules that change what an implementer does:**

- **`{colors.flare}` fills one control per view, the view's primary action.** On a board that is the
  add-task button. On Projects it is the create button. A slab never carries flare. No text is ever
  set in flare, and no link either.
- **A state colour means its state, and nothing else.** `{colors.go}`, `{colors.wait}` and
  `{colors.alarm}` appear only beside the word they reinforce: a status word, "Overdue", "Done.",
  an error message, or the label of a danger button. Priority never takes a state colour. Its word
  is set in `{colors.ink}`, bold for high and critical, and its thickness shows it in depth.
- **flare, ion and pulse never mean a state.** They are for action, light and celebration.
- **Text on a coloured fill uses that fill's `on-` token**: `{colors.on-flare}` on flare,
  `{colors.on-accent}` on ion, alarm, go and wait. Never `{colors.ink}` on an accent.
- **Text on glass is always `{colors.ink}`.** The ground behind glass changes, so it takes the
  stronger text colour.
- **Four pairs fail the contrast floor and are never used:** flare, pulse or ion as text on
  `{colors.surface-3}` (Night: flare 4.14, pulse 4.28; Day: flare 4.09, ion 4.19), and flare as text
  on `{colors.void}` in Day (4.44). Keep every accent off surface-3 as text, and flare off text
  altogether.

**Gradients are recipes, not tokens.** Three are allowed, and each goes on a shape or an edge,
never on reading text:

- **Heat:** `linear-gradient(135deg, var(--flare), var(--pulse))`. The burst's palette and the
  edge of the primary button's sheen.
- **Current:** `linear-gradient(135deg, var(--ion), var(--pulse))`. The trail behind a travelling
  slab.
- **Beam:** `conic-gradient(from <angle>, var(--surface-3) 0deg, var(--ion) 70deg, var(--flare) 130deg, var(--surface-3) 200deg)`.
  The turning border of a focused field.

**Glows and coloured shadows.** In Night the three glows are light: `glow-flare`, `glow-ion` and
`glow-alarm` add a 1px ring and a 32–36px bloom in the accent's colour. In Day light on light does
not glow, so the same three names become a coloured drop shadow. Values are in § Elevation & Depth.

## Typography

Three families, and each has one job. They ship inside the product, with each font's copyright
notice and the SIL Open Font License 1.1 beside its files. Every page loads them from the tracker
itself with `@font-face` and `font-display: block`, so no text is ever drawn first in a fallback
face. Ship these weights and no others: Unbounded 700; Manrope 500, 600 and 700; JetBrains Mono 500
and 700.

- **Unbounded, the display face.** Wide and heavy. `{typography.display-lg}` is the one page title
  on each page: a project's name, "Projects", "All tasks", "People", a task's title.
  `{typography.display-md}` is the wordmark, the heading on a glass sheet, and the word "Done." on a
  finished slab. Never use the display face for a sentence or a control.
- **Manrope, the reading face.** Everything read at length, and every control. `{typography.title}`
  heads a section within a page ("Add a task", "Comments"). `{typography.slab-title}` is a task's
  title on its slab. `{typography.body}` is running text, field input, comments and the confirmation
  line. `{typography.small}` is helper text, error messages and an empty lane's note.
  `{typography.button}` labels a 52px button, and `{typography.button-sm}` a 44px one.
- **JetBrains Mono, the data face.** Numbers, dates and the short uppercase words that name things.
  `{typography.data-lg}` is a tower's number, `{typography.data-md}` a lane's count, `{typography.data}`
  a plain count, a date or a comment's time, and `{typography.meta}` the attribute line on a slab.
  `{typography.label}` is set in uppercase: status words, lane names, field labels, a tower's word,
  the theme control's caption. Every data level sets tabular figures, so a rolling number never
  changes width.

**Hierarchy rules:**

- One `{typography.display-lg}` per page, and nothing larger. The design system's 72px display
  level is not carried, because tracker18 has no hero (RN-6).
- When the content column is 640px wide or less, the page title drops to `{typography.display-md}`.
  Long names wrap at any character, so a title never overflows at 400% zoom.
- Labels and status words are uppercase in CSS (`text-transform: uppercase`), never typed in
  capitals, so assistive technology reads the word.
- Text sits flat to the reader or at the stage's resting angle, never steeper, and never blurred.

## Layout

The product is built for a desktop browser window, and reflows down to 320 CSS pixels wide, which is
a 1280-pixel window at 400% zoom. No phone layout is designed.

**The page.** One column, in this order in the page's own source: the header, the page's content,
then the display controls. The header holds the wordmark and the three area links, Projects, All
tasks and People. **The display controls are last in the page's source and are drawn at the right
end of the header row**, by placing them in the header's grid area. They take their own space there,
so they never sit over content. They are not fixed or sticky, so they scroll away with the page like
the header does. When the header cannot fit them on its row, they drop to a row of their own
directly under it, still above the content and still last in the source. Tab and assistive
technology reach them after the page's content, and the eye finds them at the top of every page.
"In view when the page opens" is met when a page opens at its top. When the browser reopens a page
at a scroll position it kept, on Back, Forward or reload, the controls are up with the header and
come into view when the operator scrolls up. The page never forces a scroll to the top, because the
browser's back, forward and reload must work as the browser makes them (UXD § 4).
The unreadable-data page has no display controls.

**Gutters.** The page's side margin is `{spacing.space-12}` from a 1024px window up,
`{spacing.space-6}` below it, and `{spacing.space-4}` at 480px and below. Sections within a page
are `{spacing.space-16}` apart, and the items in a group `{spacing.space-4}` to `{spacing.space-6}`.
Controls in a row, such as the filter bar, wrap, with `{spacing.space-3}` between them.

**Widths.** The board uses the full content width, up to 1680px. Reading pages, forms and the task
page hold to a 720px column. A single field is at most 460px wide. The summary's plate is at most
880px wide.

**The board.** One list of slabs in the board's sort, placed into four lanes by status. The page's
source is that list, in sort order across all four lanes, so Tab and assistive technology take the
tasks in the order tracker17's list did. The lanes are a visual placement of that list, and they add
no element that takes focus.

- **Four lanes side by side when the board is at least 1040px wide.** Each lane is a column of
  equal width, `{spacing.space-6}` apart, in workflow order: `todo`, `in-progress`, `done`,
  `cancelled`. Each slab is placed in its status's column, and the columns fill top-down in the
  list's order. A CSS grid with `grid-auto-flow: row dense` and each slab's `grid-column` set by its
  status does this without reordering the source. Rows across lanes share a height, so a shorter
  slab keeps its own height and leaves space under it. It is never stretched.
- **One column below 1040px.** The lanes stack in workflow order, each lane header above its slabs.
  The stacking uses the CSS `order` property, so the source order, the Tab order and the reading
  order stay the board's sort. The stage's angle flattens to 0 in this layout (§ Elevation & Depth).
- **Lane headers** sit at the top of each lane on their own flat plate (`lane-header`): the status
  word on the left in `{typography.label}`, the count on the right in `{typography.data-md}`.
- **An empty lane** shows a `lane-empty` plate under its header, saying in words that it has no
  tasks, or that the status filter hides it. It is never a blank column.
- **No-match and no-tasks states** replace the whole board, lanes and floor included, with their
  message and their control in the 720px column.

**The slab's own layout**, top to bottom: the title link; the attribute line of status chip,
priority word, assignee or "unassigned", and due date with "Overdue" when it applies; the task's
labels; then the move buttons, in a row with `{spacing.space-2}` between them. On All tasks, the
project's name sits above the title as a link in `{typography.meta}`. Every attribute is shown at
rest. Nothing waits for a hover.

**Every row inside a slab wraps, and nothing is shrunk or cut off.** At the four-lane breakpoint a
slab's inside is 210px, which does not hold its moves on one row: a `todo` slab's two moves come to
about 240px, and an `in-progress` slab's three to about 255px. So the move buttons wrap onto a
further row, `{spacing.space-2}` below, each kept 44px tall with its whole word. The attribute line
and the labels wrap the same way, and the title wraps, at any character when a word is longer than
the slab. No text is truncated, ellipsed or scaled down to fit.

**Where the ambient ground goes.** Only in a sparse, invitation-shaped place: the glass panel of the
first-run state on Projects, the "no tasks yet" state of a project, and the "no tasks anywhere"
state of All tasks, and the Not found page and the unreadable-data page. On an invitation the ground
is contained to the panel's own box, and the form the invitation points to sits under the panel,
outside it. On Not found and the unreadable-data page the lights fill the page below the header,
where the page has one. The header's text, and the display controls on Not found, stay on the plain
ground, so the only text over the lights is text on glass. On the unreadable-data page its lights
hold still. The project summary's empty state takes no ambient ground, though it invites a first
task: its plate of towers is its content and already its one long motion. The ground never sits
behind a board, a list, a form, a comment or a filter.

## Elevation & Depth

Depth means attention. The nearer a thing is to the reader, the more it wants attention now.
Urgent work rides higher, and finished work sinks. Depth is `translateZ` inside a parent with a
`perspective`, and every depth also has a shadow, so it still reads where 3D is flattened.

| Depth | Value | What sits there |
|---|---|---|
| `z-sunk` | −12px | A `done` or `cancelled` slab |
| `z-0` | 0 | The stage floor, lane headers, empty-lane plates |
| `z-1` | 16px | An open slab at rest, low or medium priority |
| `z-2` | 40px | An open slab at rest, high or critical priority |
| `z-3` | 96px | A slab or control under the pointer or keyboard focus |
| `z-4` | 220px | A slab in flight, and anything entering the scene |

| Perspective and angle | Value | Use |
|---|---|---|
| `persp-near` | 700px | A single object: a slab's own tip, the tower plate |
| `persp-stage` | 1400px | The board's floor and every slab on it |
| `persp-far` | 2400px | An entering page group |
| `tilt-rest` | 14deg | The stage's resting angle, and the steepest angle text ever rests at |
| `tilt-reach` | 8deg | The most the floor turns toward the pointer |
| `tilt-card` | 10deg | The most the pointer tips a slab |
| `tilt-drama` | 32deg | The start angle of an entrance, never a resting angle |

| Shadow | Night | Day | Use |
|---|---|---|---|
| `lift-1` | `0 6px 16px rgba(0,0,0,0.45)` | `0 6px 16px rgba(20,30,60,0.14)` | A slab at rest |
| `lift-2` | `0 18px 40px rgba(0,0,0,0.55)` | `0 18px 40px rgba(20,30,60,0.2)` | Lifted: hover, focus, glass |
| `lift-3` | `0 40px 80px rgba(0,0,0,0.65)` | `0 40px 80px rgba(20,30,60,0.26)` | In flight |
| `glow-flare` | `0 0 0 1px rgba(255,90,54,0.7), 0 0 36px rgba(255,90,54,0.5)` | `0 0 0 1px rgba(207,52,16,0.6), 0 8px 28px rgba(207,52,16,0.35)` | The primary button on hover and focus |
| `glow-ion` | `0 0 0 1px rgba(47,230,255,0.7), 0 0 36px rgba(47,230,255,0.45)` | `0 0 0 1px rgba(0,120,138,0.6), 0 8px 28px rgba(0,120,138,0.3)` | Secondary and move buttons, fields and display controls on hover and focus |
| `glow-alarm` | `0 0 0 1px rgba(255,107,120,0.75), 0 0 32px rgba(255,107,120,0.5)` | `0 0 0 1px rgba(194,24,47,0.6), 0 8px 28px rgba(194,24,47,0.3)` | Danger buttons on hover and focus; the overdue slab's breath |

Blur has two values: `blur-glass` 18px behind a glass sheet, and `blur-bloom` 60px on the ambient
lights.

**The stage is a floor and an angle, not one tilted plane.** A board can hold a thousand tasks, and
a single plane tilted at 14 degrees that tall would send its lower lanes far from the reader and
shrink their text. So the stage is built in two parts:

- **The floor** is a 3D scene one window tall, drawn behind the lanes and kept in view while the
  board scrolls. It is `{colors.surface-1}` with a grid of 1px `{colors.surface-3}` lines every
  `{spacing.space-12}`, tilted back at `tilt-rest` under `persp-stage`. With no pointer over the
  board it sways slowly. When the pointer is over the board, it turns up to `tilt-reach` toward the
  pointer, and it hands back to the sway when the pointer leaves. It sits behind every slab and every
  plate, takes no pointer events, and carries no text.
- **The angle** is the same tilt applied to each slab on its own, about its own centre, under its
  own `persp-stage`. Every slab rests at `tilt-rest` and follows the floor's turn toward the pointer,
  but only flatter or sideways: its angle away from flat, the angle between its face and the screen,
  never passes `tilt-rest`. Where the floor turns further, the slab stops at `tilt-rest`, and a
  sideways turn takes back that much of the slab's tilt. The floor carries no text, so it still
  turns the full `tilt-reach` either way. A slab does not follow the sway, so no text moves while the
  operator reads. Because each slab carries the angle by itself, the hundredth slab looks exactly
  like the first.

When the board is one column, both parts flatten to 0 degrees, and depth is carried by shadow and
thickness alone.

**A slab has thickness, and thickness is priority**: 2px low, 4px medium, 7px high, 10px critical.
Draw it in `{colors.surface-3}` as stacked 1px shadows under the slab. The priority word is on the
slab as well, always.

**A slab under the pointer or keyboard focus** rises to `z-3`, turns flat to the reader by cancelling
the stage's angle, and deepens its shadow from `lift-1` to `lift-2`. The pointer tips it by up to
`tilt-card`. It stops tipping while focus is inside it, so a control being used holds still.

**A closed slab**, `done` or `cancelled`, sits at `z-sunk`. Its surface, border and thickness are
drawn at 70 percent opacity, and its text is not: the title, the attributes and the status word keep
their full colour. Fading the whole slab would drop `{colors.ink-muted}` below 4.5:1 in Day (RN-9).

**Glass** is `{colors.surface-1}` at 68 percent opacity over `backdrop-filter: blur(var(--blur-glass))`,
with a 1px `{colors.line}` border, `{rounded.lg}` corners and `lift-2`. It is used only over the
ambient ground.

**Elevation never hides focus.** A focused control always draws above every slab, sheet, plate and
effect near it. Where a lifted slab would overlap a neighbour's focused control, the focused one
wins.

## Motion

This section is not part of the format's eight. It holds the motion tokens, which the format's token
schema has no group for, and the rules that apply them.

| Duration | Value | Easing | Value |
|---|---|---|---|
| `dur-instant` | 90ms | `ease-spring` | `cubic-bezier(0.34, 1.56, 0.64, 1)` |
| `dur-fast` | 160ms | `ease-glide` | `cubic-bezier(0.2, 0.8, 0.2, 1)` |
| `dur-base` | 280ms | `ease-snap` | `cubic-bezier(0.7, 0, 0.2, 1)` |
| `dur-slow` | 520ms | `ease-exit` | `cubic-bezier(0.4, 0, 1, 1)` |
| `dur-epic` | 900ms | | |
| `dur-loop` | 2400ms | | |
| `stagger` | 60ms | | |

**The moves.** Each starts on its event, and each is drawn between two states the page already
shows in words.

| Move | When | Duration | Easing | What moves |
|---|---|---|---|---|
| Press | Pointer down on a control | `dur-instant` | `ease-snap` | Scale to 0.96, back on release |
| Lift | Pointer or keyboard focus arrives | `dur-fast` | `ease-spring` | Depth to `z-3`, glow, shadow |
| Morph | A status mark changes | `dur-base` | `ease-snap` | The mark's stroke redraws |
| Roll | A count changes | `dur-base` | `ease-snap` | The digits slide to the new value |
| Travel | A slab changes lane | `dur-slow` | `ease-glide` | Position, rising to `z-4` and rolling 3deg at mid-flight |
| Enter | A page or a group appears | `dur-epic` | `ease-spring` | From `z-4` and `tilt-drama`, with opacity |
| Exit | Something leaves | `dur-base` | `ease-exit` | Opacity and a 12px drop |
| Celebrate | A task moves to `done` | `dur-epic` | `ease-spring` | The burst, the pop, the word |
| Theme change | The theme changes | `dur-base` | linear | The whole page cross-fades |

- **An entrance never runs past 1.5 seconds**, however long the board. Siblings start `stagger`
  apart, and the delay stops growing after the tenth: the delay is the sibling's index, up to 10,
  times `stagger`. Slabs past the tenth enter together.
- **Counts roll at the landing**, not at the press: a lane's count changes as the travelling slab
  arrives.
- **The trail** is a fading streak in the Current gradient behind a travelling slab, gone on
  `ease-exit` by the time it lands.
- **The burst** is 24 to 40 small rectangles in flare, pulse, ion and go, thrown up from the pressed
  button and pulled down, all gone within `dur-epic`. It is drawn on one canvas over the scene with
  `pointer-events: none`, never one element per particle. One burst at a time: a new one replaces
  the last. The slab scales to 1.08 and settles on `ease-spring`, its border turns `{colors.go}`, and
  the word "Done." appears on it in `slab-done-word`. The burst plays only for a move to `done`,
  never for a save, an add or any other move.
- **Exit takes about half its entrance.** Arrive slower than you leave.
- **Animate `transform` and `opacity`.** Animate `filter` and `box-shadow` only on a single small
  element. Never animate layout on the stage.
- **Every move is interruptible.** A press during any move acts on the saved state. A press during a
  travel, on the travelling slab or on anything else, ends the running travel at the press, and the
  next travel starts from the lane the slab landed in. So a slab pressed mid-flight is seen back at
  its landing lane as its new travel begins, heading for the lane the new move leads to (RN-24). A
  refused move does not travel, and a move into a lane the status filter hides exits instead of
  travelling. An entrance ends at the operator's first input, and that input also does what it was
  for.

**The long motions**, which run past five seconds and are stilled by the pause control:

| Long motion | Period | Where | Stilled, it shows |
|---|---|---|---|
| The ambient ground's three lights | 5, 6 and 7 × `dur-loop` | The places § Layout lists | The lights at rest |
| The floor's sway | 4 × `dur-loop` | Every board | The floor at `tilt-rest` |
| The tower plate's turn | 5 × `dur-loop` | The project summary | The plate at its resting angle, towers at full height |
| The turning arc | 1 × `dur-loop` | The task page's status, only | A still arc beside the word |
| The overdue breath | 1 × `dur-loop` | Every overdue slab | A solid `{colors.alarm}` border and the word "Overdue" |
| The focused field's beam | 1 × `dur-loop` | Any focused text field | A solid 2px `{colors.ion}` ring |

- **One long motion in front of a board's content: the overdue breath.** The border is a solid
  `{colors.alarm}` line at all times. What breathes is `glow-alarm` under it, from none to full and
  back, on `ease-in-out`. Every overdue slab on a page breathes in step, from one shared clock. On a
  board, the `in-progress` arc is drawn still. It turns only on the task page, where no breath runs.
- **Every other long motion stays behind content.** The floor and the lights sit behind slabs and
  glass, and never cross text.
- **Pointer-driven motion is not a long motion.** The floor's turn and a slab's tip follow the
  pointer and stop when it stops. They still play while motion is paused.
- **While paused,** every motion in the long-motion table shows its still state from the page's
  first frame. Every move in the moves table still plays, because each ends within five seconds.

**Under reduced motion,** a change of state is an opacity fade of at most `dur-fast`, and the depth
stays as a still scene: slabs keep their thickness and depth, and the floor its resting tilt.
Nothing travels, enters, sways, tips, bursts or follows the pointer. A slab appears in its new lane.
The pop and the burst do not play, and the border turning go and the word "Done." still appear. A
lift on focus becomes an instant change of depth and shadow. The button's magnet, sheen and ripple
are off, and its glow stays. The field's beam is a solid ion ring. Every long motion shows its still
state. A browser that cannot draw a move shows that change this way too.

**Flashes.** Nothing changes brightness more than three times in any one second. The breath's
period is 2.4 seconds, the burst's particles are small and gone within 0.9 seconds, and a theme
change is one cross-fade. A new effect is held to the same count.

**Effects over text keep its contrast at every moment.** Four of the design system's effect
strengths are set lower here so that the text under them holds 4.5:1 in both themes (RN-10):

- **A slab's sheen**, the radial light that follows the pointer, is `{colors.ion}` at 8 percent at
  its centre, fading to none.
- **The primary button's sheen sweep** is white at 55 percent in Night, as the design system draws
  it, and `{colors.ink}` at 20 percent in Day, a darker sweep under its white label.
- **A ripple** from a press is the label's colour at 12 percent, gone on `ease-exit` in `dur-slow`.
  On the primary button in Day it is `{colors.ink}` at 12 percent.
- **The cancelled status ring** turns `{colors.line}` instead of fading to half opacity.

## Shapes

The corners are generous and carry meaning by size. `{rounded.xs}` is for a task's label tags.
`{rounded.sm}` is for every control: buttons, fields, the confirmation line. `{rounded.md}` is for
slabs and the plates on the board. `{rounded.lg}` is for the large surfaces: the stage floor, glass
sheets and the tower plate. `{rounded.pill}` is for status chips and the display controls. Never
give a control the slab's radius, or a slab a control's.

**Borders.** A slab, a secondary button, a move button and a display control have a 1px
`{colors.line}` border at rest. A field's resting frame is a 2px `{colors.line}` ring (`field-frame`),
which becomes the turning beam on focus. A danger button's border is 1px `{colors.alarm}`. A status
chip's border is 1px in its status's colour: `{colors.ink-muted}` for `todo`, `{colors.wait}` for
`in-progress`, `{colors.go}` for `done`, `{colors.line}` for `cancelled`.

**Focus.** Every interactive element shows a 2px `{colors.ion}` ring at a 2px offset when it has
keyboard focus, in both themes, paused or not, under reduced motion or not. Where the element also
glows, `glow-ion` sits under the ring and never replaces it. The ring follows the element's own
radius.

**Icons.** No icon set ships. Draw an icon as an inline SVG on a 20px grid, with 1.75px strokes,
round caps and joins, in `currentColor`. An icon always sits beside a word, never alone.

## Components

Each contract below holds on every surface the component appears on. Token pairs are in the front
matter. Every pair named there holds 4.5:1 or better in both themes (RN-11).

**Buttons** come in three kinds and two sizes. The 52px size (`button-primary`, `button-secondary`,
`button-danger`) is for page and form actions. The 44px size is for actions on a slab (`button-move`,
`button-move-cancel`). Nothing a pointer presses is under 44px tall. On hover and focus a button
glows: primary with `glow-flare`, secondary and move with `glow-ion` and an ion border, danger with
`glow-alarm`. Hovering fills a danger button with alarm (`button-danger-hover`), and so does a slab's
cancel move (`button-move-cancel-hover`, below). A press scales the button to 0.96 and sends a ripple from where it was
pressed. The button leans a few pixels toward the pointer and springs back when it leaves. The
primary button runs one sheen sweep per hover. A label says what happens, in words `CONTENT.md`
sets.

**The move buttons on a slab.** Every move the task's status allows is a button on its slab,
shown at rest. Every move, the move to `cancelled` included, is `button-move` at rest, and the
cancel move is told apart by its word. On hover and focus the cancel move fills with alarm
(`button-move-cancel-hover`) and glows with `glow-alarm`; every other move glows with `glow-ion`. So
at rest a board carries alarm only where a task is overdue. The first press on the cancel move
changes nothing: it opens the in-place confirmation tracker17's UX-I2 sets, in the cancel move's
place on the slab. Its confirming control, the press that actually cancels, is `button-move-cancel`,
the danger kind. Its back-out control is `button-move`. Both wrap as every row inside a slab does
(§ Layout). A move to `done` takes effect on the first press and stays `button-move`. A `done` or
`cancelled` slab has no move buttons, and nothing anywhere offers to reopen a task.

**The slab** (`slab`, `slab-meta`, `slab-thickness`) carries a task's title as a link, then its
attributes in `slab-meta`, its labels as `task-label` tags, and its moves. It rests at its priority's
depth and thickness, at the stage's angle, with `lift-1`. Its contract for depth, lift, tip and
closing is in § Elevation & Depth. **An overdue slab** shows `slab-overdue-word`: an 8px alarm dot
and the word "Overdue" beside the due date, and the breathing border § Motion describes. A slab
with no due date never breathes.

**The status chip** (`status-chip`) is a pill, 32px tall, with a 20px status mark and the status
word in uppercase `{typography.label}`. The mark is an open ring for `todo`, an arc for
`in-progress`, a closed ring with a check that draws itself for `done`, and a ring with a line drawn
across it for `cancelled`, whose word is also struck through. A change of status redraws the mark
over `dur-base`. Nothing is swapped. The word is always there, and the mark never stands alone.

**The field** (`field`, `field-frame`, `field-label`, `field-label-focus`) is 52px tall. The label is
always visible above it, in uppercase `{typography.label}`, and is never replaced by the
placeholder. On focus the frame becomes the Beam gradient turning once per `dur-loop`, the field
takes `glow-ion`, and the label turns ion. The text inside never moves. A select list and a date
input take the same field and frame. A refused value replaces the beam with a solid 2px alarm frame,
and the reason sits under the field in `error-message`.

**Messages.** `confirmation-line` is the one-line confirmation after an action. It sits under the
page title and above the board or form, enters with Exit's opposite (a 12px rise and a fade over
`dur-base`), and stays until the next action replaces it. `error-message` is every refusal and
failure: under a field, beside a slab's status word, or above the board, where UX-S4 puts it.

**The glass sheet** (`glass-sheet`) holds an invitation or a notice over the ambient ground: a
heading in `{typography.display-md}`, a sentence, and at most one action. It is never used as a
general card.

**The towers** (`tower-plate`, `tower-done`, `tower-in-progress`, `tower-overdue`, `tower-neutral`,
`tower-number`, `tower-word`). Six towers stand on one plate in this order: `todo`, `in-progress`,
`done`, `cancelled`, overdue, due today. Each is a cuboid of three faces: the front in its colour,
the side mixed 62 percent with black, the top mixed 78 percent with white. `done` takes go,
`in-progress` takes wait, overdue takes alarm. `todo`, `cancelled` and due today take
`{colors.ink-muted}`. Heights scale to the largest of the six counts, which fills the plate's
height. A zero is a 6px tile. Under each tower, flat to the reader, are its number in `tower-number`
and its word in `tower-word`, on screen from the first frame. A tower that is a link makes its whole
column the target, at least 60px wide. The plate is decoration and is hidden from assistive
technology. The other counts on the summary are `count-plain`.

**The display controls** sit together where § Layout places them. **The pause control**
(`pause-control`) is one button with an icon and a label, and it has three labels. The label for
playing takes two bars. So does the label shown when the machine asks for reduced motion and the
saved setting is playing, because a press on either one pauses, and the word tells the two apart.
The label for paused takes a triangle. The control takes the width its label needs, and no label is
cut off or shrunk. It is a plain button with no `aria-pressed`: its label and its name change with
the setting, so a pressed state would say the same thing twice. Its name contains its visible label.
A press changes only the label and the name, so the new label is announced as a status message
without moving focus, and only once the setting is saved. A save that fails leaves the label as it
was and shows UX-I5's message. How the announcement is built is the SDD's. **The theme control** is a group of two segments, Night and Day (`theme-segment`), each with a
moon or sun icon and its word, with a caption under them in `theme-caption`. While the theme follows
the machine, no segment is filled, the shown theme's segment carries a 1px ion border, and the
caption says it follows the machine. Once the operator picks, the picked segment fills ion
(`theme-segment-picked`). The words are `CONTENT.md`'s.

**Header links** (`header-link`) are 44px tall. The current area's link carries a 2px ion bar under
its word and `aria-current="page"`.

## Do's and Don'ts

- Do give every state its word, on screen and kept there after every effect has ended. Colour,
  depth, thickness, glow and motion only reinforce the word.
- Do keep flare to one filled control per view.
- Do put the page's source in the order the operator reads: the board's slabs in the board's sort
  across all four lanes, and the display controls last. Place things visually with grid areas and
  `order`, never with `tabindex` values above 0.
- Do make every control reachable, readable and working while any motion runs, and let a second
  press act during a move.
- Do measure text over an effect against the lightest and darkest colour the effect shows behind it,
  in both themes, at every moment it is on screen.
- Do test every screen in Night and Day, with the machine's reduced-motion setting off and on, at
  100% and 400% zoom.
- Do load the three type families from the tracker itself, with their notices and licences beside
  them.
- Don't load a font, an image, a script or anything else from outside the machine.
- Don't offer "Reopen", a sign-in screen, a hero or a cover. The design system shows them, and
  tracker18 has none.
- Don't set text on the stage's floor, in a gradient, or at an angle steeper than `tilt-rest`, at
  rest or while the pointer turns the stage.
- Don't put an alarm fill or an alarm border on a slab's move button at rest. On a board at rest,
  alarm belongs to overdue.
- Don't put the ambient ground behind a board, a list, a form, a comment or a filter.
- Don't let any motion that runs past five seconds play without the pause control stilling it, and
  don't let anything move except by a fade when the machine asks for reduced motion.
- Don't let anything flash more than three times in one second.
- Don't fix the display controls, or anything else, over content or a focused control, at any zoom.
- Don't hide a focused control behind a slab, a sheet, the stage or an effect.
- Don't use a state colour for priority, or flare, ion or pulse for a state.
- Don't make a page wait for an effect. A page's entrance ends at the first input.

---

## DESIGN Review Notes

- **RN-1:** The token values are the design system's, unchanged: every colour in both themes, the
  nine type levels it names minus one, the spacing, the radii, the depths, the angles, the
  perspectives, the blurs, the shadows, the glows and the motion durations and easings — *because*
  the UXD names the design system as tracker18's one system, and its `tokens.css` is where those
  values are stated. Evidence binds, so nothing there was re-chosen. The Night palette sits close
  to a look AI design reaches for by default, near-black with saturated lights. It is kept because
  the brief pins it, and the instruction is to follow a pinned direction exactly. *(re: every token;
  source: brand asset, `system/projects/tracker18/material/tracker18-design-system/tokens.css` and
  `README.md`; UXD § 9)*
- **RN-2:** Five type levels are added, from the design system's own previews: `slab-title` (Manrope
  17px 700), `meta` (JetBrains Mono 13px 500), `button` (Manrope 16px 700) and `button-sm` (Manrope
  14px 700), and `data-md` (JetBrains Mono 26px 700) — *because* the previews set these sizes on the
  slab, its attribute line, the buttons and the lane counts, and the README's nine levels do not
  name them. A value an implementer would copy from a preview needs a name here, or it becomes two
  values. Line heights for `button` and `button-sm` are the CDO's, sized for a single line. *(re:
  `{typography.slab-title}`, `{typography.meta}`, `{typography.button}`, `{typography.button-sm}`,
  `{typography.data-md}`; source: brand asset, `components/TaskSlab/preview.html`,
  `components/Button/preview.html`, `components/LaneMove/preview.html`)*
- **RN-3:** The slab rests on `{colors.surface-2}` and the floor is `{colors.surface-1}` — *because*
  the design system's colour table says "surface-1, surface-2, surface-3: rest, lifted, edge", while
  every preview draws the slab on surface-2 over a surface-1 floor. On the stage a slab is always
  lifted above the floor, so the two agree once "rest" is read as the floor's layer. The previews
  are what an implementer copies, so they decide. *(re: `slab`, `stage-floor`; source: brand asset,
  `README.md` § Colour, `components/TaskSlab/preview.html`, `components/Stage/preview.html`)*
- **RN-4:** The stage is a floor one window tall plus an angle each slab carries, not one tilted
  plane under the whole board — *because* the board holds up to 1,000 tasks (SRS NFR-1, carried),
  and a plane tilted at 14 degrees under `persp-stage` distorts its content more the further it sits
  from the plane's axis. About 3,000px from the axis, text is drawn at two thirds of its size on one
  side and at twice its size on the other, and the error grows with the board. UXD § 9 requires text
  at rest to be readable. The design system's Stage preview is one
  short scene and never meets this. The sway moves the floor only, so no text moves while the
  operator reads. That keeps the design system's rule that ambient motion stays behind content, and
  UX-I15's rule that the overdue breath is the one long motion in front of a board. The owner
  confirmed this, and added that a slab's turn toward the pointer never sets its text steeper than
  `tilt-rest`: the design system's Stage preview turns its angle between 9 and 19 degrees with the
  pointer, and a slab copying that would set its text at up to 19, which § Typography and the design
  system's own "Text never rests beyond `tilt-rest`" forbid. The floor carries no text and keeps the
  full `tilt-reach`. *(re: § Elevation & Depth, the stage; source: owner answer,
  `products/tracker18/docs/trail/design/cycle-1.md` § 2.1; derivation from UXD § 9, UX-I12, UX-I15
  and the design system's `components/Stage/README.md` and `components/Stage/preview.html`)*
- **RN-5:** Slabs carry no flare. Every move on a slab is `button-move` at rest, the cancel move
  included; the cancel move fills with alarm on hover and focus, and `button-move-cancel` is the
  confirming control of its in-place confirmation — *because* the design system's Button rule is
  "One primary button per view. It is the only flare fill on the screen", while its TaskSlab and
  LaneMove previews put a flare button on every slab. A board of fifty tasks would carry fifty lead
  buttons, and the add-task button would stop standing out. The rule is the design system's stated
  intent, and the previews show one slab alone. The first draft gave the cancel move the danger kind
  at rest because a move to `cancelled` cannot be undone. The owner overrode that half: a move to
  `done` cannot be undone either, and what sets `cancelled` apart is tracker17's UX-I2, under which
  its first press only opens a confirmation and the confirming press is the one that cancels. A
  danger button at rest on every open slab would put alarm all over the board and weaken the overdue
  border, the one alarm the operator must see at a glance. *(re: `button-move`,
  `button-move-cancel`, `button-move-cancel-hover`; source: owner answer,
  `products/tracker18/docs/trail/design/cycle-1.md` § 2.2; brand asset, `components/Button/README.md`
  against `components/TaskSlab/preview.html`; UX-I1, UX-I2 and UX-F4, carried)*
- **RN-6:** The design system's 72px `display-xl` level is not carried — *because* its one use is "one
  hero line", and tracker18 has no hero, cover or landing page (UXD § 10). A level nothing uses would
  be a value with no consequence. Unbounded 800, which only that level used, is not shipped either.
  *(re: § Typography; source: UXD § 10; finish line, "What this finish line does not require")*
- **RN-7:** Priority words are set in `{colors.ink}`, never in wait or alarm — *because* the TaskSlab
  preview colours "high" in wait and "critical" in alarm, while the design system's colour table
  gives alarm to overdue and wait to in progress. A critical task that is not overdue would then
  read as overdue at a glance. The PRD's answered round found the same preview tying the breathing
  border to "critical" in error, and settled it on overdue (`products/tracker18/docs/trail/prd/cycle-3.md`
  § 2.1). The three uncoloured towers take `{colors.ink-muted}`, the colour the design system gives
  the `todo` ring. It is neither a state colour nor an accent, and it holds at least 6.5:1 against
  the ground in both themes. UXD UX-F6 left that colour to this document. The owner confirmed both.
  *(re: `slab-meta`, `tower-neutral`; source: owner answer,
  `products/tracker18/docs/trail/design/cycle-1.md` § 2.3; UX-F6, UX-A4; brand asset, `README.md`
  § Colour, `components/TaskSlab/preview.html`)*
- **RN-8:** The display controls are last in the page's source and drawn at the right end of the
  header row, not fixed — *because* UX-I14 asks for three things at once: in view when the page
  opens, last in the reading and Tab order with no override, and never fixed over content or a
  focused control at any zoom. Only the top of the page is in view on every page when it opens, and
  only a grid placement puts a source-last element there without fixing it. The cost is that a
  keyboard user's focus jumps from the end of the content back to the top of the page. WCAG 2.2's
  focus-order criterion allows this when the order keeps its meaning, and the UXD's answered round
  accepted focus crossing between lanes, the same kind of jump. The owner confirmed this, and added
  that "in view when the page opens" is met when a page opens at its top: a page the browser reopens
  at a kept scroll position is left there, because forcing a scroll to the top would break Back,
  Forward and reload, which UXD § 4 requires to work as the browser makes them. *(re: § Layout, the
  page; source: owner answer, `products/tracker18/docs/trail/design/cycle-1.md` § 2.4; UX-I14, RN-6
  of the UXD; `products/tracker18/docs/trail/uxd/cycle-1.md` § 2.6 for the display controls and § 2.3
  for focus crossing between lanes)*
- **RN-9:** A closed slab fades its surface, border and thickness to 70 percent, and not its text —
  *because* the design system fades the whole slab, and at 70 percent `{colors.ink-muted}` drops to
  3.63:1 in Day, under the 4.5:1 floor. With the text kept whole it holds 7.10:1 in Day and 7.89:1
  in Night. UX-A12 names "text on a closed slab drawn fainter" as a pair that must hold. *(re: § Elevation
  & Depth, a closed slab; source: UX-A12; measured 2026-11-17 with the WCAG 2.2 relative-luminance
  formula)*
- **RN-10:** Four effect strengths are lower than the design system's — *because* each, as drawn
  there, drops the text under it below 4.5:1 while it plays, and UX-A12 requires the ratio at every
  moment. Measured 2026-11-17 against the darkest or lightest moment of each effect:
  - The slab sheen at 30 percent ion drops `{colors.alarm}` text ("Overdue") to 2.65:1 in Night, and
    `{colors.ink-muted}` to 3.49:1. At 8 percent they hold 4.79:1 and 6.30:1, and in Day 5.08:1 and
    6.25:1.
  - The primary sheen, a white sweep at 55 percent, drops the white label in Day to 2.06:1. An
    `{colors.ink}` sweep at 20 percent holds 6.90:1. Night's white sweep holds 11.71:1 and is kept.
  - A ripple at 35 percent of the label's colour drops the primary label to 3.28:1 in Night and
    2.92:1 in Day, and the danger label to 3.24:1 and 3.06:1. At 12 percent the danger label holds
    4.88:1 and 4.64:1, and the primary label in Night 5.16:1. The primary in Day still fails at
    12 percent of its own colour (4.28:1), so its ripple is ink.
  - The cancelled ring at half opacity is about 2.9:1 against the chip in Night. As `{colors.line}`
    it holds 3.63:1 in Night and 4.42:1 in Day, above the 3:1 floor for a graphic.
  *(re: § Motion, effects over text; source: UX-A12; measured with the WCAG 2.2 relative-luminance
  formula)*
- **RN-11:** Every token pair in the front matter holds 4.5:1 in both themes — *because* the linter
  checks only the front matter's values, which are Night's. Day's pairs were measured on 2026-11-17:
  the lowest are `on-flare` on flare 5.06:1, `on-accent` on ion 5.18:1, `{colors.alarm}` on
  `{colors.surface-2}` 5.66:1 and `{colors.ion}` label on `{colors.void}` 4.55:1. The focus ring, ion,
  holds at least 4.19:1 against every surface it can sit on in both themes, above the 3:1 floor for
  a graphic. *(re: `components`; source: measured with the WCAG 2.2 relative-luminance formula)*
- **RN-12:** The ambient ground appears only in invitation panels, Not found and the unreadable-data
  page, and holds still on the last — *because* UXD § 9 keeps it from behind a form or a long list,
  and the design system says it "is for sparse screens". Those are tracker18's sparse places. The
  first-run, no-tasks-yet and no-tasks-anywhere states each pair an invitation with a form, so the
  ground is held to the invitation's own box and the form sits outside it. The design system names
  three other uses: "the sign-in screen, a hero, and behind a stage". tracker18 has no sign-in screen
  and no hero. Behind a stage is left out because a board is a long list of up to 1,000 slabs with a
  filter form on it, which UXD § 9 and the design system's own "Do not put Aurora behind a dense list
  or a form" both rule out. UX-F11 holds its lights still on the unreadable-data page, which carries
  no pause control. The owner confirmed the list and added two cases. On Not found and the
  unreadable-data page the lights fill the page below the header, so the header's text and the
  display controls stay on the plain ground and the only text over the lights is on glass, where
  UX-A12 can be met without measuring header text against moving light. The project summary's empty
  state takes none: its plate of towers is its content and already its one long motion. *(re:
  § Layout, the ambient ground; source: owner answer, `products/tracker18/docs/trail/design/cycle-1.md`
  § 2.5; UXD § 9, UX-F11, UX-A12, UX-S5, RN-8 of the UXD; brand asset, `components/Aurora/README.md`)*
- **RN-13:** The board shows four lanes from a 1040px board width, one stacked column below, and the
  stage flattens in that column — *because* at 1040px each lane is 242px wide, room for a slab's
  title and its rows once they wrap. A 1280px window leaves a 1184px board, so four lanes hold up to
  about 113% zoom. UX-A7 allows the stage to flatten where the lanes stack. The stacking uses
  `order`, which keeps the source order the board's sort (UX-I6). Rows across lanes share a height in
  the four-lane layout, which leaves space under a short slab. That is the cost of keeping the source
  in sort order without script that places each slab by hand. The first draft said a lane must fit
  two 44px move buttons side by side. The owner confirmed the breakpoint and corrected that: a slab's
  inside at 1040px is 210px, and a `todo` slab's two moves come to about 240px and an `in-progress`
  slab's three to about 255px (estimated from `button-sm`'s size with tracker17's move words, not
  measured in a browser). So every row inside a slab wraps, and nothing is shrunk or cut off. Lanes
  wide enough for three buttons in a row would need a board of about 1,230px, more than a 1280px
  window gives at 100% zoom. *(re: § Layout, the board and the slab's own layout; source: owner
  answer, `products/tracker18/docs/trail/design/cycle-1.md` § 2.6; UX-I6, UX-A7, UX-S4; tracker17's
  PRD, Status workflow, carried)*
- **RN-14:** On a board the `in-progress` arc holds still, and turns only on the task page — *because*
  UX-I15 makes the overdue breath the one long motion in front of a board's content, and the design
  system's rule is "One loop per view in the foreground. The overdue pulse is the standing one". A
  turning arc on every `in-progress` slab would put a second loop, many times over, in front of the
  board. The arc stays an arc, beside its word. *(re: § Motion, the long motions; source: UX-I12,
  UX-I15; brand asset, `README.md` § Motion, rule 4)*
- **RN-15:** The overdue border is always solid alarm, and what breathes is the glow under it —
  *because* FR-53 of the SRS and the PRD hold the border still "in the design system's overdue
  colour" while paused, and the TaskSlab preview breathes the border between alarm and line. A
  breath that leaves the border alarm at every moment means the still state is the breathing one at
  rest, and the border never shows a colour that is not overdue's. Every overdue slab breathes from
  one shared clock, so a board with many overdue tasks shows one rhythm. *(re: `slab-overdue-word`,
  § Motion; source: UX-I15; brand asset, `components/TaskSlab/README.md`)*
- **RN-16:** An entrance's stagger stops growing after the tenth sibling — *because* UX-I10 requires
  every move a page open starts to end within five seconds however many items take part. `dur-epic`
  plus ten `stagger` steps is 1.5 seconds. Without the cap, a lane of seventy slabs would run past
  five seconds and fall under the pause. *(re: § Motion, entrances; source: UX-I10, RN-10 of the
  UXD)*
- **RN-17:** Exit takes `dur-base`, 280ms — *because* the design system says an exit takes "half its
  entrance", and an entrance is `dur-epic`, 900ms. `dur-base` is the nearest token to half, and a
  new 450ms value would be a token with no other use. *(re: § Motion, the moves; source: brand asset,
  `README.md` § Motion, the grammar and rule 5)*
- **RN-18:** A theme change is a cross-fade over `dur-base`, and the reduced-motion fade is at most
  `dur-fast` — *because* UX-F13 asks for a short fade of the whole page, never a flash, and the
  design system has no move for it. `dur-base` is its "morph" length, a change of state. The SRS's
  FR-54 binds the reduced-motion fade to `dur-fast`, 160ms, which this document keeps. *(re:
  § Motion; source: UX-F13, UX-A10; SRS FR-54, a sibling read for collisions)*
- **RN-19:** The fonts load from the tracker with `font-display: block`, and only the weights the
  levels use ship — *because* the PRD ships the three families instead of loading them from Google
  Fonts, as the design system says to, and the SRS's FR-62 requires that no character the families
  carry falls back. A brief invisible period on a local file is shorter than a visible swap. *(re:
  § Typography; source: UXD § 9; PRD § Core Features, "Its fonts ship with it"; SRS FR-60 to FR-62,
  read for collisions)*
- **RN-20:** The tower's zero tile is 6px, and a linked tower's column is at least 60px wide —
  *because* the Tower preview draws a count as its value times 44px plus 6px, so 6px is its zero,
  and its cubes are 60px wide. The design system's own floor for a tower link is 44px, which 60px
  meets. *(re: § Components, the towers; source: brand asset, `components/Tower/preview.html` and
  `README.md`)*
- **RN-21:** The status chip on a slab is 32px tall, not the preview's 44px — *because* on a slab the
  chip shows a status and is not a control, and the design system sets 44px for the chip "as a
  control". Moves are buttons in tracker18, so no chip is pressed. 32px leaves the slab room for its
  attributes at rest. *(re: `status-chip`; source: brand asset, `components/StatusChip/README.md`;
  UX-I1)*
- **RN-22:** `{colors.pulse}` is defined and used by no component — *because* it is an effect colour
  only: one of the three ambient lights, a burst particle colour, and a stop in the Heat and Current
  gradients. None of those is a component colour pair. The linter's `orphaned-tokens` warning for it
  is accepted for this reason. The run of 2026-11-17 under `npx @google/design.md@0.4.0 lint` printed
  0 errors, 1 warning (this one) and 1 info (the token summary). *(re: `{colors.pulse}`; source:
  brand asset, `README.md` § Colour and § Effects; the linter's JSON summary)*
- **RN-23:** The pause control is a plain button with three labels and no pressed state — *because*
  its label already changes with the setting. SRS FR-48, UXD UX-F12 and UX-S11 ask it to say in
  words whether motion is playing or paused, and UXD UX-A5 asks each display control's name to
  contain its visible label and say what is in effect now. The WAI-ARIA Authoring Practices' button
  pattern says a toggle's label must not change with its state, and that a button whose label does
  change needs no `aria-pressed`. Version 2 gave the control both, which stated its state twice, and
  the changing words are the part three settled documents ask for. `CONTENT.md` § Message patterns,
  Display controls, fixes a third label for a machine that asks for reduced motion while the saved
  setting is playing. It takes the two bars, because the saved setting is playing and a press pauses,
  and § Shapes already keeps an icon beside its word. It is the longest label, so the control sizes
  to it, as every row inside a slab does (§ Layout). With the pressed state gone, only the label and
  the name change on a press, so the new label is announced as a status message (SC 4.1.3, UXD UX-A5,
  `CONTENT.md` § Accessibility of text), and only once the setting is saved, because UX-F12 shows a
  result only once it is saved. No mechanism is named here. The theme control is unchanged. *(re:
  `pause-control`, § Components, the display controls; source: owner answer,
  `products/tracker18/docs/trail/design/cycle-2.md` § 2.1, with its reasoning in
  `products/tracker18/docs/trail/design/self_answer-2.md` § 2.1; SRS FR-48, read for collisions;
  UXD UX-F12, UX-S11, UX-A5; `CONTENT.md` § Message patterns, Display controls, and § Accessibility
  of text)*
- **RN-24:** A press during a travel starts the next travel from the slab's landing lane, not from
  where the slab is in mid-flight. This departs from the design system's
  `components/LaneMove/README.md`, which says "A second press mid-flight redirects the slab from where
  it is" — *because* the same README says that a server-rendered app should "do this with a
  cross-document view transition", and tracker18 is server-rendered. The two cannot both hold. A
  press during a cross-document view transition is a new navigation. Leaving a page skips any running
  transition, and the next one captures each element where it stands on the live page, so the slab
  is captured in the lane it landed in (CSS View Transitions Level 2, § 12.5.1.2 and § 12.5.1.5,
  re-read 2026-11-17). Keeping "from where it is" would take a script-drawn travel that carries the
  slab's position across the page load in the browser's storage, and that browser state is what SDD
  § 9 TO-2 declines. UXD UX-F4 and UX-I11 ask only that the slab heads for the lane the second move
  leads to, which this rule meets. A mid-flight press can only happen within one travel's
  `dur-slow`, so little is lost on screen. The rule rests on the cross-document travel the SDD draws
  (§ 4 MO-3, MO-4; § 9 TO-2). If the travel were ever drawn by script instead, this rule would be
  re-opened. *(re: § Motion, "Every move is interruptible"; source: owner answer,
  `products/tracker18/docs/trail/design/cycle-3.md` § 2.1, with its reasoning in
  `products/tracker18/docs/trail/design/self_answer-3.md` § 2.1; brand asset,
  `components/LaneMove/README.md`; UXD UX-F4, UX-I11; SDD § 4 MO-3, MO-4 and § 9 TO-2, read for
  collisions)*

## Traceability

| UXD constraint | How this document satisfies it |
|---|---|
| The tracker18 design system, built from its own tokens and copied previews, the one system; none of tracker17's look | § Overview names it and the stack; RN-1 carries its values unchanged; RN-2 to RN-22 and RN-24 state every departure and its reason. |
| Where it shows a move or screen tracker17 lacks, leave it out | No "Reopen", sign-in, hero or cover (§ Components, the move buttons; § Do's and Don'ts; RN-6, RN-12). |
| Nothing loaded from outside the machine; fonts ship with notices and licences | § Typography, the shipping rule and weights; § Do's and Don'ts; RN-19. |
| Two complete themes; the browser's own controls render in the theme shown | § Colors, the Night and Day table, `color-scheme` and `accent-color`; § Elevation & Depth, both columns of shadows and glows. |
| The contrast floor UX-A12 sets, in both themes and over every effect; the PRD's four failing pairs unused | § Colors, the four pairs named and barred; § Motion, effects over text; RN-9, RN-10, RN-11. |
| Every state reads without colour, depth or motion (UX-A4) | § Colors, state colours only beside their word; § Components, the status chip, the overdue word, "Done."; § Do's and Don'ts, first line. |
| A visible focus indicator in both themes, kept while paused and under reduced motion, never hidden (UX-A2, UX-A8) | § Shapes, focus; § Elevation & Depth, "Elevation never hides focus" and the focused slab turning flat at `z-3`. |
| The target-size floor UX-A6 sets | § Components, buttons: nothing pressed is under 44px; linked tower columns 60px (RN-20). |
| Every motion fits UX-I10 to UX-I15: never blocking, paused when long, replaced under reduced motion, under the flash threshold | § Motion: the moves, interruptibility, the long-motion table and its still states, reduced motion, flashes; RN-14 to RN-18, RN-24. |
| Text at rest readable: on slabs, glass or flat surfaces, never on the floor, never tilted or blurred past readable; no ambient ground behind a form or long list | § Typography, the angle rule; § Elevation & Depth, the stage (RN-4); § Layout, lane headers on plates and the ambient ground (RN-12). |
| A desktop browser window, all four browsers, reflow at 400% (UX-A7) | § Layout, the 320px floor, gutters, the stacked board and flattened stage (RN-13); § Typography, the title drop. |
| The board carries every attribute on the slab, at rest (UX-S4, UX-I1) | § Layout, the slab's own layout; § Components, the slab and the move buttons. |
| The board's layout keeps its reading order (UX-I6) | § Layout, the board: one source list in sort order, placed by grid and `order` (RN-13); § Do's and Don'ts. |
| The display controls are never fixed over content or a focused control, at any zoom (UX-I14) | § Layout, the page: source-last, drawn in the header's grid area, not fixed or sticky (RN-8). |
| Only the `done`, `in-progress` and overdue towers take a state colour; the other three never a state colour or accent (UX-F6) | § Components, the towers; `tower-neutral` in `{colors.ink-muted}` (RN-7). |
| A drifting background on the unreadable-data page holds still (UX-F11) | § Layout, the ambient ground; § Motion, the long-motion table (RN-12). |
