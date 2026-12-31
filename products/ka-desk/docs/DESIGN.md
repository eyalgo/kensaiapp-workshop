---
version: alpha
name: ka-desk
description: The poster landscape and working controls of the KensaiApp desktop project view.
colors:
  primary: "#1F3FD1"
  ink: "#15171A"
  paper: "#FBFBF6"
  white: "#FFFFFF"
  sky: "#DCE5FB"
  water: "#BFE3D0"
  water-shade: "#7FB39D"
  water-line: "rgba(31, 63, 209, 0.26)"
  muted: "#4D5258"
  line-soft: "#9AA0A6"
  waiting: "#D2330F"
  waiting-text: "#B32A0C"
  finish: "#FFC83D"
  rays: "rgba(236, 118, 34, 0.74)"
typography:
  headline-lg:
    fontFamily: "'Space Grotesk', Inter, system-ui, sans-serif"
    fontSize: 21px
    fontWeight: 700
    lineHeight: 1.2
  headline-md:
    fontFamily: "'Space Grotesk', Inter, system-ui, sans-serif"
    fontSize: 19px
    fontWeight: 700
    lineHeight: 1.22
  headline-sm:
    fontFamily: "'Space Grotesk', Inter, system-ui, sans-serif"
    fontSize: 16px
    fontWeight: 700
    lineHeight: 1.25
  title:
    fontFamily: "'Space Grotesk', Inter, system-ui, sans-serif"
    fontSize: 18px
    fontWeight: 700
    lineHeight: 1.2
  body:
    fontFamily: "Inter, system-ui, sans-serif"
    fontSize: 14px
    fontWeight: 400
    lineHeight: 1.45
  action:
    fontFamily: "Inter, system-ui, sans-serif"
    fontSize: 14px
    fontWeight: 500
    lineHeight: 1.45
  action-strong:
    fontFamily: "Inter, system-ui, sans-serif"
    fontSize: 14px
    fontWeight: 600
    lineHeight: 1.45
  label:
    fontFamily: "Inter, system-ui, sans-serif"
    fontSize: 11px
    fontWeight: 600
    lineHeight: 1.45
    letterSpacing: 0.12em
  chip:
    fontFamily: "Inter, system-ui, sans-serif"
    fontSize: 12px
    fontWeight: 400
    lineHeight: 1.45
  path:
    fontFamily: "ui-monospace, SFMono-Regular, Menlo, monospace"
    fontSize: 12.5px
    fontWeight: 400
    lineHeight: 1.45
  scene:
    fontFamily: "'Space Grotesk', Inter, system-ui, sans-serif"
    fontSize: 20px
    fontWeight: 500
    lineHeight: 1.2
  horizon:
    fontFamily: "'Space Grotesk', Inter, system-ui, sans-serif"
    fontSize: 50px
    fontWeight: 700
    lineHeight: 1.2
    letterSpacing: 0.08em
rounded:
  panel: 12px
  control: 9px
  label: 8px
  pill: 999px
spacing:
  tight: 2px
  chip-block: 3px
  tag-block: 4px
  steps: 5px
  main-top: 6px
  compact: 8px
  chip-inline: 9px
  content: 10px
  tag-inline: 12px
  column: 14px
  panel-block: 15px
  action-inline: 16px
  panel-inline: 17px
  footer-bottom: 20px
  window-inline: 24px
components:
  panel:
    backgroundColor: "{colors.paper}"
    textColor: "{colors.ink}"
    typography: "{typography.body}"
    rounded: "{rounded.panel}"
    padding: "{spacing.panel-block} {spacing.panel-inline}"
  panel-heading:
    typography: "{typography.headline-lg}"
  panel-heading-secondary:
    typography: "{typography.headline-md}"
  panel-heading-compact:
    typography: "{typography.headline-sm}"
  panel-label:
    backgroundColor: "{colors.paper}"
    textColor: "{colors.muted}"
    typography: "{typography.label}"
  panel-label-waiting:
    backgroundColor: "{colors.paper}"
    textColor: "{colors.waiting-text}"
    typography: "{typography.label}"
  panel-stack:
    padding: "{spacing.column}"
  panel-content:
    padding: "{spacing.content}"
  panel-finish:
    backgroundColor: "{colors.finish}"
    textColor: "{colors.ink}"
    typography: "{typography.headline-sm}"
    rounded: "{rounded.panel}"
  button:
    backgroundColor: "{colors.paper}"
    textColor: "{colors.ink}"
    typography: "{typography.action}"
    rounded: "{rounded.control}"
    padding: "0px {spacing.action-inline}"
    height: 44px
  button-primary:
    backgroundColor: "{colors.primary}"
    textColor: "{colors.white}"
    typography: "{typography.action-strong}"
    rounded: "{rounded.control}"
    height: 44px
  button-waiting:
    backgroundColor: "{colors.waiting}"
    textColor: "{colors.white}"
    typography: "{typography.action-strong}"
    rounded: "{rounded.control}"
    height: 44px
  button-filled-hover:
    backgroundColor: "{colors.ink}"
    textColor: "{colors.white}"
  button-secondary-hover:
    backgroundColor: "{colors.finish}"
    textColor: "{colors.ink}"
  button-unavailable:
    backgroundColor: "{colors.paper}"
    textColor: "{colors.muted}"
  field:
    backgroundColor: "{colors.paper}"
    textColor: "{colors.ink}"
    typography: "{typography.body}"
    rounded: "{rounded.control}"
    padding: "{spacing.content} {spacing.tag-inline}"
    height: 44px
  path:
    backgroundColor: "{colors.paper}"
    textColor: "{colors.muted}"
    typography: "{typography.path}"
  chip:
    backgroundColor: "{colors.white}"
    textColor: "{colors.muted}"
    typography: "{typography.chip}"
    rounded: "{rounded.pill}"
    padding: "{spacing.chip-block} {spacing.chip-inline}"
  chip-progress:
    backgroundColor: "{colors.primary}"
    textColor: "{colors.white}"
    typography: "{typography.chip}"
  chip-waiting:
    backgroundColor: "{colors.waiting}"
    textColor: "{colors.white}"
    typography: "{typography.chip}"
  chip-done:
    backgroundColor: "{colors.white}"
    textColor: "{colors.primary}"
  chip-ink:
    backgroundColor: "{colors.white}"
    textColor: "{colors.ink}"
    typography: "{typography.chip}"
  chip-outline:
    backgroundColor: "{colors.line-soft}"
  chip-list:
    padding: "{spacing.steps}"
  list-row:
    backgroundColor: "{colors.paper}"
    textColor: "{colors.ink}"
    typography: "{typography.action}"
    rounded: "{rounded.control}"
    padding: "0px {spacing.compact}"
    height: 44px
  list-stack:
    padding: "{spacing.tight}"
  header:
    padding: "{spacing.column} {spacing.window-inline}"
  header-mark:
    backgroundColor: "{colors.paper}"
    textColor: "{colors.ink}"
    typography: "{typography.title}"
    rounded: "{rounded.control}"
    padding: "{spacing.chip-inline} {spacing.column}"
    height: 44px
  project-body:
    padding: "{spacing.main-top} {spacing.window-inline} {spacing.action-inline}"
  trail-band:
    backgroundColor: "{colors.paper}"
    textColor: "{colors.ink}"
    padding: "{spacing.compact} {spacing.content}"
  trail-container:
    padding: "0px {spacing.window-inline} {spacing.footer-bottom}"
  scene-label:
    backgroundColor: "{colors.paper}"
    textColor: "{colors.ink}"
    typography: "{typography.scene}"
    rounded: "{rounded.label}"
    padding: "{spacing.tag-block} {spacing.tag-inline}"
  scene-label-waiting:
    backgroundColor: "{colors.waiting}"
    textColor: "{colors.white}"
  scene-label-finish:
    backgroundColor: "{colors.paper}"
    textColor: "{colors.ink}"
    typography: "{typography.horizon}"
  scene-sky:
    backgroundColor: "{colors.sky}"
  scene-water:
    backgroundColor: "{colors.water}"
  scene-stone-done:
    backgroundColor: "{colors.primary}"
    textColor: "{colors.white}"
    typography: "{typography.scene}"
  scene-stone-running:
    backgroundColor: "{colors.paper}"
    textColor: "{colors.primary}"
    typography: "{typography.scene}"
  scene-stone-waiting:
    backgroundColor: "{colors.waiting}"
    textColor: "{colors.white}"
    typography: "{typography.scene}"
  scene-stone-unreached:
    backgroundColor: "{colors.ink}"
    textColor: "{colors.white}"
    typography: "{typography.scene}"
  scene-stone-project:
    backgroundColor: "{colors.paper}"
    textColor: "{colors.ink}"
    typography: "{typography.scene}"
  scene-stone-project-hover:
    backgroundColor: "{colors.finish}"
    textColor: "{colors.ink}"
  scene-ball:
    backgroundColor: "{colors.primary}"
  scene-stone-shadow:
    backgroundColor: "{colors.water-shade}"
  scene-water-lines:
    backgroundColor: "{colors.water-line}"
  scene-rays:
    backgroundColor: "{colors.rays}"
---

# DESIGN — ka-desk

