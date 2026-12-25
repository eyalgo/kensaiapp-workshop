# Self-answer report — DESIGN.md

## Header

- **Companion:** `products/ka-desk/docs/DESIGN_open_issues.md`
- **Document:** `products/ka-desk/docs/DESIGN.md`
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-25
- **Sources re-read:** None. The answer rests only on records in this repository: the owner's words
  as item 3.1 quotes them, the design language (version 10), the UXD (version 7), the PRD's
  *The look is the approved look*, the product's stylesheet, and the project's feedback records.

## Items worked

None this run.

## Left for the owner

### 3.1 — The owner sees the right panel as not straight, and the design language turns both columns

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write the design language
- **Verdict:** left for the owner
- **Why:** The item now asks one thing: should the left panel column stand straight too? The right
  column is already settled. `DESIGN.md` version 10 stands it straight at every width (RN-16, the
  *Right panel column* row at line 401). The item's heading still names both columns, and this run
  may not edit it, so read it as asking about the left column only. Its *Where it shows* line
  matches version 10 as it stands. The *Left panel column* row is at line 400, § *Overview* at
  line 262 and the narrow-width rule at line 354.

  This call is the owner's. I can name three grounds that only the owner holds.
  1. The PRD makes the approved reference screens the expected look, and it makes the owner's own
     judgement of the running app the bar for it. See § UX Notes, *The look is the approved look*
     ("The design is the material"), and § Success Metrics, *Shows the design* ("the owner's
     sign-off is the bar"). Both are owner-confirmed in `trail/prd/cycle-8.md` § 4.1. Those screens
     turn both columns. Each departure so far rests on the owner's own words: the clouds (RN-14) and
     the right column (RN-16). Nothing the owner has said covers the left column. A stand-in answer
     that straightened it would be the first departure from the approved look that the owner did not
     ask for.
  2. The session put this exact proposal to the owner on 2026-12-25: both columns straight, so the
     two sides match. The owner neither agreed nor objected, so that question is still open with
     them.
  3. The owner has not yet seen the layout they would be judging. `products/ka-desk/web/src/style.css`
     still turns both columns (lines 795 and 802). Building the straight right column is the work of
     the seed named in the item's *Tracked by* line. Until it is built, nobody has seen a straight
     right column beside a turned left one.

  This is not one of the three kinds of item a stand-in must answer. It is not file housekeeping,
  not a KensaiApp rule, and not a technical choice for another step. It is what the product looks
  like to its user.

  Nothing has changed since the last two rounds left this item for the owner (`self_answer-11.md`,
  `self_answer-12.md`). The only commits since `self_answer-12.md` touch the verbal language. I
  found nothing new in the project's feedback records either. The lines there about slanted panels
  are the 2026-12-14 review by a Claude session, not the owner, and they concern the tall right
  panel: "should scroll inside a fixed height, or stand unturned" (`feedback.md` lines 87–90). Its
  one "left column" line is about unavailable messages crowding the waiting panel.

  I also checked whether `UXD.md` is owed a change now. It describes two turned columns, "balanced
  left and right" at line 57, and its requirement UX-A11 says "the turned columns flatten". Line 57
  describes the approved look, and that look is unchanged. UX-A11 still holds for the left column,
  which is still turned. So no fact in the UXD is false yet, and I raised nothing. If the owner
  straightens the left column, both lines become owed a change.

  Either answer holds on the failure paths. Below 960px, or under zoom, enlarged text or a font
  fallback, both columns are already flat. Under pause or reduced motion the turn was never motion.
  The panels stay still under the pointer, the pointer-turn clamp holds for a panel of any shape, and
  focus is never clipped either way.
- **The answer I would have given:** Stand the left column straight too, so both sides match. The
  turn was drawn for a pair: two columns turned toward the centre frame the scene like the wings of
  a stage. With the right column straight, a single turned column on the left makes the frame
  lopsided, and that reads as a mistake rather than a choice. The UXD calls the approved frame
  "balanced left and right" (line 57). The left panels carry the same 5-degree slant. It shows less
  only because each panel is short, and next to a straight right panel it is likely to look crooked.
  The showcase keeps its depth without turned panels: the scene keeps its perspective, its tilted
  water and its turn toward the pointer. And the design language already says depth orders the
  steps, never the text, which suits a flat reading layer.

  In `DESIGN.md` this would mean four things.
  1. The two column rows of *Elevation & Depth* become one *Panel columns* row reading "No turn, at
     any window width".
  2. § *Overview* stops calling the left column turned, and the narrow-width rule has no turn left
     to remove.
  3. RN-16 widens to both columns, and its "until the owner rules on it" clause goes.
  4. RN-14 and the *Traceability* row still count two departures from the reference: the clouds, and
     now both columns.

  The UXD would then be owed a change at line 57 and UX-A11.

  What would tip me the other way: the owner, once they have seen the straight right column in the
  app, saying they like the left turn as it is. Their objection was to one side only, and keeping
  the left column turned keeps the approved look everywhere they have not asked for a change. The
  quickest way to settle this is for the owner to look at the built app once the right column stands
  straight.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

None this run.
