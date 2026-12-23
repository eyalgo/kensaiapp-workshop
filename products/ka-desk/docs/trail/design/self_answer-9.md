# Self-answer report — DESIGN.md

## Header

- **Companion:** `products/ka-desk/docs/DESIGN_open_issues.md`
- **Document:** `products/ka-desk/docs/DESIGN.md`
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-23
- **Sources re-read:** None. The answer rests on the owner's recorded feedback, the design language,
  the UXD, the PRD, the approved look and the product's own code, all in this repository.

## Items worked

### 3.1 — The owner asked for the clouds to be removed, and the design language keeps them

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write the design language
- **Verdict:** answered
- **Why:** The scene has no clouds, and nothing new takes their place. The design language drops the
  *Clouds* row from its *Motion* table, drops "drift" from the paused-state list, and adds a Review
  Note recording the owner's ruling and where it came from. No token changes.

  *Seat.* The edit lands in the design language: the *Motion* table and the paused-state paragraph.
  The answer commits no person, money or outside party. It is a matter of taste, but the owner has
  already made that call. On 2026-12-14, trying the app, the owner said the clouds are still there
  despite an earlier request to remove them. The project's feedback record carries that, line 11
  as committed in `073b9a30`. The same folder's animation notes repeat it: "They are no longer part of
  the look." So this run is not taking a taste call the owner kept for themselves. It is writing down
  a call they already made, and that is this seat's work. I could not find the earlier request in
  any file. Nothing turns on that: the 2026-12-14 statement asks for removal by itself.

  *The question, read again.* There is no draft to weigh, so it is answered from scratch. The item
  asks two questions with the same seat: does the scene have clouds, and if not, what holds the sky
  plane in their place. Both are answered here.

  *Why nothing replaces them.* The owner asked for the clouds to go, not to be swapped for something
  else. Inventing a replacement would be a new aesthetic call the owner never asked for. The design
  language already holds the sky without clouds. The sky is its own flat plane, `{colors.sky}`, a
  background plane (*Colors*). The horizon sits 30% down the scene (*Elevation & Depth*). The sun
  and its rays are the horizon's landmark and the largest motion on the screen. The *Rays* row's duty
  is "Marks the horizon", and the *Sun* row's is "Holds the finish landmark". The clouds' stated duty,
  "Establishes the sky plane", is therefore already met by what stays.

  *Against the settled record.* The PRD's UX Notes and UXD § 9 make the reference screens "the
  expected baseline". The reference screens draw four clouds, and rule 4 of the approved look's
  README begins "Clouds drift". So removing them departs from the baseline. That departure is the
  owner's own, made after the PRD and the UXD were written, and the PRD gives the visual call to the
  design language ("the design language records the visual call"). The design language is therefore
  the one place the departure needs to be written, and the Review Note is what stops a later run
  reading the reference screens and putting the clouds back. That is what happened once already. A
  build unit's change request took the clouds from DESIGN.md's motion row
  (`journey/tobiishi/trail/2026-12-10_set-the-scene-moving-and-let-it-stop/change_request.md`
  line 8). I was close to raising a matching change on the PRD, as the soft water edge was carried
  there (RN-8). I did not, because the PRD names no cloud and gives the visual call to this document,
  so no reader of the PRD alone is misled. What would tip it is a later run restoring the clouds from
  the PRD's "looks and moves as the approved look shows". The UXD needs nothing. Its scene state,
  UX-S14, never lists clouds: an empty scene is "water and horizon only". Nothing in the motion rules
  depends on the clouds. The waiting rule's "ambient travel amplitudes to one quarter" still governs
  the water lines and the seed bob. The pause rule still stops everything.

  *On the failure paths.*
  - *Empty:* with no journey, UX-S14 shows water and horizon only. Without clouds that is now
    literally true of the drawing too.
  - *Absent:* while the sun and rays are not yet built (the feedback record notes they are missing),
    the built sky is a plain plane with nothing moving in it. That is a gap in the build, not in the
    language. The language already specifies the sun and rays, and the journey carries building them.
  - *Stale:* the built scene still draws two clouds (`products/ka-desk/web/src/view/scene.ts` lines
    5–6 and 32–35), and a test still asks for at least one
    (`every_scene_draws_at_least_one_cloud_wholly_above_the_horizon_with_no_reading_too`, named in
    the motion unit's change design). Both follow from the old language. Taking them out is build
    work that the seed named in the item's *Tracked by* line carries. It is not the design language's
    to do.
  - *Concurrent:* waiting, running and resting look the same in the sky. The clouds carried no
    state, so no state loses its sign.
  - *Refused:* under pause or reduced motion nothing moves anyway. Dropping "drift" from that list
    takes away a motion that no longer exists and adds nothing.

  *Considered and not raised.* The same feedback record shows the built water lines at 6 pixels
  where the reference screens draw 2. DESIGN.md does not state the stroke width. I did not raise
  that on this document. It is a build defect the feedback record already gives the journey, and the
  reference screens state the width. It does not meet the prompt's bar of a false fact, an unfolded
  upstream change or a contradiction.

## Left for the owner

None this run.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

- **products/ka-desk/docs/DESIGN.md** — `<CORE>/launchers/skill/launcher.sh product-design ka-desk`
