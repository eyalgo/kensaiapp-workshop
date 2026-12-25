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

### 3.1 In a narrow window the scene's own ink lines pass behind header plates, and the design language says a plate's ink outline clears 3:1 there
- **Raised by:** PM — 2026-12-25
- **Tracked by:** `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`
- **What it blocks:** Nothing is blocked. In a wide window the header's plates sit clear of the scene's ink lines and the bar holds as written. In a narrow window it is not said which of two readings holds, so a build can follow either and a check cannot tell which one is right.
- **Where it shows:** RN-2 (line 630) says "every plate's ink outline clear 3:1 over the scene at each moment", and § *Components*, **Header** (lines 522–525), says "the plate's outline, not its ground, carries its boundary against the sky". § *Do's and Don'ts* (line 603) holds required outlines to 3:1. The scene draws its own lines in the same ink: the ring's 3px dashed outline, the sun's 2px outline and the horizon's 3px line (§ *Elevation & Depth*, *Scene outline*). In a 320 by 700 window the horizon sits 210px down, and the ring, 470px across and centred on the horizon's middle, reaches above the window's top edge and crosses the header's first row of plates near both sides (`products/ka-desk/web/src/style.css`, `.scene-horizon` and `.scene-ring`, lines 506–544). Under a header that wraps tall at 200% text, the horizon can pass behind a plate too. Where one of those lines meets a plate's ink outline, ink meets ink at about 1 to 1. The plate's paper inside its outline is ink on paper at 17.30 to 1 (RN-2), so the plate stays visible there. But the document says the paper does not carry the boundary.
- **If a document has to be written:** None beyond `DESIGN.md`. It says which holds in a narrow window: the outline must clear 3:1 against the scene's ink lines too (which takes a new look, such as a separating halo around each plate, the design language's to choose), or a plate's boundary may be carried by its paper wherever one of the scene's ink lines crosses behind its outline. `product-design` folds this item.
- **Answer:** A plate's boundary is carried by whichever edge of its outline clears 3:1 at that spot, and no new look is added. Against the scene's colour fields (the sky, the rays and the sun) the outline's outer edge carries it, as RN-2 measures. Where one of the scene's own ink lines (the ring, the sun's outline, the horizon) passes behind a plate, the plate's opaque ground hides the line, and the line touches the outline only where it crosses it. There the outline's inner edge carries the boundary: ink against the plate's own ground, which is paper at 17.30 to 1, white at 17.96 to 1 and the waiting fill at 3.61 to 1. The progress-filled "Walk running" chip is the one ground below 3:1 there (ink on progress is 2.30 to 1). That chip takes no action, and its white word on progress, at 7.81 to 1, is what identifies it, so its outline is not required at that spot. The focus ring is held the same way: at a crossing its paper separator carries it at 17.30 to 1. This holds at every window width, and at every moment while the scene turns or moves, and with motion paused. When `product-design` folds this, it corrects RN-2's sentence that the focus ring and every plate's ink outline clear 3:1 over the scene at each moment, and the *Header* sentence (lines 522–525) and the *Focus* sentence (lines 464–465). They should name the sky, the rays and the sun as what the outer edge is measured against, and add the crossing rule. No halo, no new token and no change to the scene's geometry. Reasoning in `products/ka-desk/docs/trail/design/self_answer-15.md` (stand-in answer, not the owner's)

**How it closes.** `product-design` folds it on its next run like any other item here.
