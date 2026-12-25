# Self-answer report — DESIGN.md

## Header

- **Companion:** `products/ka-desk/docs/DESIGN_open_issues.md`
- **Document:** `products/ka-desk/docs/DESIGN.md`
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-25
- **Sources re-read:** None. Both answers rest on the owner's words as the items quote them, the
  design language, the UXD, the PRD, the approved reference screens and the product's own code, all
  in this repository.

## Items worked

### 2.1 — The right panel column stands straight at every width

- **Bucket:** 2. Choices to confirm (moved there out of item 3.1, which sat under 3. Raised from
  downstream)
- **Verdict:** answered
- **Why:** The right panel column stands straight at every width. This is the half of item 3.1
  that the owner's own words settle. The other half, whether the left column stands straight too,
  stays in 3.1 for the owner (see *Left for the owner*). This half now sits as item 2.1, with its
  confirm-or-override slot empty, so the next round decides it, as the skill requires for a half
  that is split off. Section 2 read "None." before, and that line was replaced by the item, since
  it would otherwise sit above an item and say there is none.

  *Why the item splits.* Item 3.1 holds two questions. Does the right column stand straight? Does
  the left one too? They can be separated: the right goes straight whatever happens to the left,
  because the owner said so of the right alone. They also belong to different seats. The right is
  a call the owner has already made ("the right panel on the right side looks not straight", app
  trial of 2026-12-25, quoted in the item). Writing down a call the owner made is this seat's
  work, as RN-14 did for the clouds. The left is a departure from the approved look that the owner
  has not made. The PRD's UX Notes make the approved look the baseline, so a departure from it is
  the owner's. The session put that question to the owner on 2026-12-25, and the owner did not
  answer it. That unanswered question is the ground I cannot see, and I can name it.

  *Against the settled record.* The reference screens turn both columns
  (`project-view-running.html` lines 175 and 204), so a straight right column departs from them.
  The departure is the owner's own, made after the PRD and the UXD, and the PRD gives the visual
  call to the design language. So the design language is the one place it must be written, with a
  Review Note telling later runs not to restore the turn from the reference screens. The UXD needs
  no change. Line 57 describes the approved look, which still turns both columns. UX-A11's "the
  turned columns flatten" stays true while any column turns. I came close to raising a UXD change
  and did not, because no reader of the UXD alone is misled.

  *Why the slant shows most on the right.* The app turns the right column as one panel spanning
  rows 1 to 5, held open to nearly the window's height (`products/ka-desk/web/src/style.css`
  lines 783–806). It turns each left panel on its own, and each is short. A 5-degree turn in
  perspective slants a panel's top and bottom edges more the taller the panel is. So the owner
  saw the slant on the right and not on the left.

  *On the failure paths.*
  - *Empty:* the right column always holds the station, seed and finish parts. A straight panel
    with little in it is still a panel.
  - *Absent:* below 960px, or under zoom or enlarged text, both columns are already flat (§
    *Layout*). The only change there is the wording of that rule.
  - *Stale:* the app still turns the right column (`style.css` lines 801–802). Removing the turn
    is build work for the seed named in the item's *Tracked by* line, not the design language's.
    The reference screens keep drawing the turn, and the Review Note is what stops a later run
    copying it back.
  - *Concurrent:* the right panel already stays still under the pointer. The clamp on the pointer
    turn is stated as "never overlap a reading panel", so it holds for any panel's shape.
  - *Refused:* under pause or reduced motion nothing turns anyway. A panel that is straight has
    nothing to rest from.

