# Self-answer report — ka-desk UX Design Specification

This report records one stand-in round on the UXD's open-issues companion. It confirmed the
companion's one item, that the UXD stops describing turned panel columns, and added two things. The
VARIANCE row leaves how the columns stand to the design language, and the change cites the owner's
answer where it was given. It opened no companion.

## Header

- **Companion:** `products/ka-desk/docs/UXD_open_issues.md`
- **Document:** `products/ka-desk/docs/UXD.md`
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-25
- **Sources re-read:** None. The answer rests only on documents in this repository: the owner's
  answer in the design language's trail, the design language and the UXD.
- **Inputs read:** UXD Settled (7), whole · the UXD companion, whole · DESIGN Settled (11), § Overview,
  § Layout, § Elevation & Depth's *Panel columns* row, § Do's and Don'ts, RN-14 and RN-16
  (`products/ka-desk/docs/DESIGN.md:L252, L262-L263, L343-L370, L400, L607-L608, L762-L826`) · the
  owner's answer at its source, `products/ka-desk/docs/trail/design/cycle-10.md` § 3.1 (L36-L43) · the
  run that opened this companion, `products/ka-desk/docs/trail/design/self_answer-14.md` · PRD, SRS,
  SDD, CONTENT, FDR and NFDR, searched for turned or straight columns (none found).
- **Liveness:** Checked 2026-12-25. The companion's header names `UXD.md`, a bare filename, and that
  file sits beside it (`products/ka-desk/docs/UXD_open_issues.md:L3`).
- **Report home:** The document's trail. The directory held reports numbered 1 to 8 on 2026-12-25,
  so this run takes 9.
- **Scope:** No item list was supplied, so every open item was eligible. The companion held one
  open item, 2.1. §§ 1 and 3 read "None".

## Items worked

### 2.1 — No panel column turns, so the UXD stops describing turned columns

- **Bucket:** 2. Choices to confirm — the CDO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** The UXD should stop describing turned columns, in the three places the draft names, and
  the VARIANCE value stays 6. I confirm that, and change how the VARIANCE row is worded.

  *Whose it is.* The edit lands in the UXD, which is the CDO's, so it is this run's to answer. It
  is not the owner's call. The taste call was how the columns stand, and the owner made it on
  2026-12-25: "Straight. The left panel column stands straight too, so both columns match."
  I read that answer at its source (`products/ka-desk/docs/trail/design/cycle-10.md:L43`). What is
  left is keeping two documents in agreement.

  *Whether the draft holds.* Its conclusion holds. The design language, now at version 11, says no
  panel column turns at any width (`DESIGN.md:L400`), and adds "Don't turn, tilt or slant a panel
  column or a reading panel" (`DESIGN.md:L608`). Its RN-16 names the UXD's VARIANCE row, UX-A5 and
  UX-A11 as the lines it outranks until the UXD is revised (`DESIGN.md:L820-L822`). Since that
  fold has landed, the contradiction is live today, not just expected. UX-A11's "The turned columns
  flatten" asks for a turn to undo, so a change spec read cold could build one. UX-A5's "or turned
  column" names something ka-desk no longer has. Both edits are right as drafted. I checked the
  UXD's other mentions of turning. The MOTION row (L58), UX-I16 (L455) and UX-A13 (L477) are about
  the scene turning toward the pointer, which stays. § 4 (L100-L104) says which part sits in which
  column and never says the columns turn. So the draft found every line that needs to change.

  *The addition, and why.* The draft's new VARIANCE wording says the columns are "straight" and
  that "the approved look turns both columns, and the owner ruled them straight". That clashes
  with the draft's own reasoning for leaving § 9 alone, where it says a single departure from the
  reference belongs in the design language, as the clouds do (RN-14). "Straight" is also a value
  the design language owns, in its *Panel columns* row. If the UXD states it too, the value lives
  in two places, and that is how this item came about: if the owner ever asks for a turn back
  (RN-16 names that as what would reopen it), the UXD would be wrong again. So the row should
  describe the frame without saying how the columns stand: a perspective scene between two columns
  of panels, balanced left and right, with the trail band below. The scene's own depth (its
  perspective, its tilted water and its turn toward the pointer) takes the layout well past a flat
  grid, and how the columns stand is the design language's. That wording also keeps § 2's
  opening, "Every value below is read off the approved look", and RN-1 true without changes,
  because every part the row cites is still in the reference. The draft's wording would have
  required a carve-out there.

  *Whether 6 still holds.* The value measures how far the layout moves from a symmetric grid. The
  turned panels were one of the two reasons the old row gave. The other still holds. The window is
  not a grid of panels: a perspective scene fills the centre, the columns sit at the outer edges and
  leave the extra width to the landscape (`DESIGN.md:L346-L347`), and the trail band sits beneath
  them. I nearly lowered it to 5. I did not, because the dial reads the frame and not the panels'
  angle, and the frame is unchanged. A rendered check showing the straight columns read as an
  ordinary three-column grid would tip it to 5.

  *The second addition.* The UXD is stable by default, and its preamble says every change traces to
  an owner's answer or an upstream PRD change. The review note that records this change should
  therefore cite the owner's answer where it was given, `trail/design/cycle-10.md` § 3.1, and not
  only the design language's note that repeats it.

  *Against the settled record.* The PRD, SRS, SDD, CONTENT, FDR and NFDR say nothing about turned or
  straight columns, so none of them moves. § 9 does not move. It keeps the reference as the
  baseline and lists no single departures.

  *Failure paths.* In a narrow window or at high zoom, UX-A11 still asks the parts to stack into one
  column, and the design language's fit rules say the same (`DESIGN.md:L354-L359`). When the scene
  turns toward the pointer, UX-A13 still keeps every control within reach, and the panels already
  stay still under the pointer (RN-16). If the turn ever came back, UX-A5's remaining words, "No
  panel, layer or scene object covers the focused control", would still cover a turned column,
  because a column is made of panels. The empty, absent, concurrent and refused cases do not apply
  to a fixed layout statement.

  *One thing considered and not raised.* The design language's RN-16 ends by saying the UXD still
  describes turned columns (`DESIGN.md:L820-L822`). That sentence becomes false once `product-uxd`
  folds this answer, but it is true today. I did not open a companion on the design language for
  it, because that round could run before the UXD fold and record something that has not happened
  yet. The next round that reads the design language after the UXD's fold should look at it.

## Left for the owner

None this run.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

- **products/ka-desk/docs/UXD.md** — `<CORE>/launchers/skill/launcher.sh product-uxd ka-desk`