**Status:** Settled
**Owner:** CDO
**Version:** 14 — follows UXD version 9: the instance screen and its project stones (RN-19), the path at the top with three names that can be pressed (RN-20), no running panel and the change's own walk beside the change's name (RN-21), a header that shows both states (RN-22), and a step's stone that tells its state by its colour and its ball (RN-23). Adds the stone and ball reading pairs and the product name plate's 44px minimum height.
**Inputs read:** DESIGN Settled (version 13), whole, baseline · answered DESIGN companion no Status line, preserved in `trail/design/cycle-12.md` · UXD Settled (version 9), whole · PRD Settled (version 11), § Core Features, § UX Notes and § Success Metrics re-read · the instance-screen proposal (`docs/proposals/2026-12-30_ka-desk-instance-screen/brief.md`) Proposed, and its `material/instance-screen.html`, read for the kind of screen only · the product's stylesheet (`products/ka-desk/web/src/style.css` lines 73–84, 391–434 and 586–649) and header (`products/ka-desk/web/src/view/header.ts`), no Status line · project card no Status line · finish line no Status line · project doctrine no Status line · visual restrictions Settled (version 2) · visual direction Settled (version 2) · earlier inputs as recorded in version 13, unchanged

This document owns ka-desk's visual values and their application. The frontmatter tokens are
normative; the tables below own depth, borders and motion that the format does not encode.
UXD § 9 owns the experience constraints. Production wording belongs to the verbal language.

## Overview

ka-desk uses one custom system built from primitives: the approved printed-poster landscape.
The journey stretches across water between two columns of working panels, both standing
straight; the depth lives in the scene, not in the panels (RN-16). The scene is
the signature; the controls are quiet, solid and easy to read. An owner looking up from another
window should first see what needs an answer, then where the work is going. This follows UXD
§§ 1, 4 and 9 and PRD § UX Notes, *The look is the approved look*.

The instance screen is the same place: the same sky, sun and water, with the instance's projects
as stones on the water and one panel that says the same in words (RN-19). Use the same panel and
control language for the instance screen, setup screens, lists and interruptions. When a new
case has no specific token, start with paper, ink, the body's reading size and the control's
outline. Add colour only for an existing role. Keep the scene behind the words. These are CDO
application choices, with their reasons in RN-3 and RN-4.

The visual medium is page elements and CSS depth in the desktop web surface; ADR-0006 and
ADR-0007 own its implementation choices. No component library supplies a second visual system.

## Colors

The palette comes from the approved material's `tokens.css:5–17`; `primary` is the format name
for that file's `progress`. White comes from the reference screen's filled controls
(`docs/proposals/2026-11-19_kensaiapp-management-app/material/reference/project-view-waiting.html:54`).
Those evidence files explain the values' origin; this document is the product's value authority.

| Role | Token | Application |
|---|---|---|
| Ordinary work | {colors.primary} | Done stones, the running ball, a running stone's words, the "Walk running" chip, seeds available to pick, ordinary primary actions and links. |
| Needs the owner | {colors.waiting} | Waiting fill, waiting stone, its ball and ripples, and the leading waiting panel's top edge. No other state uses it. |
| Waiting small text | {colors.waiting-text} | Waiting labels on paper. Use this darker red for text rather than the waiting fill. |
| Finish | {colors.finish} | Sun, finish marker and finish panel. Also the approved secondary-control hover, and a project stone's hover, as a temporary pointer treatment, not a state code. |
| Foreground | {colors.ink} | Reading text, outlines, hard shadows, stones not reached yet, and the ring and words of a project stone. |
| Reading surface | {colors.paper} | Every panel, input, scene label and the header's product-name plate; the running stone and every project stone. Opaque even over the rays. |
| Reversed text | {colors.white} | Text on waiting or progress fills, and the words on a done, waiting or not-reached stone; the approved neutral chip ground, including the header's neutral chips. |
| Supporting text | {colors.muted} | Paths, clocks, explanatory lines and secondary labels. Keep full opacity. |
| Soft line | {colors.line-soft} | Decorative unreached-chip outline only. Never a required control boundary, focus mark or sole state mark. |
| Sky and water | {colors.sky}, {colors.water} | Background planes, never a new status. |
| Cast shape | {colors.water-shade} | The stone's hard shadow on water; no required information. |
| Water strokes | {colors.water-line} | Decorative moving water strokes only. |
| Rays | {colors.rays} | The sun's rays only. No orange control or orange status. |

Use one day theme regardless of the operating system's appearance (UXD § 9). All semantic
states also have their word, with one exception: a step's stone on the path draws no word for its
state and tells it by its colour and the running stone's ball (*Scene stones* under *Components*;
RN-23). An unavailable waiting kind, an old reading, a refusal and a
missing tool use ink and muted text on paper, without the waiting colour unless the item itself
is an actual waiting item (UX-I7, UX-I9, UX-I10, UX-I17).

The component pairs in the frontmatter are the allowed reading pairs. Supporting text on a
finish panel uses ink, never muted. A stone's words stand on their own stone's flat colour, in the
pairs *Scene stones* gives; every other scene word always has an opaque label plate. No readable text sits directly over translucent rays or moving water. The header has no ground of its own:
each of its words stands on a plate (*Header* under *Components*). Hovering a filled button changes its
ground to ink and keeps white text. No state treatment lowers text opacity. These application
rules follow UX-A2 and the approved colour rules; RN-2 records their measured contrast.

## Typography

| Level | Where it is applied |
|---|---|
| {typography.headline-lg} | The leading waiting question or the next move; setup screen's main heading. |
| {typography.headline-md} | The station heading, the instance screen's panel heading and full-list heading. |
| {typography.headline-sm} | Seed and finish statements; smaller nested section headings. |
| {typography.title} | "KensaiApp", the path's first name, on {components.header-mark}, and short empty-state headings. |
| {typography.body} | Questions, reasons, reached-when text, answer and reason fields, setup instructions. |
| {typography.action}, {typography.action-strong} | Ordinary controls and filled primary controls respectively. |
| {typography.label} | Short panel eyebrows, with uppercase presentation only; never paragraph text or a file name. |
| {typography.chip} | Step and header state words. Raise filled state chips to weight 600, as in the references. |
| {typography.path} | File paths and technical step/change names, including the change in flight's name beside the open station. |
| {typography.scene} | Ordinary upright scene labels, and the words on every stone. A project stone's name line is raised to weight 700. |
| {typography.horizon} | Finish label in the scene's own coordinate system, before perspective. |

The pairing, body/label/heading sizes and fallback stacks are observed in the approved
`tokens.css:20–25`; the intermediate headings and paths are observed in the waiting reference
at lines 60, 161, 205 and 235. The scale follows reading roles rather than a mathematical ratio.
Scene labels may use the reference's local 23px waiting, 24px far-step and 30px station variants;
these sizes remain scene coordinates, never a reason to shrink a panel's text (waiting
reference, lines 118–144).

Load Space Grotesk 500/700 and Inter 400/500/600 from the font service, with immediate fallback
display. Keep the stacks in the tokens. A failed font load has no blocking notice and never
holds a control back (UX-I21). Let headings, questions and instructions wrap; no clipped fixed
line count. Paths wrap anywhere if necessary and the copy control remains a separate target.
Never scale down text to fit. Reflow after either font is available, at 200% text enlargement
and with the network absent (UX-A11). RN-3 gives the fitting choice's reason.

## Layout

The desktop frame follows the references: header first, two panel columns around the scene,
trail centred beneath. Header padding is {components.header.padding}; the body uses
{components.project-body.padding}; the footer uses {components.trail-container.padding}.
Each column starts at 320px and grows to 372px; the gap between columns is at least 16px.
The columns remain at the outside edges, leaving the extra width to the landscape. Within a
column, {spacing.column} separates panels, {spacing.content} separates their contents, and
{spacing.compact} separates related controls. These dimensions are observed in the waiting
reference at lines 49–60, 159, 174 and 259–260.

The following fit rules are CDO additions (RN-3), inside UXD § 4, UX-F7 and UX-A11:

- At widths below 960 CSS pixels, use one column and give the reading column the full
  available width. Use 16px window margins there. At an effective width of
  320px keep the same text and control sizes, wrap rows and scroll vertically only.
- At any width, if zoom, enlarged text or a font fallback makes the columns interfere with
  reading or focus, use the same single-column arrangement. The scene is cropped or reduced
  behind it; information in the panels is never cropped to preserve the landscape.
- Keep the header in the page layout above the open layer. It may wrap. The pause control
  remains reachable without covering the project's state. No fixed header overlaps focus.
  The header draws no strip on any screen: the scene, or on a screen with no scene the window's
  {colors.sky} ground, runs to the window's top edge behind it. When it wraps, each plate wraps
  whole onto the next row, a long state such as "State cannot be shown yet" wraps inside its own
  chip, and the ground shows only in the gaps between plates.
- Project content follows the UXD's order: waiting when present, the next move when no walk
  runs, the station with its change in flight and the change's own walk, seed, finish, then the
  seeds not yet picked and the trail. The left column holds what waits, the next move and the
  seeds not yet picked; the right column holds the station, the seed and the finish. No panel is
  drawn for what is running: it is on the stones and beside the change's name (RN-21). The two
  desktop columns are a visual placement, not a second reading or keyboard order.
- On a resting project remove only the waiting panel and put the next move first. When something
  waits and no walk runs, the next move panel stands right after what waits. While any walk runs
  there is no next move panel, and the left column closes up without leaving its space empty.
  Incomplete waiting information keeps its panel and its neutral explanation (UX-S3, UX-I17).
- The instance screen has one panel, in the left column's place and width: the line saying that
  what waits shows on each project's own view, then one line per project. There is no right
  column and no trail band; the landscape takes the rest of the width, and the stones are laid in
  the part of the plane the panel does not cover. Below 960px the panel takes the full reading
  width, as a project view's single column does, and the scene behind it may be covered or
  cropped, because every project opens from its name (UX-A11; RN-19).
