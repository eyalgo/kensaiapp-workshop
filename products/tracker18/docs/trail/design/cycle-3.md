# DESIGN open issues — tracker18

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

> **No producing run wrote this file.** A `companion-self-answer` run opened it on 2026-11-17, in the
> owner's seat, while answering `products/tracker18/docs/SDD_open_issues.md` § 2.2, to carry item
> 2.1 below. `product-design` has no record of writing it. It exists because that answer confirms a
> travel drawn as a cross-document view transition, and one sentence of `DESIGN.md` § Motion then
> describes a move no browser draws under that design; the document that has to change is this one.
> The reasoning is in `products/tracker18/docs/trail/sdd/self_answer-1.md` § 2.2.

---

## 1. Open issues

None.

## 2. Choices to confirm

### 2.1 A second press on a travelling slab starts the next travel from the slab's landing place, not "from where it is"
- **Drafted into DESIGN.md:** nothing new. `DESIGN.md` § Motion's interruptibility rule reads "a
  travelling slab turns from where it is toward the lane the new move leads to". This item asks for
  that sentence to be re-cut to what the product draws: a press during a travel acts on the saved
  state, and the slab's next travel starts from the lane it landed in.
- **Grounds:** `products/tracker18/docs/SDD.md` § 4 MO-4 and § 9 TO-2 draw the travel as a
  cross-document view transition, which the design system's own
  `system/projects/tracker18/material/tracker18-design-system/components/LaneMove/README.md`
  prescribes for a server-rendered app. The browser animates a snapshot it took as the page was
  left. A second press is a new navigation: it skips the running transition and captures the live
  landing page, where the slab already stands in its new lane, so the second travel starts there
  in every browser that draws the travel. UXD UX-F4 and UX-I11 say only that the slab "heads for
  where that second move leads", which the product meets. The design system's README asks for both
  "a second press mid-flight redirects the slab from where it is" and "do this with a cross-document
  view transition", and in a server-rendered app the two cannot both hold. Keeping "from where it
  is" means taking the SDD's § 2 fourth row instead, a script-drawn travel that holds the slab's
  position in the browser across the page load, and SDD § 9 TO-2 states that cost.
- **Confirm or override:** confirm, with two additions. (1) The re-cut sentence covers any press during a travel, not only one on the travelling slab, and says what the person sees: the running travel ends at the press, and the next travel starts from the lane the slab landed in, so a slab pressed mid-flight is seen back at its landing lane as the new travel begins. The browser skips a running transition when the page is left and takes the next travel's start from where each element stands on the live page (CSS View Transitions Level 2, § 12.5.1.2, re-read 2026-11-17), and the one script also skips it at the press (SDD § 4 MO-3). The rest of the bullet stands: the press acts on the saved state, a refused move does not travel, a move into a lane the filter hides exits instead of travelling, and an entrance still ends at the first input. (2) The fold adds a review note recording this as a departure from the design system's `components/LaneMove/README.md`, "A second press mid-flight redirects the slab from where it is", with the reason: in a server-rendered app the same README's "do this with a cross-document view transition" rules it out, and the script-drawn travel that would keep it needs browser state that SDD § 9 TO-2 declines. The Traceability table says the review notes state every departure, so without the note that claim would be false. Reasoning: `products/tracker18/docs/trail/design/self_answer-3.md` § 2.1.

## 3. Raised from downstream — an item from a seat that did not write the design language

None.
