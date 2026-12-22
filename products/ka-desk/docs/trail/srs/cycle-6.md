# SRS open issues — ka-desk

> Companion to `SRS.md`. The CTO authored the SRS non-interactively; this file holds
> what it could not settle from the inputs (the PRD and any context/constraints).
> **Answer inline** — fill each **Answer** / **Confirm-or-override** slot — **commit this
> file**, then re-run `product-srs`. It folds your answers into the SRS and drops the
> resolved items. When nothing is left open, `product-srs` **deletes this file**: no file =
> the SRS is done.
>
> Your answers are never thrown away. Each time the CTO folds them in, it first copies this
> file whole to `docs/trail/srs/` — so what you decided, and why, stays readable and citable
> for good.
>
> **§§ 1–2 are the CTO's own questions; § 3 is somebody else's.** A seat reading the SRS long after
> it settled can find a gap the authoring run had no way to see, and § 3 is where it says so.

> **No `product-srs` run wrote this file.** It was opened on 2026-12-09, at the owner's word, from an
> interactive session. The owner re-cut ka-desk's order on 2026-12-08 so that the first slice shows one
> project's journey and offers no move (`SDD_open_issues.md` item 5.1, folded into SDD versions 7 and 8,
> now in `trail/sdd/`). That answer reached the SDD only. The SRS was last changed on 2026-12-07, so
> its acceptance check for no network still asks for a move. The first change on that slice,
> `add-an-instance-on-first-use`, halted at `development-specs` on the NFDR check derived from it.

---

## 1. Open issues — technical questions with no answer yet

None.

## 2. Choices to confirm — the CTO drafted a best-effort answer; confirm or override

None.

## 3. Raised from downstream — an item from a seat that did not write the SRS

### 3.1 AC-25 makes "a move can be made" part of the no-network check, and the first slices offer no move
- **Raised by:** Owner — 2026-12-09
- **Tracked by:** `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`
- **What it blocks:** the NFDR's QC-35 realizes AC-25 as a check every change that adds a part of the
  screen must pass, and it keeps the move. The first change on the `look-and-read` slice halted at
  `development-specs` because that check cannot pass on a slice with no move. While AC-25 keeps the
  move, a re-derived QC-35 can bring it back.
- **Where it shows:** `SRS.md` AC-25 (line 301): "With the network off, every part of the screen
  works in fallback typefaces, and a move can be made. Verified by a test." It covers NFR-6 and NFR-17,
  and neither of them mentions a move. NFR-17 (line 197): "With no network, every part of the screen
  must stay usable, drawn in fallback typefaces." Against it: `SDD.md` § 6 S-1, *Reached when*: "No
  move control and no answer field is shown", and, in the same bar, "offline, fallback typefaces draw
  every part". The no-network requirement itself came from the project-setup interview as a note on
  fonts: "Google Fonts for the two typefaces, with fallback fonts when there's no network"
  (`trail/prd/cycle-1.md` § 1.8).
- **If a document has to be written:** none. AC-25 changes so the no-network check proves that what
  is on the screen works offline, with whatever the delivered slices offer, and so a move is part of
  it only once a slice offers one. The NFDR's QC-35 then follows it (`architecture_open_issues.md`
  § 3.1).
- **Answer:** Change AC-25. Keep the move check wherever the screen offers a move, and name no slice.
  New wording: "**No network.** With the network off, every part of the screen works in fallback
  typefaces, and each move the screen offers can be made. Verified by a test." Its covers line stays
  NFR-6 and NFR-17. Why: NFR-17 and the PRD's *No network* state (owner-confirmed) ask only that every
  part stay usable, so the move was the SRS's own example of "works", not a requirement. On a build
  that offers no move, the move clause asks for nothing, and SDD S-1's bar "offline, fallback typefaces
  draw every part" passes. On the released app, where moves are offered, every offered move is still
  made offline. The wording names no slice because the order of delivery is the SDD's to state, not
  the SRS's. Add a review note saying the change follows this item. The NFDR's QC-35 follows through
  `architecture_open_issues.md` § 3.1, which asks for the same thing. The reasoning is
  `trail/srs/self_answer-8.md`. (stand-in answer, not the owner's)

**How it closes.** `product-srs` folds it on its next run like any other item, and nothing about this
file's lifecycle changes.
