# DESIGN open issues — ka-desk

> Companion to `DESIGN.md`. The CDO authored the design language non-interactively; this file
> holds the calls it made and wants your sign-off on — each with the reason behind it, and what
> moves underneath it if you override — plus the few things it genuinely could not settle, and,
> when a design run has produced output for this product, the pointer to it.
> **Answer inline** — fill each **Answer** / **Confirm-or-override** slot — **commit this file**, then
> re-run `product-design`. It folds your answers into `DESIGN.md` and drops the resolved
> items. When nothing is left open, `product-design` **deletes this file**: no file = the
> design language is done.
>
> **Commit before re-running.** The run that finishes a round removes this file, and git
> refuses to remove a file with uncommitted edits in it — so an uncommitted answer stops
> that run before it can commit anything, and the round's work is left on the floor.
>
> Your answers are never thrown away. Each time the CDO folds them in, it first copies this
> file whole to `docs/trail/design/` — so what you decided, and why, stays readable and citable
> for good.
>
> **§ 3 is not the CDO asking.** The design language is read by everything built after it, and a
> seat downstream can find a rule missing that the authoring run had no occasion to write. That item
> lands in § 3 and is folded by the same run.

---

## 1. Open issues

None.

## 2. Choices to confirm

### 2.1 The right panel column stands straight at every width

> Raised by this companion-self-answer run from item 3.1. No producing run wrote this item. It is
> the half of 3.1 that the owner's own words settle: the right panel stands straight. Item 3.1 is
> left asking only whether the left column stands straight too, which is the owner's call. Until
> the owner answers 3.1, the left column keeps the approved turn. The reasoning is in
> `products/ka-desk/docs/trail/design/self_answer-10.md`.

- **Proposed for DESIGN.md (not written into it yet):** The right panel column has no turn, at any window
  width. The left column keeps its turn, 5 degrees inward at 1400px perspective, anchored to its
  outer edge, until item 3.1 says otherwise. The *Panel columns* row of *Elevation & Depth* states
  this for each column separately. § *Overview* stops calling both columns turned. § *Layout*'s
  narrow-width rule removes the left column's turn instead of "both column turns". A new Review
  Note records that this is the owner's ruling from the app trial of 2026-12-25 ("the right panel
  on the right side looks not straight"). It departs from the approved reference screens, which
  turn both columns, on this one element only. A run that reads the reference screens must not
  turn the right column back from them. No token changes.
- **Grounds:** The owner, trying the app, said the right panel looks not straight. That is a call the
  owner has made, and the design language records it, as RN-14 records the clouds. The right
  column in the app is one panel nearly as tall as the window. A turn of 5 degrees in perspective
  slants its top and bottom edges, and every line of text near them, more steeply the taller the
  panel is. So the slant shows most on that panel. A straight panel touches nothing else in this
  document: the panels already stay still under the pointer, focus is never clipped, the entrance
  and its stagger are unchanged, the clamp on the pointer turn is stated as "never overlap a
  reading panel" and holds for any panel shape, and below 960px both columns are already flat.
- **If you override:** The *Panel columns* row, § *Overview* and § *Layout* keep the turn on the
  right column, and the app keeps drawing it.
- **Confirm or override:** confirm — with three additions. (1) Two sentences already in `DESIGN.md`
  say the clouds are the reference's only drawn departure: the *Traceability* row for § 9's
  reference baseline ("the one departure from its drawn elements (RN-14)") and RN-14 ("on this one
  element only; every other part of the reference baseline stands"). Once the right column stands
  straight, both are false. Each names the straight right column as a second departure, pointing at
  the new Review Note. (2) The *Panel columns* row's *Ground* column cites the new Review Note for
  the right column, and keeps `tokens.css:43` and the reference lines for the left. (3) The new
  Review Note says what would reopen it: the owner asking for the right column's turn back. Item 3.1,
  which decides the left column, does not reopen it. Reasoning:
  `products/ka-desk/docs/trail/design/self_answer-11.md` (stand-in answer, not the owner's)

## 3. Raised from downstream — an item from a seat that did not write the design language

### 3.1 The owner sees the right panel as not straight, and the design language turns both columns
- **Raised by:** PM — 2026-12-25
- **Tracked by:** `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`
- **What it blocks:** Any change to how the two panel columns stand. The app builds the turn as this document gives it, and the owner, trying the app on 2026-12-25, said: "the right panel on the right side looks not straight." Building to either one breaks the other until the design language says which holds. The owner's words are about the right panel only. That both columns stand straight, so the two sides match, is a proposal the session put to the owner on 2026-12-25. The owner did not object and did not confirm it.
- **Where it shows:** `DESIGN.md` § *Elevation & Depth*, the *Panel columns* row (line 387: "Turn 5 degrees inward, at 1400px perspective, anchored to their outer edges"). § *Overview* (line 255, "two turned columns"), § *Layout* (line 345, "remove both column turns") and any other line that rests on the turn follow it. The app draws it at `products/ka-desk/web/src/style.css` lines 795 and 802. The right column is one panel nearly as tall as the window, so its edges and its lines of text visibly slant. The approved reference screens turn both columns too (`docs/proposals/2026-11-19_kensaiapp-management-app/material/reference/project-view-running.html` lines 175 and 204), so a straight panel departs from the reference on this one element, at the owner's word.
- **If a document has to be written:** None. `DESIGN.md` states how each column stands in a wide window. `UXD.md` also describes the columns as turning (line 57, and UX-A11 at line 475), as a reading of the approved look. `product-design` folds this item.
- **Answer:** <the owner fills this in>

**How it closes.** `product-design` folds it on its next run like any other item here.