- A compact seed list shows at most five rows, fewer if required to retain the first three
  parts within the opening window. Reserve the full-list control's height before allocating
  rows. If none fit, show the count and full-list control. The trail band shows counts and its
  opener, not a row per trail entry. Full lists have no visual row limit.
- A layer spans the body below the header, on opaque paper. Its heading, find field and close
  control precede the list. The list may scroll vertically. Setup screens use one panel up
  to 560px wide, centred horizontally below the same header; long errors grow vertically.
- The opening window and the success bars remain UX-I18's. At smaller sizes or enlarged text,
  allow vertical scrolling and keep the first part first; do not reduce type to manufacture a
  passing result. There is no fixed height on a question, answer, reached-when or error.

Only gap and padding use the frontmatter spacing values. A `panel-stack`, `panel-content`,
`chip-list` or `list-stack` component's padding token supplies its separation value; for a
stack this means gap, not an extra inset around every child. This is the schema mapping for
the values observed in the reference, not additional nested whitespace (RN-1).

## Elevation & Depth

| Treatment | Normative value and application | Ground |
|---|---|---|
| Panel outline | 1.5px solid ink | Approved `tokens.css:32`. |
| Panel shadow | 5px 5px, zero blur, ink | Approved `tokens.css:33`. Outer panels and the trail band only. |
| Main control shadow | 3px 3px, zero blur, ink | Approved `tokens.css:34`; main filled control and current project selector. |
| Scene-label shadow | 4px 4px, zero blur, ink | Approved `tokens.css:35`; opaque label plate. |
| Scene perspective | 1100px, origin at horizontal centre and horizon | Approved `tokens.css:39–40`; waiting reference line 27. |
| Horizon | 30% down the scene | Approved `tokens.css:40`. |
| Water plane | Tilt 64 degrees away; upright objects counter-rotate by the same angle | Approved `tokens.css:41`; waiting reference lines 29 and 36. |
| Water-stroke edge | Radial opacity mask: ellipse 52% by 90%, centred at 50% 62%; fully opaque through 30%, fading to transparent at 78% | Waiting, running and resting references, line 30; owner's answer, `trail/design/cycle-3.md:L10-L18`. |
| Pointer turn | Maximum 7 degrees on either axis; 300ms ease-out following | Approved `tokens.css:42`; waiting reference line 28 supplies duration. |
| Panel columns | No turn, left or right, at any window width | RN-16, the owner's answer of 2026-12-25; departs from `tokens.css:43` and the reference's turn of both columns. |
| Scene outline | 2px labels, 3px gate/ball/seed details, all ink | Waiting reference lines 37–46. |
| Layer order | Scene, reading panels, open body layer, header, focus ring | CDO choice; RN-4. |

Depth orders the steps from near to far, never the text's importance. Keep the foreground
panels stationary under pointer movement; only the scene turns. Clamp pointer turn before a
scene label could overlap a reading panel. The scene is not focusable and is hidden from
assistive technology (UX-A12, UX-A13), and it intercepts no input, with one exception: on the
instance screen each project's stone takes a pointer press and opens its project. It stays out of
the keyboard order and hidden from assistive technology, because the project's name in the panel
does the same (UX-I14; RN-19). A layer uses the same hard shadow as
a panel, with no glass or blurred backdrop. Nested sections use an ink rule and spacing,
not another shadow (RN-4).

No soft shadows, glow or blur; no blended colour ramp on a shape, with the water-stroke
opacity mask above as the specific soft-edge exception required by UXD § 9. Keep that mask's
soft edge as drawn in the reference; do not hard-clip it. This is the owner's resolved choice,
also carried by PRD version 8 (§ UX Notes; `trail/design/cycle-3.md:L10-L18`; RN-8).
Hard-edged rays may alternate their uniform colour with empty space. Opacity over time
remains limited to the approved entry and ripple motions; the water exception licenses no
other spatial fade (`trail/design/cycle-3.md:L10-L18`).

## Shapes

Use {rounded.panel} for outer panels and layers, {rounded.control} for buttons and fields,
{rounded.label} for scene labels, and {rounded.pill} for chips. These are the approved corners
(`tokens.css:28–31`), with fields/layers mapped by the CDO in RN-4. Interactive rectangles
keep the panel's ink outline, so neither the pale background nor a colour fill carries their
boundary alone. The finish bar, round stones, seed rings, sun and lanterns retain their
reference silhouettes; they do not borrow a button's radius.

The soft chip line has measured contrast 2.54:1 against paper (RN-2). It is decoration only:
the chip's word is required and fully legible. Any selectable chip instead takes a control's
ink outline and minimum target. Do not use the soft line for a field, a button or keyboard focus.

## Components

These are shared contracts, not a list of screens. Each applies wherever its role recurs.

**Reading panel.** Use {components.panel} for the waiting, next move, station, seed and
instance-screen panels and for setup and interruption panels. Use the heading level for its
importance, not the length of its title. A real leading waiting item has an 8px top edge in
waiting red, the darker waiting eyebrow and its state word. No panel has a blue top edge: there
is no running panel (RN-21). Other empty or unavailable panels keep an ordinary outline. The
finish statement uses {components.panel-finish}; its supporting text is ink. The outline, top
edge and text stay after motion ends (approved waiting reference lines 178–185; UX-S3–UX-S5).

**The change in flight.** It stands inside the station panel, after the station's "Reached when"
and path, separated from them by an ink rule and {spacing.content}, never by a nested shadow. Its
name is in {typography.path}, with its change request's path and copy control. While the change's
own walk runs, one wrapping line under the name holds the running step's role in body ink, once
the server gives it, and how long the run has gone in muted text; "Stop the walk" (or "Stop the
change") follows as an ordinary {components.button}, never waiting red. Its confirmation replaces
it in place with the shared confirmation contract. The word saying which step changed and when
stands on that line as a live change mark (*Motion*). When the change's own walk does not run, the
line and the stop are not drawn, and nothing holds their space. Every step's name and state for
screen readers is not drawn (RN-21).

**Action.** Use {components.button} everywhere an ordinary action is offered, including copy,
pause, close and secondary confirmation. Primary actions use {components.button-primary}; an
action on an actual waiting item uses {components.button-waiting}. Filled hover is
{components.button-filled-hover}; ordinary hover is {components.button-secondary-hover}.
Pressed state translates a shadowed control 2px down and right and reduces its shadow to
1px 1px; the label and target stay in their layout box. Keyboard activation has the same
feedback. This pressed treatment is a CDO choice (RN-4).

Every actionable target is at least 44px high and 44px wide; long labels wrap and grow taller.
The component height tokens are minimum heights, not clipping heights (approved
`tokens.css:36`, tightened from UX-A6). No icon-only copy, close or pause control: keep the
visible label required by UX-A10. A state chip without an action need not be 44px tall.

**Focus.** Keep a 2px paper separator around the control and a 3px ink outer ring. Allocate
space for the entire 5px treatment; it is never clipped by a panel or list scroller. The ring
is immediate, does not animate and stays visible on every fill. "Does not animate" means the
ring has no transition of its own when focus arrives or leaves; it does not hold the ring still
while its control moves. During a panel's entrance the ring rides with its control and is never
clipped (RN-13). Ink against the paper separator has the reading contrast in RN-2. On the
header, the ring stands over the moving scene: the paper separator keeps it apart from the control,
and the ink ring holds at least 3:1 against every colour the sky, the rays and the sun reach behind
it (RN-2). Where one of the scene's own ink lines (the ring, the sun's outline, the horizon) crosses
the focus ring, the paper separator carries the ring there, ink against paper at 17.30:1. This holds
at every window width, at every moment while the scene moves or turns, and with motion paused
(RN-17). Add no halo or other treatment for a crossing.
This CDO treatment extends the reference's 3px/2px focus geometry to filled controls; the reason is RN-4.

**Not offered and in progress.** When UXD says a move is withdrawn or not offered, replace it
with the reason; a grey button is not a substitute. When UXD retains a temporarily unavailable
control, use {components.button-unavailable}, a solid boundary and the visible reason. A
pending request is a text mark with its role/owner and time, not a spinning promise of success.
Old readings retain full text contrast and gain their old-reading word; no washed-out panel
(UX-I2, UX-I3, UX-I9, UX-I10).

**Field.** Answer, drop-reason, find and "Project name" fields use {components.field}; its
height is a minimum, not a fixed text box. Labels and help sit
outside the boundary. An answer or reason field has a minimum of three body lines, grows to
eight before its own vertical scrolling, and never shrinks the entered text. A find field and
the "Project name" field are one line. Error text stays adjacent, in ink on paper, naming the
affected field; retain the text and focus treatment. Sending retains the visible text at full
contrast while editing is unavailable. These sizes and treatments are CDO choices (RN-4); the
state behaviours are UX-S3a, UX-I4 and UX-I6.

The "Project name" field sits under its instance on the project list, beside the line saying
that instance's projects cannot be listed yet, with "Open the project" after it. Unlike an
answer, it stays editable while its named project is being read, because a second name replaces
the first (UX-F5 step 3). The "being read" line under the instance is the pending text mark of
*Not offered and in progress*, not a locked field. The server's refusal of a name sits under
the instance, adjacent to the field and naming it, in ink on paper, never in waiting red, with
the typed text and focus kept; the instance gains no "Missing" chip from it (UX-F5, UX-S9).
While the journey server cannot be reached, "Open the project" is replaced by its reason, as
*Not offered and in progress* says, and the field keeps its text (RN-12).

