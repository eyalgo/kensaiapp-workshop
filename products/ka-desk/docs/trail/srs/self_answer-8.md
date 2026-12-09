# Self-answer report — SRS.md

## Header

- **Companion:** products/ka-desk/docs/SRS_open_issues.md
- **Document:** products/ka-desk/docs/SRS.md
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-09
- **Sources re-read:** None. The answer rests only on documents in this repository: the PRD, the SRS,
  the SDD, the UXD, the FDR, the NFDR and the architecture companion.

## Items worked

### 3.1 — AC-25 makes "a move can be made" part of the no-network check, and the first slices offer no move

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write the SRS
- **Verdict:** confirmed with addition
- **Why:** AC-25 should change, as the item proposes. The addition is that the new wording names no
  slice. The answer written into the slot is: "With the network off, every part of the screen works in
  fallback typefaces, and each move the screen offers can be made. Verified by a test."

  *Seat.* The edit lands in AC-25 of this SRS, and it changes only how the SRS checks its own NFR-17.
  It commits nothing to a person and needs no ground I cannot see. The product call underneath it, that
  the first slice offers no move, the owner has already made (the re-cut of 2026-12-08, folded into the
  SDD). So it is the CTO's to answer in the owner's seat. The item is not a widening: it asks AC-25 to
  demand less on a build with no move, not to state a new case. It also cites what happened, the change
  that halted at `development-specs`.

  *The item's proposal.* It holds on substance. NFR-17 reads "every part of the screen must stay usable,
  drawn in fallback typefaces". The PRD's *No network* state reads "the screen stays fully usable with
  fallback typefaces" (owner-confirmed, `trail/prd/cycle-1.md` § 1.8). FDR R-67 and UXD UX-I21 say the
  same. None of them names a move. The move in AC-25 was the SRS's own example of "works". Its form does
  not hold: "a move is part of it only once a slice offers one" would put slices into the SRS. The SRS
  keeps the order of delivery out (its own preface), and the SDD owns slices. "Each move the screen
  offers" says the same thing without naming a slice. On a build with no move it asks for nothing. On
  the released app every move is offered, so every move is checked offline.

  *Against the settled record.* SDD § 6 S-1 asks for "no move control and no answer field" and
  "offline, fallback typefaces draw every part", and the new wording holds on both. AC-2's network
  check still makes a move and sends an answer, but it is a release check on network traffic, and it
  does not conflict. NFR-6's "only the font service" bar is unchanged. The architecture companion
  § 3.1 asks QC-35 to make the same move ("the move joining the check once a move workflow is
  delivered"), so this answer and that item agree. That item is still open and is not changed by this
  run.

  *Failure paths.* Empty: on a build with no move, the check still has content, which is every part
  drawn and working with fallback typefaces. Absent: a journey server that cannot be reached is FR-53's
  state, not this one, because the network being off does not stop the local server. Refused: a move
  the server refuses while offline still "can be made" in this check's sense. The screen shows the
  refusal under FR-48, which is the move working, not the network failing. Stale: QC-35 was derived
  from the old wording. Until `product-architecture` folds its own § 3.1, the NFDR keeps the move, and
  this change alone does not lift the halt on the first change. Gated moves: a move the running server
  does not offer (FR-43, FR-54) is not on the screen, so it is not in this check. That is the intent.

  *What would have tipped it.* I would have overridden the item if AC-25 had been the only place the
  SRS tested that moves work offline. It is not. AC-2 makes a move with the network watched, and the
  new wording still makes every offered move offline.

  The fold also owes a review note saying AC-25 changed on this item. Its covers line stays
  NFR-6 and NFR-17.

## Left for the owner

None this run.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

- **products/ka-desk/docs/SRS.md** — `<CORE>/launchers/skill/launcher.sh product-srs ka-desk`
