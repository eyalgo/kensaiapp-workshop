# Self-answer report — DESIGN.md

## Header

- **Companion:** `products/ka-desk/docs/DESIGN_open_issues.md`
- **Document:** `products/ka-desk/docs/DESIGN.md`
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-25
- **Sources re-read:** None. Both answers rest on the owner's words as item 3.1 quotes them, the
  design language (version 9), the UXD, the PRD, the approved reference screens, and the product's
  own stylesheet and checks. All of these are in this repository.

## Items worked

### 2.1 — The right panel column stands straight at every width

- **Bucket:** 2. Choices to confirm
- **Verdict:** confirmed with addition
- **Why:** The right panel column stands straight at every width, as the draft proposes. Three
  things are added. They are consequences the draft did not follow through, not a different answer.

  *Seat.* This is mine to answer. The owner, trying the app on 2026-12-25, said "the right panel
  on the right side looks not straight" (item 3.1 quotes it). That names a fault in one element.
  The design language's job is to record the call, as RN-14 did for the clouds. The answer commits
  no person, money or outside party. Taking a smaller angle instead would still leave the panel
  slanted, so it would not answer what the owner said. Standing it straight is the remedy that fits
  the words.

  *Is the draft sound?* Its grounds hold, and I checked each one at its source:
  - The app turns the right column as one panel spanning grid rows 1 to 5, held open to
    `calc(100vh - 250px)` by `.parts::before`, and turns it `rotateY(-5deg)` about its right edge
    (`products/ka-desk/web/src/style.css`, the `@container (min-width: 60rem)` block). Each left
    panel is turned on its own and is short. A 5-degree turn in 1400px perspective slants a panel's
    top and bottom edges more the taller the panel is, so the owner sees the slant on the right.
  - The panels stay still under the pointer. The pointer turn is clamped "before a scene label
    could overlap a reading panel", which holds for any panel shape. Below 960px both columns are
    already flat (`DESIGN.md` § *Elevation & Depth*, § *Layout*).

  The draft does not reach three places, and these are the additions:
  1. `DESIGN.md` says twice that the clouds are the reference's only drawn departure. The
     *Traceability* row for § 9's reference baseline says "the one departure from its drawn
     elements (RN-14)". RN-14 says the clouds depart "on this one element only; every other part of
     the reference baseline stands". A straight right column makes both false the moment it is
     folded, so each has to name it as a second departure. If they were left as they are, a later
     run reading either sentence would treat the reference's turned right column as binding and
     put the turn back.
  2. The *Panel columns* row's *Ground* column today cites only the approved token file and the
     reference lines. For the right column it has to cite the new Review Note, which states the
     owner's ruling. Without that, the row's value and its stated ground disagree.
  3. The new Review Note has to say what would reopen it, as RN-13, RN-14 and RN-15 each do.
     The answer is the owner asking for the right column's turn back. Item 3.1, about the left
     column, does not reopen it, because the owner's word on the right stands whatever they say of
     the left.

  *Against the settled record.* The PRD makes the reference screens the expected baseline and
  welcomes improvements that preserve it (§ UX Notes, *The look is the approved look*). Departing
  from the reference on one element, at the owner's own word, is what RN-14 already does for the
  clouds, so this has precedent in the document. The UXD does not require the turn. Line 57
  describes the approved look's frame, which still turns both columns. UX-A5 names a turned column
  only as something that must not cover focus. UX-A11's "the turned columns flatten" stays true
  while the left column turns. So no UXD change is owed now. I came close to raising one on line 57
  ("two columns of panels that turn toward the centre") and did not, because it describes the
  approved look rather than the product. If item 3.1 is answered "straighten the left too", UX-A11
  will then describe a turn the product no longer has, and a UXD item will be owed at that point.

  *Item 3.1 is answered separately.* 3.1 is left for the owner (see *Left for the owner*). This
  item does not depend on it: the right column goes straight whatever happens to the left.

  *On the failure paths.*
  - *Empty:* the right column always holds where the project stands and the finish line. A straight
    panel with little in it is still a panel.
  - *Absent:* below 960px, or under zoom, enlarged text or a font fallback, both columns are already
    flat. Only the wording of that rule changes, from "both column turns" to the left column's turn.
  - *Stale:* the app still turns the right column, and two of the product's own checks assert it
    does. One is the scenario "In a wide window, both columns turn toward the centre and the trail
    band does not turn" in `.behave/features/ka_desk_stands_the_project_view_in_its_turned_frame.feature`
    (lines 43–58). The other is the UI test `both_columns_face_the_centre_and_the_trail_band_is_not_turned`
    in `web/tests/ui/frame.test.ts`. Changing them is build work for the seed named in 3.1's
    *Tracked by* line. It is not the design language's work, and the Review Note need not name
    them. The reference screens keep drawing the turn, and addition 1 is what stops a later run
    copying it back.
  - *Concurrent:* the panel entrance (a 22px rise) and the pointer turn are unchanged. A panel with
    no turn has one less transform to compose with the entrance's rise.
  - *Refused:* under pause or reduced motion the column turn was never motion and stays as drawn.
    A straight panel looks the same moving or still.

## Left for the owner

### 3.1 — The owner sees the right panel as not straight, and the design language turns both columns

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write the design language
- **Verdict:** left for the owner
- **Why:** All that is left of this item is whether the left column stands straight too. The
  right-column half was split out as item 2.1 by the run before this one (`self_answer-10.md`),
  and this run confirmed it (see *Items worked*). The left column is the owner's call, for two
  reasons I can name. First, the PRD makes the reference screens, which turn both columns, the
  expected baseline (§ UX Notes, *The look is the approved look*, owner-confirmed), so only the
  owner departs from them. Second, the session put this exact question to the owner on 2026-12-25
  ("both columns stand straight, so the two sides match"), and the owner neither agreed nor
  objected. That unanswered question is the ground I cannot see. Nothing since then records an
  answer: the commits after it, the project's records and the feedback files say nothing of the
  left column. Until the owner answers, the left column keeps its turn. The item's heading still
  names both columns, and this run may not edit it, so read it as asking about the left column
  only.

  *The item's supporting text is now out of date.* Its *Where it shows* line gives `DESIGN.md`
  lines 387, 255 and 345. Version 9 moved them: the *Panel columns* row is at line 399, the
  *Overview* sentence at 262 and the narrow-width rule at 353. The sections it names are still
  right. Correcting the line numbers is `product-design`'s job on its fold, not this run's.
- **The answer I would have given:** Stand the left column straight too, so both sides match. The
  turn works as a pair: two columns turned toward the centre, framing the scene like wings. With
  the right column straight, a lone turned left column makes that frame lopsided. The left panels
  have the same 5-degree slant, which only shows less because each panel is short. Once the right
  panel stands straight beside them, the owner is likely to see the left ones as crooked too. The
  showcase's depth does not need the panels turned. The scene keeps its perspective, its tilted
  water and its turn toward the pointer, and the design language already says depth orders the
  steps, never the importance of the text, so flat panels suit the reading layer. In `DESIGN.md`
  this would mean the *Panel columns* row reads "no turn", § *Overview* drops "turned", and the
  narrow-width rule has no turn left to remove. The UXD would then be owed a change, because
  UX-A11's "the turned columns flatten" would describe nothing. What would tip me the other way:
  the owner, seeing the straight right column in the app, saying they like the left turn as it is.
  The owner objected to one side only, and keeping the left turned keeps the approved look on that
  side.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

- **products/ka-desk/docs/DESIGN.md** — `<CORE>/launchers/skill/launcher.sh product-design ka-desk`