**A control waiting on its own empty field.** "Send" beside an empty answer field, "Drop the
change" beside an empty reason field and "Open the project" beside an empty "Project name" field
share one treatment. The control keeps its place and its label and uses
{components.button-unavailable} with its ink outline: no fill, no hover ground, no pressed
travel and no shadow. The empty field beside it, with its visible label, is the visible reason,
so no separate reason line is added. The first character typed gives the control its offered
treatment at once, with no motion, and emptying the field returns it. This is the only
unavailable control without a reason line of its own; a move the server withdraws still shows its
reason (UX-S3a, UX-I4, UX-F5 step 2; RN-12).

**Path and list row.** Use {components.path} beside a separate copy button in questions,
stations, trail entries and setup notices. Use {components.list-row} for project, seed and
trail choices, with an ink boundary on hover/focus and wrapping names. Row-to-row gap is
{spacing.tight}. Keep the given order; changes in data never scroll, sort or refocus a list
on the visual layer's initiative (UX-I11, UX-I14). A selected project gains its state word
and an ink outline, not only a new fill. Every instance on the project list carries "Remove from
the list" as an ordinary {components.button}, never waiting red or another danger colour, and its
in-place confirmation uses the same panel and action contracts as every other confirmation
(UX-I15; RN-12).

**State chip.** Use {components.chip} for unreached, missing, old and other neutral states;
{components.chip-progress} for running; {components.chip-done} for done; and
{components.chip-waiting} for actual waiting. Each includes its full state word. An open
station uses an ink-on-paper chip with an ink outline; yellow remains the finish role except
for the approved transient hover. RN-5 explains the reference's incidental yellow open-chip
and red open-station text. Chips wrap with {spacing.steps} between them; no horizontal strip
that hides steps.

**Header.** {components.header} has padding only, and no ground of its own, so nothing
readable sits directly on the scene behind it. Every word and control on it stands on an opaque
plate with the 1.5px ink outline. A plate's boundary is carried by whichever edge of that outline
clears 3:1 at each spot. Against the scene's colour fields (the sky, the rays and the sun) the
outline's outer edge carries it, and the plate's ground does not, since paper on sky is only 1.22:1
(RN-2). Where one of the scene's own ink lines (the ring, the sun's outline, the horizon) passes
behind a plate, the plate's opaque ground hides the line, and the outline's inner edge carries the
boundary there: ink against the plate's own ground, which is paper at 17.30:1, white at 17.96:1 or
the waiting fill at 3.61:1. The progress-filled "Walk running" chip is the one ground below 3:1
there (ink on progress is 2.30:1); it takes no action, its white word on progress at 7.81:1 is what
identifies it, and its outline is not required at a crossing. This holds at every window width, at
every moment while the scene moves or turns, and with motion paused. Add no halo, no new token and
no change to the scene's geometry for a crossing (RN-17). From left to right:

- **The path at the top.** Three names, each a control, in the order KensaiApp, the instance,
  the project; on the instance screen it ends at the instance (RN-20).
  - "KensaiApp" stands on {components.header-mark}: a paper plate with control corners and the
    title type, as the reference draws the product name. It is a control, so its height is a
    44px minimum, its hover is {components.button-secondary-hover}'s ground with ink words, and
    its press and focus follow *Action* and *Focus*. It keeps its plate, not a button's body type,
    so the path starts with the product's name.
  - The instance and the project are ordinary {components.button}s.
  - The last name, where the owner is, keeps the main control's 3px shadow (*Elevation & Depth*):
    the project on a project view, the instance on the instance screen. The shadow and the last
    place together show where the owner is; it is never shown by a colour.
  - The names sit {spacing.compact} apart, with no separator character between them. The path's
    plates have control corners and the state's chips are pills, so the path reads as one run of
    names and the state as something else.
- **The state, on a project view only.** One state chip with an ink outline for each state that
  holds: {components.chip-waiting} for "1 waiting on you" and every other count,
  {components.chip-progress} for "Walk running", and {components.chip-ink} for "Resting", "No
  journey yet", "Not read yet" and "State cannot be shown yet". When something waits and a walk
  runs, two chips stand side by side, the waiting chip first, then "Walk running", each on its own
  pill, never merged into one chip (RN-22). The neutral states take ink words here, not the muted
  words of a step chip. The instance screen's header has no state chip.
- **The marks beside the state.** They follow the last state chip. The change mark with its age
  sits on a {components.chip} of its own, and that chip rises with the mark (*Live state change*
  under *Motion*), so the words never leave their ground during the rise. The old mark sits on a
  {components.chip} of its own.
- **The pause control.** An ordinary {components.button}. "Motion paused" and "Motion reduced by
  macOS" beside it each sit on a {components.chip}.

No separator character is drawn between plates; the gap between them separates them. When the
header wraps, the path's names, the state chips and the marks wrap as whole plates in this order,
and two state chips may land on different rows. A word or control the header gains later stands on
a plate too, chosen from the components above by its role. The header stays above an open layer
(*Layer order*), on every screen (RN-15).

**Scene plate.** Use {components.scene-label}, its waiting variant and its finish variant on
upright labels. The plate remains opaque while moving and turning. Required state information
is also in the reading panels. The same geometry applies to station, finish and seed labels. A
stone's words have no plate (*Scene stones*). Scene objects are representations, not buttons,
except a project's stone on the instance screen (UX-S14, UX-A12; RN-19).

**Scene stones.** Every stone, on the path and on the instance screen, is the same flat ellipse,
260 by 110 before the tilt, one flat colour with its hard {colors.water-shade} cast shadow, and no
radius borrowed from a control. Its words stand upright on it in {typography.scene}, sized so the
scene's distance leaves every stone's words drawn at 12px on the screen, over the 11px floor. They
are lifted off the stone's surface before they are stood up, so no part of them sinks under it,
and they are painted over the stone's own ball. They stand on the stone's own colour, never over
the water, and are never cut. Stones stand in rows of about three across the plane, in the given
order, each stone farther than the one before even inside a row, so a row slants and every stone's
words are read whole (UX-A2).

A step's stone carries its step's name and no word for its state (RN-23). Its state is its colour,
and the ball on the running one:

| Step state | Stone | Words | Boundary against the water |
|---|---|---|---|
| Done | {components.scene-stone-done} | White on blue, 7.81:1 | Blue on water, 5.62:1 |
| Running | {components.scene-stone-running}, with a 4px ink ring and {components.scene-ball} standing on it | Blue on paper, 7.52:1 | The ink ring, 12.92:1 |
| Waiting on the owner | {components.scene-stone-waiting}, with its waiting ball and ripples | White on red, 4.98:1 | Red on water, 3.58:1 |
| Not reached yet | {components.scene-stone-unreached} | White on ink, 17.96:1 | Ink on water, 12.92:1 |

The ball is a mark, not only a motion. With motion paused or reduced it stands still at rest on its
stone, its foot on the stone, and is never taken away; the running stone stays told apart by its
paper and ring and its ball. Done stones lie before the running or waiting stone in the chain's
order and stones not reached yet after it. When a step changes while motion is stopped, the stones
take their new colours at once and the word beside the change in flight says which step changed;
nothing is drawn on the stone for it.

**The instance screen.** Each project is a stone, {components.scene-stone-project}: paper with
the running stone's 4px ink ring and ink words, because a project's stone carries no state by its
colour, and paper and ink are this system's starting point for a case with no role of its own.
Its words are two lines: the project's name, at weight 700, then its seed's name, or "No seed is
picked", "No journey yet" or the words saying its seed cannot be read, at weight 500. Each line is
one line, never cut; a stone with a longer line is drawn wider, from its 260px, to hold it, and the
row leaves a clear gap of water between stones. A project with any walk running carries
{components.scene-ball} on its stone, with the running ball's hop, and at rest when motion is
stopped; a project whose walk cannot be read carries none. No stone on this screen uses the waiting
colour, and none is blue or ink, because those are step states on the path.

A project's stone is a pointer target. Under the pointer its ground turns to
{components.scene-stone-project-hover}'s finish yellow, with the ring and the ink words kept
(11.61:1); pressing it opens the project, with no travel, because the stone lies on the tilted
plane and a step down would read as sinking. It is not focusable and has no focus ring: the
project's name in the panel is its keyboard twin (UX-I14).

The panel follows *Reading panel*. Its first line, saying that what waits on the owner shows on
each project's own view, is body text in muted on paper, with no waiting colour. Each project's
line is a {components.list-row}: the project's name as its control, then its seed's words in body
ink, then a state chip, {components.chip-progress} for "Walk running" and {components.chip} for
"No walk is running" or for words saying it cannot be read. A change on a line takes a live change
mark beside that line (*Motion*). With no projects, or while they are read or cannot be listed, the
panel holds the UXD's words in body ink, with "Open the project list" as an ordinary
{components.button} where the UXD offers it, and the scene is drawn as a project view's empty
scene is, with no stones (UX-S14, UX-S15; RN-19).

**Motion.** The timings below are observed in the approved `tokens.css:46–56` and reference
keyframes; the duty column applies them to this product. A timing is not a data-refresh rate.

