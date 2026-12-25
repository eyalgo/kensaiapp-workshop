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

None.

## 3. Raised from downstream — an item from a seat that did not write the design language

### 3.1 The owner sees the right panel as not straight, and the design language turns both columns
- **Raised by:** PM — 2026-12-25
- **Tracked by:** `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`
- **What it blocks:** Any change to how the two panel columns stand. The app builds the turn as this document gives it, and the owner, trying the app on 2026-12-25, said: "the right panel on the right side looks not straight." Building to either one breaks the other until the design language says which holds. The owner's words are about the right panel only. That both columns stand straight, so the two sides match, is a proposal the session put to the owner on 2026-12-25. The owner did not object and did not confirm it.
- **Where it shows:** `DESIGN.md` § *Elevation & Depth*, the *Panel columns* row (line 387: "Turn 5 degrees inward, at 1400px perspective, anchored to their outer edges"). § *Overview* (line 255, "two turned columns"), § *Layout* (line 345, "remove both column turns") and any other line that rests on the turn follow it. The app draws it at `products/ka-desk/web/src/style.css` lines 795 and 802. The right column is one panel nearly as tall as the window, so its edges and its lines of text visibly slant. The approved reference screens turn both columns too (`docs/proposals/2026-11-19_kensaiapp-management-app/material/reference/project-view-running.html` lines 175 and 204), so a straight panel departs from the reference on this one element, at the owner's word.
- **If a document has to be written:** None. `DESIGN.md` states how each column stands in a wide window. `UXD.md` also describes the columns as turning (line 57, and UX-A11 at line 475), as a reading of the approved look. `product-design` folds this item.
- **Answer:** <the owner fills this in>

### 3.2 The owner wants the scene to reach the top of the window, and the design language puts the header on paper
- **Raised by:** PM — 2026-12-25
- **Tracked by:** `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`
- **What it blocks:** Any change to the header's ground. The owner, trying the app on 2026-12-25, said: "i think that the top white strip isn't nice. Let the moving sun go all the way to the top." The strip is the header's paper, which this document asks for. Whatever the answer, every word on the header has to stay readable at each moment of the rays' turn. This document already forbids readable text directly over the rays (§ *Colors*), and UXD UX-A2 sets the contrast. The app's header holds words the reference does not draw: the longer state "State cannot be shown yet", the change mark with its age, the old mark, and "Motion paused" or "Motion reduced by macOS" beside the pause control. It is also on every screen, and it stays above an open layer.
- **Where it shows:** `DESIGN.md`, `components.header`, `backgroundColor: "{colors.paper}"` (lines 203–204). The app draws it at `products/ka-desk/web/src/style.css` lines 73 (`.header`) and 350 (`.banner`). The approved reference has no strip: its header sets no background and lies over the sky and the turning rays, and its product name, instance button, project button, state chip and pause button each have an opaque ground of their own (`docs/proposals/2026-11-19_kensaiapp-management-app/material/reference/project-view-running.html` lines 158–170). So the owner's wish agrees with the approved look, and this document departs from it.
- **If a document has to be written:** None. `DESIGN.md` states what the header's ground is and what each word and control on it stands on. `product-design` folds it.
- **Answer:** <the owner fills this in>

**How it closes.** `product-design` folds it on its next run like any other item here.