### 3.2 — The owner wants the scene to reach the top of the window, and the design language puts the header on paper

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write the design language
- **Verdict:** answered
- **Why:** The header loses its paper ground. The scene reaches the top of the window, and every
  word and control on the header stands on an opaque plate of its own, with an ink outline. No
  colour token is added.

  *Seat.* The owner made the call ("i think that the top white strip isn't nice. Let the moving
  sun go all the way to the top", app trial of 2026-12-25, quoted in the item). How the header
  then stays readable is a design-language question, and that is this seat's. The answer commits
  no person, money or outside party. It also agrees with the approved look: the reference header
  sets no ground and lies over the sky and the rays, and each thing on it has an opaque ground of
  its own (`project-view-running.html` lines 158–170). So answering it brings the design language
  back to the reference rather than away from it.

  *What stands on what, and why.* The answer follows the reference wherever the reference draws
  the thing. The product name sits on a paper plate with an ink outline and control corners
  (reference line 160). The instance and the project are ordinary buttons, and the open project
  keeps the main control's shadow (lines 162–163). The state is a chip: blue for "Walk running"
  (line 167) and white with ink words and outline for "Resting" (resting reference line 130).
  For the words the reference does not draw, the same rule applies: each gets an opaque plate
  from the components the design language already has. Waiting takes the waiting chip, because a
  waiting count is an actual waiting item. "No journey yet", "Not read yet" and "State cannot be
  shown yet" take the neutral chip, because *Colors* gives an unavailable or unknown state ink and
  muted words on a pale ground, never the waiting red. The change mark gets its own chip, which
  rises with it. If the mark rose inside a shared chip, its words would pass over the scene for
  part of the 240ms rise, which breaks UX-A2's "at any moment". The old mark is already a white
  chip in the app (`style.css` lines 402–408). "Motion paused" and "Motion reduced by macOS" are
  plain words today, so they get a chip too. The reference has a "/" between the name, the
  instance and the project, drawn straight on the sky. The app has no "/", and the answer says
  nothing readable sits on the scene, so none is added.

  *Contrast.* The words sit on paper, white or a solid fill, so the measured pairs in RN-2 hold
  whatever the rays do behind them: muted on white is about 7.9:1, ink on white about 18:1. The
  focus ring's outer ink ring stays above 3:1 against the sky (about 14:1) and against the rays
  over the sky (about 7:1, my calculation). Its paper separator keeps it apart from the control in
  any case.

  *Against the settled record.* The UXD says the header is on every screen and stays above an
  open layer (§ 4). Neither depends on a paper ground. The layer order in *Elevation & Depth*
  (scene, reading panels, open layer, header, focus ring) is unchanged. *Colors* already forbids
  readable text straight over the rays, and this answer is how the header keeps that rule without
  its strip. The PRD's header note is about words, not ground.

  *On the failure paths.*
  - *Empty:* the screens with no project (first use, missing tools, choosing a core) show only
    "KensaiApp" and the pause control. Both are plated, and the page behind them is the sky
    (`style.css` lines 41–58), so the rule holds with or without the scene drawn.
  - *Absent:* with the server unreachable the header keeps its words marked old. The old mark is
    plated.
  - *Stale:* a word added to the header later is covered by the closing rule: it stands on a plate
    too.
  - *Concurrent:* at narrow widths or with enlarged text the header wraps. Each plate wraps whole,
    a long state such as "State cannot be shown yet" wraps inside its chip, and the scene shows
    only between plates. With a layer open, the header still sits above it.
  - *Refused:* under pause or reduced motion the rays stop and the plates stay. Nothing on the
    header relies on motion.

  *Considered and not raised.* The UXD is not owed a change. It never states the header's ground.

## Left for the owner

### 3.1 — The owner sees the right panel as not straight, and the design language turns both columns

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write the design language
- **Verdict:** left for the owner
- **Why:** What is left of this item is only whether the left column stands straight too. The
  other half, the right column standing straight, moved to item 2.1, where the next round decides
  it. This remainder is the owner's for two named reasons. First, the PRD makes the approved look,
  which turns both columns, the baseline, so only the owner departs from it. Second, the session
  put exactly this question to the owner on 2026-12-25, and the owner neither agreed nor objected.
  Until the owner answers, the left column keeps its turn. The item's heading still names both
  columns, and this run may not edit it, so read it as asking about the left column only.
- **The answer I would have given:** Stand the left column straight too, so both sides match. The
  turn only makes sense as a pair: two columns turned toward the centre, like wings framing the
  scene. The UXD describes that frame as "balanced left and right" (line 57). With the right
  straight, a lone turned left column makes the frame look lopsided. The left panels carry the
  same 5-degree slant, which only shows less because each one is short. Once the right panel
  stands straight beside them, the owner is likely to see the left ones as crooked too. The
  showcase's depth does not depend on the panels. The scene keeps its perspective, its tilted
  water and its turn toward the pointer. The design language already says depth orders the steps,
  never the importance of the text, so flat panels suit the reading layer. In the design language
  this would mean the *Panel columns* row reads "no turn", § *Overview* drops "turned", and the
  narrow-width rule has no turn left to remove. What would tip me the other way: the owner, seeing
  the straight right column, saying they like the left turn as it is. The owner objected to one
  side only, and keeping the left turned keeps the approved look on that side.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

- **products/ka-desk/docs/DESIGN.md** — `<CORE>/launchers/skill/launcher.sh product-design ka-desk`