| Subject | Duration and geometry | Duty and what remains readable |
|---|---|---|
| Rays | 140s linear turn; dashed sun ring 90s linear turn | Marks the horizon; every word stays on an opaque plate or on its stone's flat colour. |
| Sun | 6s ease-in-out, scale 1 to 1.035 and back | Holds the finish landmark; finish text does not swell. |
| Water lines | 9s linear, 46px forward travel | Shows the depth plane; no text is laid on the lines. |
| Waiting stone | 1.8s ease-in-out, scale 1 to 1.08 and back | Locates the waiting step; its state is also in the panel. |
| Waiting ripples | Three rings, 3.6s ease-out, staggered 1.2s; scale 1 to 5.5 while fading out | Locates the waiting step without moving its words. |
| Waiting ball | 2.2s ease-in-out, 16px rise and return | Same waiting step; label remains still relative to its plate. |
| Running ball | 1.1s ease-in-out, 36px hop when nothing waits | Locates the running step, whose name stands on its own stone; on the instance screen, a project whose walk runs. At rest it stands on its stone. |
| Seed ring | 4.4s ease-in-out, 9px bob | Shows an available seed; count and names remain in the panel. |
| Lanterns | 3.4s ease-in-out, 5 degrees each way | Locates the open station; its name plate stays upright. |
| Panel entrance | 0.8s, 22px rise with opacity; cubic-bezier(0.2, 0.7, 0.2, 1) | Establishes the panel layer; focus and controls work before it begins. The panel holding focus rises without fading. |
| Live state change | 240ms, 8px rise of the changed mark, then still | Points out a new state without moving a whole reading paragraph; the word and time stay. On the header the mark's own chip rises with it. |
| Leading waiting panel | 1.8s ease-in-out, 4px rise and return on the top-edge flag only | Makes any kind of waiting visible, including one with no corresponding stone; the question and field stay still. |

The entrance uses the reference's 60ms staggering, in reading order, capped at 300ms total.
It runs only on opening a screen, never on a poll. First input finishes the entrance
immediately (UX-I19). The panel that holds focus when the entrance starts enters at full
opacity: it keeps the 22px rise, the 0.8s duration, the curve and its place in the stagger, and
only the opacity change is dropped, so the focused control and its ring are visible from the
first frame (UX-I19, UX-A5). While it waits for its turn in the stagger it sits at its starting
point, 22px low, fully opaque. Every other panel keeps the rise with opacity. When no panel holds
focus, every panel fades and rises. Which panel holds focus is read once, when the entrance
starts; a focus change is first input and finishes the entrance (RN-13). A state change finishes within its duration even if later readings
arrive; clocks update without motion (UX-I8). RN-6 grounds the new live-change and flag values.

Waiting owns attention. While a waiting item exists, reduce the running ball's hop to 8px and
ambient travel amplitudes to one quarter; preserve their periods and the sun's landmark.
Waiting retains its full pulse and ripples. The same treatment applies when the leading waiting
item is a document, choice or gone walk; no waiting stone is invented for one. The flag is
that panel's moving part. Other recurring animations continue at the quieter amplitudes;
waiting alone never pauses them. Pause and reduced motion still stop all motion. The owner
confirmed this attention treatment, including the departure from the reference's unqualified
amplitudes (`trail/design/cycle-3.md:L22-L34`; PRD § UX Notes, version 8; RN-6).

Paused or reduced motion is static, with no entrance, hop, ripple, pointer turn or
transition. Set the scene to its unturned resting pose and every element to its readable
resting geometry; no partly transparent entrance is frozen halfway. A running or waiting ball
stays drawn, still, standing on its stone, because it is a state mark (RN-23). New states appear at
once with their persistent words. This stricter static choice fits UX-A7 and NFDR QC-13's
collision check (RN-7). Pause remains visible and usable in every screen and layer; macOS's
reduced-motion setting continues to override the toggle (UX-I16). No animation of luminance
flashes or alternating full-panel colour is used (UX-A8).

## Do's and Don'ts

- Do keep the waiting question or the resting project's next move first, readable and reachable.
- Do keep opaque paper behind every reading block; moving water and rays stay behind plates.
- Do stand every header word and control on its own outlined plate. Don't give the header a
  strip or any ground of its own, and don't draw a character straight onto the scene between plates.
- Do pair every state colour or movement with a word that remains after the movement ends. The
  one exception is a step's stone, which tells its state by its colour and its still ball and
  draws no state word; its state is in the station panel for screen readers.
- Don't draw a running panel or a blue top edge for running work; the stones and the line under
  the change's name carry it.
- Do hold text to 4.5:1 on its actual ground, and required outlines and focus marks to 3:1.
- Do keep all actions available during effects. First input completes the opening entrance.
- Do stop scene movement, entrances, pointer turning and transitions together when motion is
  paused or the operating system asks for reduced motion. Keep every state and action usable.
- Do keep focus entirely visible; wrap the columns into one before a target is covered.
- Don't turn, tilt or slant a panel column or a reading panel; only the scene behind them turns.
- Do allow 200% text enlargement and a narrow single column without losing a control or word.
- Don't use waiting red for a refusal, a missing capability, an open station or general danger.
- Don't introduce another theme, a glass surface, a blurred shadow, a soft glow or colour ramps;
  retain the reference's soft water-stroke opacity mask as the specific exception (RN-8).
- Don't communicate a result through an effect alone or show an asked-for move as completed.
- Don't make an owner wait for motion or use more than three flashes in any second.
- Don't put a scene object in the keyboard order or make its picture the only source of a fact.
  A project's stone on the instance screen takes a pointer press, and its name in the panel does
  the same.

These are ka-desk's application guardrails derived from UX-I2, UX-I7, UX-I19, UX-A1–UX-A13
and UXD § 9; they apply to setup, project views and open layers alike.

## DESIGN Review Notes

- **RN-1 — Evidence and schema mapping.** The approved material's token file is the value
  source (`docs/proposals/2026-11-19_kensaiapp-management-app/material/tokens.css:5–56`),
  authorized by UXD § 9. There is no product implementation in the intake listing
  (`rg --files products/ka-desk` returned documentation only). Primary renames progress;
  white, intermediate headings and observed spacing come from the reference HTML. Depth,
  shadows and motion stay in normative tables because the pinned format has no such token
  groups (`@google/design.md` 0.4.0, `spec --rules`). Component stack separation is mapped
  explicitly in Layout so schema padding fields do not silently become extra layout insets.
- **RN-2 — Measured reading pairs.** The sRGB relative-luminance calculation on the literal
  palette gives white/waiting 4.98:1, white/primary 7.81:1, ink/paper 17.30:1,
  muted/paper 7.60:1, waiting-text/paper 6.22:1, primary/paper 7.52:1 and ink/finish 11.61:1.
  Ink/sky is 14.23:1 and ink/water 12.92:1. For the header's plates, ink/white is 17.96:1 and
  muted/white 7.88:1. The rays composited over the sky at their 0.74 opacity give #E8935A, and
  ink against it is 7.48:1, so the focus ring's ink and every plate's ink outline clear 3:1
  against the sky, the rays and the sun at each moment. Paper/sky is 1.22:1, which is why a
  plate's outline, never its paper, carries its boundary against those fields. Where one of the
  scene's own ink lines crosses behind a plate or a focus ring, ink meets ink there, and the
  boundary is carried by the outline's inner edge against the plate's own ground (ink/paper
  17.30:1, ink/white 17.96:1, ink/waiting 3.61:1) or by the focus ring's paper separator
  (17.30:1). Ink/primary is 2.30:1, so the progress-filled chip's outline does not carry it at a
  crossing; that chip takes no action and its white word on primary (7.81:1) identifies it
  (RN-17). For the stones against the water, blue is 5.62:1, the waiting red 3.58:1 and ink
  12.92:1; paper on water is 1.34:1 and finish yellow on water 1.11:1, which is why a running
  stone and a project stone carry their boundary on their 4px ink ring, never on their ground
  (RN-23). White on ink is 17.96:1. The calculation linearizes sRGB channels at
  0.04045, weights them 0.2126/0.7152/0.0722 and divides the lighter luminance plus 0.05
  by the darker plus 0.05. These are calculated palette results, not a rendered-screen
  accessibility verdict. Line-soft/paper is 2.54:1, so that line is decorative only.
  Opaque plates and the paper focus separator make the moving scene irrelevant to reading
  contrast. The design reason is UX-A2: contrast must hold at each moment, not only in a still.
- **RN-3 — Fit and density, CDO choices.** The 960px breakpoint leaves room for the two
  observed columns and their scene; 16px narrow margins release reading width without
  shrinking type. The five-row cap follows the approved five-row short list and UX-F7;
  the available-height rule may lower it, never push the first parts away to honour the cap.
  The 560px setup panel makes instructions readable without pretending setup has a journey.
  Override of this call moves breakpoints, margins, short-list budgeting and setup width,
  not the approved palette or the UXD's reading order. Confirmed by the stand-in's answer,
  not the owner's (`products/ka-desk/docs/trail/design/cycle-1.md:L22-L29`, § 2.1).
- **RN-4 — Working controls, CDO choices.** Forms and layers use existing panel/control
  corners so the non-project screens belong to the same system. Three-to-eight-line text
  areas expose an answer without taking over the screen. The two-colour focus ring keeps
  a 3px visible edge on a blue or red button, where the reference's blue ring alone can
  merge with the fill. The pressed 2px translation expresses the hard shadow as physical
  travel without moving the layout target. Opaque layers and the explicit scene/panel/layer/
  header/focus order keep focus above depth. No new colour is needed. Override moves form
  sizes, focus, press and layer treatments together. Confirmed by the stand-in's answer,
  not the owner's (`products/ka-desk/docs/trail/design/cycle-1.md:L31-L39`, § 2.2).
