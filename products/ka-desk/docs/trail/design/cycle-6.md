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

### 3.1 How the panel that holds focus enters, when a fade would hide the focus ring inside it
- **Raised by:** PM — 2026-12-10
- **Tracked by:** `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`
- **What it blocks:** Nothing is blocked. The product has taken one reading, and the language does not say whether it is the intended one.
- **Where it shows:** `DESIGN.md`'s *Motion* table gives every panel the same entrance, "0.8s, 22px rise with opacity", and says "focus and controls work before it begins" (line 525). Its *Focus* rule says the ring "is immediate, does not animate" (lines 445–447), and the layer order puts the focus ring above every panel (line 389). On the project view focus sits inside a panel when the entrance starts, so a panel that fades in hides the ring and one that rises carries it 22px. The product makes the panel holding focus rise at full opacity, and lets every other panel fade (`products/ka-desk/web/src/motion/entrance.ts` lines 44–50). The language does not rule on which of the two statements yields for that one panel.
- **If a document has to be written:** None.
- **Answer:** The opacity yields, and only for that panel; the rise and the focus rule both stand. The panel that holds focus when the entrance starts enters at full opacity, with the same 22px rise, timing, curve and place in the stagger as every other panel. Every other panel keeps its rise with opacity. The focus ring moves with its control during that rise. *Focus*'s "is immediate, does not animate" means the ring has no transition of its own when focus arrives or leaves. It does not mean the ring stays fixed while its control moves. The ring is never clipped during the rise, as after it. This is the product's current reading (`products/ka-desk/web/src/motion/entrance.ts` lines 44–50). It is the language's ruling now, for the fold to write into *Motion* beside the *Panel entrance* row. The reason: UXD UX-I19 places focus before the entrance starts, so a panel that fades in would hide the focused control and its ring, against UX-A5 (focus always visible). UX-A13 allows a control to move while a transition runs. First input, focus moving included, finishes the entrance, and pause or reduced motion runs none. Reasoning: `products/ka-desk/docs/trail/design/self_answer-8.md` (stand-in answer, not the owner's)

**How it closes.** `product-design` folds it on its next run like any other item here.
