# Self-answer report — DESIGN.md

## Header

- **Companion:** `products/ka-desk/docs/DESIGN_open_issues.md`
- **Document:** `products/ka-desk/docs/DESIGN.md`
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-25
- **Sources re-read:** None. The answer rests on the owner's words as item 3.1 quotes them, the
  design language (version 10), the UXD (version 7), the PRD's *The look is the approved look*,
  the product's stylesheet and the project's own records. All of these are in this repository.

## Items worked

None this run.

## Left for the owner

### 3.1 — The owner sees the right panel as not straight, and the design language turns both columns

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write the design language
- **Verdict:** left for the owner
- **Why:** The item now asks one thing: does the left panel column stand straight too? The right
  column's half is settled. `DESIGN.md` version 10 stands it straight at every width (RN-16, the
  *Right panel column* row at line 401). The item's heading still names both columns, and this
  run may not edit it, so read it as asking about the left column only. Its *Where it shows* line
  matches version 10: the *Left panel column* row is at line 400, § *Overview* at line 262 and the
  narrow-width rule at line 354.

  This is the owner's call, for two reasons I can name.
  1. The PRD makes the approved reference screens the expected look (§ UX Notes, *The look is the
     approved look*, owner-confirmed). Those screens turn both columns. The owner has departed from
     them twice, on the clouds (RN-14) and on the right column (RN-16), and each time on their own
     words. Nothing the owner has said covers the left column. Standing it straight on a stand-in's
     answer would be the first departure from the approved look that the owner did not ask for.
  2. The session put this exact proposal to the owner on 2026-12-25 ("both columns stand straight,
     so the two sides match"), and the owner neither agreed nor objected. That question is still
     open with them.

  Nothing has changed since the last round left this item for the owner (`self_answer-11.md`). No
  commit since then mentions the left column. The project's feedback record does not either: its
  one "left column" line, from 2026-12-14, is about the unavailable messages crowding the waiting
  panel, not about how the column stands. I checked the commits since the right column was settled,
  the project's journey and its feedback files.

  One fact bears on when the owner can best decide. The app does not draw the straight right column
  yet. `products/ka-desk/web/src/style.css` still turns both columns (lines 795 and 802), and the
  build is the seed's work, named in the item's *Tracked by* line. So the owner has not yet seen the
  right column straight beside a turned left one. One look at that will settle it more surely than
  any reasoning here.

  On the failure paths, either answer holds. Below 960px, or under zoom, enlarged text or a font
  fallback, both columns are already flat. Under pause or reduced motion the turn was never motion.
  The panels stay still under the pointer, and the pointer-turn clamp holds for a panel of any
  shape. Focus is never clipped either way.
- **The answer I would have given:** Stand the left column straight too, so both sides match. The
  turn worked as a pair: two columns turned toward the centre, framing the scene like the wings of a
  stage. With the right column straight, one turned column on the left makes the frame lopsided,
  and that reads as a mistake rather than a choice. The UXD calls the approved frame "balanced left
  and right" (line 57). The left panels have the same 5-degree slant. It shows less only because
  each panel is short, and next to a straight right panel the owner is likely to see them as
  crooked too. The showcase does not need the panels turned to have depth. The scene keeps its
  perspective, its tilted water and its turn toward the pointer. The design language already says
  depth orders the steps and never the text, so flat panels suit the reading layer.

  In `DESIGN.md` this would mean: the two column rows become one *Panel columns* row reading "No
  turn, at any window width". § *Overview* stops calling the left column turned. The narrow-width
  rule has no turn left to remove. RN-16 widens to both columns, and its "until the owner rules on
  it" clause goes. RN-14 and the *Traceability* row still count two departures from the reference
  (clouds, and now both columns). The UXD would then be owed a change: UX-A11's "the turned columns
  flatten" and line 57's turned, balanced frame would describe something the product no longer has.

  What would tip me the other way: the owner, seeing the straight right column in the app, saying
  they like the left turn as it is. Their objection was to one side only, and keeping the left
  turned keeps the approved look wherever they have not asked for a change.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

None this run.