- **RN-5 — Roles outrank incidental sample styles.** The waiting reference at line 237
  colours an open station red, and at line 204 colours an open chip yellow. The approved
  material README § Colour gives red only to waiting, and UXD § 9 makes that exclusive.
  An open station is not a waiting item. Its word therefore uses ink; a station that actually
  waits can carry a separate waiting mark. Yellow's hover treatment is expressly observed
  in the reference's `.btn:hover`, not a new semantic state. This preserves the palette and
  the authoritative role rules instead of copying incidental mock content.
- **RN-6 — Attention and live changes, CDO choices.** The reference gives running a 36px hop
  even beside a waiting item's 16px ball and an 8% stone pulse. UX-I7 requires waiting to
  lead, including waiting with no stone. A moving 4px top flag leaves the question still;
  quarter-amplitude ambience and the 8px running hop subordinate everything else without
  changing the approved periods. The owner confirms this change to the reference's
  unqualified amplitudes: other animations quiet down without completely stopping
  (`products/ka-desk/docs/trail/design/cycle-3.md:L22-L34`, § 2.3).
  Live state marks use 240ms/8px because repeating the 800ms entrance on a frequently
  updating screen would keep it in arrival. The persistent word outlasts it (UX-I8).
  The live-change mark is confirmed by the stand-in's answer, not the owner's
  (`products/ka-desk/docs/trail/design/cycle-2.md:L43-L52`, § 2.4), independently of the
  waiting-attention treatment. The owner's confirmation of flag geometry and conditional
  amplitudes does not re-choose that live-change mark. PRD version 8 carries the continuing,
  quieter animation requirement (§ UX Notes; `trail/prd/cycle-8.md` § 4.1).
- **RN-7 — Static paused state.** UX-A7 permits at most a fade while motion is stopped;
  it does not require one. Choose immediate static updates so the words appear at once
  and every kind of motion has one answer. The sibling NFDR QC-13 requires no animation
  running under pause or reduced motion, so this choice causes no collision with it.
  The scene keeps depth through its ground plane and hard silhouettes even without movement;
  the bound depth/3D/motion direction permits its fenced static state
  (`system/experience/visual_direction.md:41–44`; inherited, not re-chosen).
- **RN-8 — Owner-resolved soft water edge.**
  Keep the approved reference's radial opacity mask, because the owner explicitly chooses
  the reference, including its soft water edges, over the contradictory written rule
  (`products/ka-desk/docs/trail/design/cycle-3.md:L10-L18`, § 1.1).
  PRD version 8 carries that precedence (§ UX Notes; `trail/prd/cycle-8.md` § 4.1).
  UXD version 5 § 9 now states the same soft-edge exception and continuing-motion requirement.
  The mask geometry is observed identically in all three reference screens at line 30;
  this exception applies only to the decorative water strokes. Palette, timing, opaque
  reading plates and the hard construction of other shapes retain their existing rules.
- **RN-9 — Scope and inherited limits.** The finish line reads the PRD's success bars;
  no account, instance-creation, main screen over all the instances or on-call surface is
  designed here (`system/projects/ka-desk/finish_line.md` § Done is every success bar in the PRD;
  UXD § 10). The instance screen for one instance is now in the PRD and is designed (RN-19); until
  version 13 this note excluded every whole-instance surface, because the PRD held none.
  The inherited direction contributes depth, 3D, motion and purposeful effects;
  its token categories are explicitly absent, so no palette is inherited from it
  (`system/experience/visual_direction.md` § Overview, § Colors–Components).
  The visual fence's effects, contrast, pause, flash and reduced-motion limits are
  realized in this product's guardrails and contracts
  (`system/experience/visual_restrictions.md` § 2). The bound direction's reason is the
  instance's design showcase; foreground words remain useful while the scene carries it.
- **RN-10 — Critique of the first-authoring plan.** The cream and Inter are evidence,
  not a freely selected generic palette and pairing. A default dashboard would flatten
  the water and turn the two columns into cards on a grid; that fails UXD § 9. The
  scene remains the one signature. Added controls use its existing ink/paper construction
  rather than another accent, a soft shadow or a radius chosen by a library. Only the
  conditional motion treatment is the added aesthetic risk, confirmed by the owner in
  `trail/design/cycle-3.md:L22-L34`, § 2.3.
- **RN-11 — Format check.** The owner authorizes registry access for
  `npx @google/design.md@0.4.0 lint products/ka-desk/docs/DESIGN.md`
  (`trail/design/cycle-4.md:L21-L25`, § 1.2). On 2026-12-08 that command returned
  `summary: {errors: 0, warnings: 0, infos: 1}`, again on version 6 the same day, again on
  version 7 on 2026-12-10, again on version 8 on 2026-12-23, and again on versions 9, 10 and 11
  on 2026-12-25. The sole info, `token-summary`, counted 14 colors, 12 typography scales, 4
  rounding levels, 15 spacing tokens and 39 components (37 until version 9 added `header-mark` and
  `chip-ink`). Version 14 adds seven components, the four step stones, the project stone, its
  hover and the ball, so the format's contrast check covers every stone's words. On 2026-12-31
  the same command on version 14 returned `summary: {errors: 0, warnings: 0, infos: 1}`, the info
  counting 14 colors, 12 typography scales, 4 rounding levels, 15 spacing tokens and 46
  components.
  There are no warnings requiring acceptance. The component reading pairs expose their
  contrast to this check; rendered-screen accessibility remains the requirement in UX-A1/A2.
- **RN-12 — The project-name field and the empty-field control.** UXD version 7 adds a
  "Project name" field and "Open the project" under an instance whose projects the journey server
  cannot list (UX-F5, UX-S9, UX-A4, UX-A10, UXD RN-30), and "Remove from the list" on every
  instance (UX-I15, UXD RN-31). The design language, written off UXD version 5, gave the field no
  contract. The one-line field, the editable-while-read exception, the refusal in ink on paper,
  the shared empty-field treatment and the ordinary remove button are confirmed by the stand-in's
  answer, not the owner's (`products/ka-desk/docs/trail/design/cycle-5.md` § 2.1), which left the
  empty-field treatment to this run. One line, because a project's name is a single word and
  Enter in the field opens it (UX-F5 step 2). Editable while read, because the second name
  replaces the first (UX-F5 step 3); locking it as an answer locks would break that step. Ink on
  paper, because a refusal is not something waiting on the owner and *Colors* already gives a
  refusal ink and muted text. The empty-field control keeps its place in
  {components.button-unavailable} rather than appearing on the first keystroke: appearing would
  shift the row under the caret as the owner types, and a held, outlined, unfilled control shows
  where the field leads. The empty labelled field beside it already says what is missing, so a
  reason line would repeat it. No motion on the change, because typing is not a journey state
  change: the live-change mark would fire on every first character and compete with the leading
  waiting item, which must move more than anything else (UX-I7). The instance direction's
  "more motion" line may be replaced, and is replaced here for that reason. No new token is added.
  A remove button in danger red would give a red meaning other than waiting, which *Colors* and
  the Don'ts forbid, so removal is an ordinary action whose confirmation keeps the instance first.
- **RN-13 — The focused panel's entrance.** *Motion* gave every panel a rise with opacity, and
  *Focus* kept the ring immediate and unanimated; neither said which yields for the panel that
  holds focus when the entrance starts. UX-I19 places focus before the entrance starts, so a panel
  starting at opacity 0 would hide the focused control and its ring, against UX-A5 and this
  document's own Do's. The opacity yields, and only for that panel. Dropping the panel's entrance
  altogether would also keep focus visible, but it would take the entrance away from the panel the
  owner reads first and break the panel layer's shared arrival; removing only the fade is the
  smaller departure. A ring that rides with its moving control does not breach *Focus* or UX-A13,
  which forbids moving a control out of reach once a transition ends and allows movement while it
  runs. The entrance lasts 0.8s and any key, press or focus change ends it. This is the product's
  existing reading (`products/ka-desk/web/src/motion/entrance.ts` lines 44–50), made the language's
  ruling. Decided by the stand-in's answer, not the owner's
  (`products/ka-desk/docs/trail/design/cycle-6.md` § 3.1; reasoning in
  `products/ka-desk/docs/trail/design/self_answer-8.md`). No token changes. What would reopen it:
  a rendered check showing a 22px moving ring is hard to follow.
- **RN-14 — No clouds.** The scene draws no clouds. The owner, trying the app on 2026-12-14,
  said the clouds were still there despite an earlier request to remove them (the project's
  feedback record, `system/projects/ka-desk/docs/feedbacks/after Mark every change of state live/feedback.md`
  line 11 as committed). The ruling that writes this into the design language is the stand-in's answer, not
  the owner's (`products/ka-desk/docs/trail/design/cycle-7.md` § 3.1; reasoning in
  `products/ka-desk/docs/trail/design/self_answer-9.md`); it records the owner's stated wish
  rather than making a new call. This departs from the approved reference screens, which draw
  four drifting clouds, on this one element; the straight panel columns are the only other
  departure (RN-16), and every other part of the reference baseline stands (UXD § 9). Nothing replaces them: the flat {colors.sky} plane above the horizon holds
  the sky, and the sun and its turning rays mark it, as the *Sun* and *Rays* rows of *Motion*
  already say. Drift leaves the paused-state list because no remaining motion drifts. The
  waiting rule's quarter amplitudes still govern the water lines and the seed bob. An empty
  scene is water and horizon only (UX-S14), which is now true of the drawing as well. No token
  changes. A run that reads the reference screens must not put the clouds back from them: this
  note outranks the reference on clouds. What would reopen it: the owner asking for clouds, or
  for something else in the sky.
- **RN-15 — The header has no strip.** The owner, trying the app on 2026-12-25, said the white
  strip along the top was not nice and asked for the moving sun to reach the top of the window.
  The ruling that writes this into the design language is the stand-in's answer, not the owner's
  (`products/ka-desk/docs/trail/design/cycle-8.md` § 3.2; reasoning in
  `products/ka-desk/docs/trail/design/self_answer-10.md`). It brings this document back to the
  approved reference rather than away from it: the reference header sets no ground, lies over the
  sky and the turning rays, and gives each thing on it an opaque ground of its own
  (`project-view-running.html` lines 158–170; resting reference line 130 for the ink-word neutral
  chip). Versions 1 to 8 put the header on {colors.paper}; that strip departed from the
  reference, and it is gone on every screen. `components.header` keeps its padding only. Its text
  colour and type move to {components.header-mark}, because a header with no ground can carry no
  reading pair of its own, and the product name's paper plate is where that pair now sits; the
  plate's padding is the reference's 9px by 14px. {components.chip-ink} records the neutral
  header chip's ink words as a component pair, so the format's contrast check covers it; no colour
  token is added. Every header word stands on a plate so that UX-A2's contrast at any moment holds
  whatever the rays do behind it: the words sit on paper, white or a solid fill, and RN-2's pairs
  apply unchanged. The change mark has a chip of its own that rises with it, because a mark rising
  inside a shared chip would pass its words over the scene for part of the 240ms rise. The
  reference's "/" between the name, the instance and the project is drawn straight on the sky and
  is not kept, since nothing readable sits directly on the scene; the gap between plates does its
  work. The layer order, the header's place above an open layer (UXD § 4) and its words (UX-S2,
  UX-I16, UX-I17) are unchanged. A run that reads an earlier version must not put the strip back
  from it. What would reopen it: the owner asking for a ground behind the header again, or a
  rendered check finding a header word or outline below its contrast bar over the scene.
- **RN-16 — Both panel columns stand straight.** The owner, trying the app on 2026-12-25,
  said: "the right panel on the right side looks not straight" (quoted in
  `products/ka-desk/docs/trail/design/cycle-9.md` § 3.1). Version 10 straightened the right
  column on the stand-in's answer, not the owner's (`products/ka-desk/docs/trail/design/cycle-9.md`
  § 2.1; reasoning in `products/ka-desk/docs/trail/design/self_answer-10.md` and
  `self_answer-11.md`): it is one panel nearly as tall as the window, and a 5-degree turn in 1400px
  perspective slants a panel's top and bottom edges, and the lines of text near them, more the
  taller the panel is. A smaller angle would still slant it, so the remedy that fits the owner's
  words is no turn. The owner then ruled on the left column: "Straight. The left panel column
  stands straight too, so both columns match." (owner's answer;
  `products/ka-desk/docs/trail/design/cycle-10.md` § 3.1). So no panel column turns, at any width,
  and the two sides of the frame match. This departs from the approved reference screens and
  `tokens.css:43`, which turn both columns, on that one element; RN-14 records the reference's one
  other departure. The instance direction's binding line on depth, 3D, motion and effects is still
  met, because the scene carries them: its 1100px perspective, the tilted water, the pointer turn,
  the hard shadows and every motion in *Motion* are unchanged. Its tie-break toward more depth is
  marked `may be replaced`, and the owner's answer replaces it here
  (`system/experience/visual_direction.md` § Overview; inherited, not re-chosen). Nothing else moves:
  the panels already stay still under the pointer, the pointer-turn clamp holds, focus is never
  clipped, the entrance and its stagger are unchanged, and the narrow and single-column layouts were
  already flat. No token changes. The UXD, from its version 8, no longer says how the panel columns
  stand and leaves that value to this document: its VARIANCE row rests on the scene's own depth,
  and UX-A5 and UX-A11 no longer name a turned column (UXD RN-32). A run that
  reads the reference screens or an earlier version must not turn either column back from them.
  What would reopen it: the owner asking for a column's turn back.
- **RN-17 — Where the scene's ink lines cross behind the header.** The scene draws its own lines
  in the same ink as the header's plate outlines and the focus ring: the ring's 3px dashed
  outline, the sun's 2px outline and the horizon's 3px line (*Elevation & Depth*). In a narrow
  window the ring and the sun reach the header's first row of plates, and under a header that
  wraps tall at 200% text the horizon can pass behind a plate at any width
  (`products/ka-desk/web/src/style.css`, `.scene-horizon` and `.scene-ring`, lines 506–544). Where
  one crosses, ink meets ink at about 1:1, so versions up to 11 overstated RN-2 in saying every
  plate's outline clears 3:1 over the scene at each moment. The rule now stated in *Header*,
  *Focus* and RN-2 is the stand-in's answer, not the owner's
  (`products/ka-desk/docs/trail/design/cycle-11.md` § 3.1; reasoning in
  `products/ka-desk/docs/trail/design/self_answer-15.md`): a plate's boundary is carried by
  whichever edge of its outline clears 3:1 at that spot. The plate's opaque ground hides a line
  passing behind it, so the line touches the outline only where it crosses it, and the outline's
  inner edge still meets the plate's own ground there. The focus ring is held the same way by its
  paper separator. The progress-filled chip is the one ground below 3:1 at a crossing; it takes
  no action and its white word identifies it, and WCAG 2.2 1.4.11 asks 3:1 only of what identifies
  a control or its state. Every control's boundary and the focus ring still hold 3:1 at every spot,
  as UX-A2 asks. A separating halo around each plate was weighed and not taken: it is a new look
  the reference does not draw, it would edge back toward the header ground the owner removed
  (RN-15), and paper on sky at 1.22:1 would not help a plate's edge against the sky. Keeping the
  scene's lines out of the header's band in a narrow window was weighed too, and would not cover a
  tall-wrapping header in a wide window. No token, no new treatment and no change to the scene's
  geometry. What would reopen it: a rendered check showing that a plate's edge cannot be made out
  at a crossing, for example where the horizon lies along a filled chip's edge.
- **RN-18 — A stone's words need no plate.** The owner, trying the app on 2026-12-30, said
  "the step name should be on the stones. white on the blue, blue on the current white." The
  rule that every scene word has an opaque plate kept a stone's words off the stone, because
  nothing but a plate stood between a word and the moving water. A stone's own flat colour is an
  opaque ground behind its words, so the reason for the plate holds without one: white on
  {colors.primary} is 7.81:1 and {colors.primary} on {colors.paper} is 7.52:1 (RN-2), both over
  4.5:1, and no readable text sits over rays or moving water. The plate rule stays for every
  other scene word, such as a gate's name. The words take {typography.scene}, sized so each stone's words
  are drawn at 12px on the screen whatever its distance (the 11px floor holds on every stone), and
  a larger stone, 260 by 110 before the tilt, in rows of about three, holds the longest words
  inside its own shape. No token
  changes. What would reopen it: a rendered check showing that a stone's words cannot be read
  against its colour at some moment of a ball's hop.
- **RN-19 — The instance screen.** The owner asked for a screen for one instance with its projects
  as stones that can be clicked, each showing the seed its project is on, and chose that a stone
  also shows when its project's walk runs, with what waits and on-calls left out (owner's answer,
  `products/ka-desk/docs/trail/design/cycle-12.md` § 3.1, citing `trail/prd/cycle-9.md` § 4.1 and
  `trail/prd/cycle-10.md` §§ 2.2–2.3). UXD version 9 states the screen (UX-F10, UX-S15, RN-37), and
  its § 9 asks that it follow the approved look's rules, with the projects as stones on the same
  water. So the screen reuses the project view's scene, stone geometry, ball, panel and row
  contracts, and adds no colour. The calls this run made, each a CDO choice: *a project stone is
  paper with the ink ring and ink words*, because blue and ink already mean done and not reached on
  the path, red means waiting, and Overview's fallback for a case with no role is paper and ink. A
  project stone without a ball looks like a running step's stone without its ball; the two never
  share a screen, and the ball alone means running on both. *Its hover is the finish yellow*,
  because a stone that can be pressed is a control in the scene, and yellow is this system's
  pointer hover for an ordinary control. *No press travel*, because the stone lies on the tilted
  plane. *Two lines, name in 700 and seed in 500*, so names can be scanned across the water. *A
  wider stone for a longer line*, because a seed's name has no length limit and a cut word or a
  word over the water would break UX-A2. *One panel in the left column's place*, because the left
  column is where a project view's reading starts, and the landscape takes the rest. The
  instance-screen proposal's picture shows the kind of screen meant and supplies no value here: it
  is proposed, not approved, and it colours stones by on-calls, which this version leaves out. What
  would reopen it: the owner asking for another stone colour, or a rendered check finding a
  project stone's words cut or over the water at some window width.
- **RN-20 — The path at the top.** The path reads KensaiApp, then the instance, then the project,
  and each name can be pressed (owner's answer, `products/ka-desk/docs/trail/design/cycle-12.md`
  § 3.2, citing `trail/prd/cycle-9.md` § 4.1 and `trail/prd/cycle-10.md` § 2.1; UX-I23). Version 13
  already drew the three names as plates, with "KensaiApp" not a control. It now is one, so
  {components.header-mark} gains the 44px minimum height every target in this document holds, and
  takes the ordinary hover, press and focus. It keeps its title-type plate so the product's name
  still opens the path. The main control's 3px shadow, which marked the open project, now marks
  whichever name is last, so the instance screen shows where the owner is the same way. RN-15's
  ruling that no separator is drawn on the sky is kept: a "/" between plates would sit straight on
  the scene. The run of control-cornered plates against the pill-shaped state chips keeps the path
  apart from the state. What would reopen it: the owner asking for a drawn separator, or a check
  finding the path does not read as one line of names.
- **RN-21 — No running panel; the change's own walk beside its name.** The *Running now* panel
  goes, the step names stand on the stones, and the change's name moves to the right column beside
  the open station, with the running step's role, how long the run has gone and "Stop the walk" for
  the change's own walk only (owner's answer, `products/ka-desk/docs/trail/design/cycle-12.md`
  § 3.3, citing `trail/prd/cycle-10.md` § 4.1 and `trail/prd/cycle-11.md` § 2.1; UX-F2, UX-S5,
  UX-I1). So the running panel's blue top edge is removed, *headline-lg* no longer names a running
  step, and the next move panel shows only when no walk runs (UX-S4). The change sits inside the
  station panel under an ink rule, because a nested section uses a rule and spacing, not a shadow
  (RN-4). The stop is an ordinary button, because red is only waiting's and the stop's confirmation
  already asks first (UX-I4). The role and the time share one wrapping line, the time in muted text
  as every clock is. No token changes.
- **RN-22 — Two state chips at once.** When something waits and a walk runs, the header says both,
  "1 waiting on you" first, then "Walk running", and says a walk runs whichever walk it is (owner's
  answer, `products/ka-desk/docs/trail/design/cycle-12.md` § 3.4, citing `trail/prd/cycle-11.md`
  § 2.3; UX-S2, UX-I17). Each state keeps its own chip, so each keeps its own reading pair, red with
  white and blue with white, and the waiting chip comes first in reading order and on screen. One
  chip holding both would need a second colour inside a pill. The marks follow the last chip, and
  a wrapping header wraps each chip whole. No token changes.
- **RN-23 — A step's stone tells its state by colour and ball.** A stone carries its step's name
  and tells done from running by its colour and by the ball on a running stone, which stays when
  motion is stopped. The state words go to screen readers and are not drawn, and when a step
  changes while motion is stopped, a short word beside the change in flight says so (owner's
  answer, `products/ka-desk/docs/trail/design/cycle-12.md` § 3.5, citing `trail/prd/cycle-11.md`
  § 2.4; UX-A3, RN-36 of the UXD). The four step colours are the product's own: done blue, running
  paper with an ink ring, not reached ink (`products/ka-desk/web/src/style.css` lines 586–620), and
  waiting red, which the waiting stone already had (*Colors*). This run records each as a component
  so the format checks its words: white on blue 7.81:1, blue on paper 7.52:1, white on red 4.98:1,
  white on ink 17.96:1. The words on a stone not reached yet are white on ink, as the product
  draws them (lines 623–647); version 13 named only the done and running pairs. Every stone holds
  3:1 against the water through its colour or its ring (RN-2). The ball's still pose under pause is
  written down because it is now a state mark and not an effect. What would reopen it: a check
  showing that, with no running or waiting stone, a done stone and one not reached yet cannot be
  told apart without seeing hue, which the UXD sends to the owner.

## Traceability

| UXD constraint | How this document satisfies it |
|---|---|
| § 9: custom approved poster system, own primitives, no third-party system | Overview names one system; all values derive from the approved material or stated CDO additions. |
| § 9: a shape's solid colour, dark outline, hard shadow; no glow/blur/colour fade except soft water-stroke edges | Colors and Elevation retain the construction and the water mask. RN-8 records the owner's answer in `trail/design/cycle-3.md:L10-L18`; UXD version 5 and PRD version 8 carry the same exception. |
| § 9: preserve the reference baseline; improvements preserving it are welcome, including quieter continuing background motion | Observed palette, type, corners, depth and periods are retained. The owner confirms the attention-amplitude change in `trail/design/cycle-3.md:L22-L34`; RN-6 and the conditional motion contract apply it without stopping background animations while motion is enabled. The reference's clouds are left out at the owner's request (RN-14), and its turned panel columns both stand straight at the owner's word (RN-16): these are the two departures from its drawn elements. The header's ground returns to the reference's: no strip, each word on its own plate (RN-15). |
| § 9: one theme, no following macOS dark appearance | Colors specifies one day theme for every screen. |
| § 9: waiting colour only for waiting; most prominent motion; missing kinds get neither | Waiting variants, neutral unavailable state, conditional attention contract; RN-5 and RN-6. |
| § 9: words accompany meaning; text pairs satisfy UX-A2 including moving grounds; the one exception is a step's stone | Component pairs, RN-2 calculations, opaque scene plates, an opaque plate under every header word with the scene behind the header (RN-15), persistent state words and two-colour focus. A step's stone tells its state by its colour and its still ball, with its words on the stone's own colour (*Scene stones*; RN-23). |
| § 9: the instance screen belongs to the same place, its projects stones on the same water | The same scene, stone geometry, ball, panel and row contracts; project stones in paper and ink, no new colour; the proposal's picture read for the kind of screen only (RN-19). |
| § 9: all motion stoppable; every motion states its duty and retained information | Motion table, static paused/reduced contract and input-skippable entrance. |
| § 9: two service-loaded typefaces, usable Mac fallbacks | Typography tokens, listed weights, fallback wrapping and network-absent fitting rule. |
| § 9: UX-A6 targets and slightly rounded panels/buttons | Shapes plus minimum 44px controls; corners retained from approved material. |
| § 9: design language sets no wording | Typography and component contracts apply roles to UXD-provided words; no production-copy standard is set. |
| UX-A1/A2: WCAG 2.2 AA, text 4.5:1, required non-text 3:1 | Guardrails, measured reading pairs, ink control outlines, focus separator, opaque plates; where the scene's ink lines cross behind the header, the outline's inner edge or the focus ring's separator carries the boundary (RN-17). Rendered contrast at the extremes remains required; palette arithmetic alone is not that check. |
| UX-A3: redundant state information; the stones on the path the one exception | Full state words stay visible across normal, old, partial and static states. A step's stone draws no state word; its colour, its ring and its ball, still under pause, carry it, and the station panel says it to screen readers (RN-23). The instance screen's stones carry no state by colour, and their facts stand in the panel (RN-19). |
| UX-F2, UX-S4, UX-S5: no running part; the change's own walk beside the change's name; the next move only when no walk runs | No running panel or blue top edge; the change in flight inside the station panel with its role, run time and ordinary stop button; the left column closes up while a walk runs (RN-21). |
| UX-S2, UX-I17: both state words when something waits and a walk runs | Two chips, the waiting chip first, each with its own reading pair; no state chip on the instance screen (RN-22). |
| UX-I23: the path at the top, each name a control | "KensaiApp" on its plate with a 44px minimum and control states; instance and project as ordinary buttons; the last name keeps the 3px shadow; no separator drawn on the scene (RN-20). |
| UX-F10, UX-S15: the instance screen | One panel of project lines with progress or neutral chips; project stones as pointer targets, not focusable, with a finish-yellow hover and no travel; the ball for any running walk; empty, loading and unlisted states in the panel over an empty scene (RN-19). |
| UX-A4/A5: keyboard reach, visible unobscured focus | Shared target/focus contract and reading-order reflow; no scene target; the panel holding focus enters without fading (RN-13). |
| UX-A6: target size and no dragging required | 44px minimum actions, wrapping labels, list and copy controls remain ordinary targets. |
| UX-A7: pause and dynamic reduced motion; every control still works | Static resting geometry across all motion; pause always reachable, macOS override retained. |
| UX-A8: no excessive flashing | No alternating whole-surface luminance effects; explicit flash ceiling in guardrails. |
| UX-A9: changes announced without moving focus | State marks remain textual; visual changes do not independently refocus or reorder; UXD owns announcement behaviour. |
| UX-A10: names, labels, errors and page/state identity | Visible action labels, external field labels including "Project name", adjacent error text naming its field, header state remains above a body layer. |
| UX-F5, UX-S9: the "Project name" field and "Open the project" while the server cannot list projects | One-line {components.field}, editable while its name is read, pending text mark, refusal in ink on paper with text and focus kept, withdrawn control replaced by its reason; RN-12. |
| UX-S3a, UX-I4, UX-F5: a control offered only once its field holds text | One shared empty-field treatment in {components.button-unavailable}, the labelled empty field as its visible reason; RN-12. |
| UX-I15: "Remove from the list" on every instance | Ordinary {components.button} and the shared confirmation contracts, never a danger colour; RN-12. |
| UX-A11: 200% text, reflow, one direction of scrolling | Single-column fallback, unchanged type size, wrapping controls and vertical scrolling. No column is turned at any width (RN-16). |
| UX-A12: scene decorative to assistive technology | No scene focus; no scene input but the instance screen's pointer-only project stones; panels carry equivalent information. |
| UX-A13: effects hide nothing and block nothing | Opaque plates, bounded pointer turn, focus above depth, immediate input and skipped entrance; the focus ring rides with its control only while the entrance runs (RN-13). |

## Attribution

Format and lint rules: Google's DESIGN.md, `@google/design.md` 0.4.0,
https://github.com/google-labs-code/design.md. The authoring lens credits its anti-default
calibration and signature discipline to `anthropics/skills`, `skills/frontend-design/SKILL.md`;
its one-system/default-tell discipline to `Leonxlnx/taste-skill`, SKILL.md §§ 0.D and 2 (MIT);
and its observation/basis/consequence gate to `ibelick/ui-skills`, `create-design-md` (MIT).
Those are credits for the supplied lens, not additional visual systems or unread evidence
for this product's values.
