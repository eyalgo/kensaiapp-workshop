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
> owner's seat, while answering `products/tracker18/docs/CONTENT_open_issues.md` § 1.1, to carry item
> 2.1 below. `product-design` has no record of writing it. It exists because that answer settles which
> of two settled documents is wrong, and the document that has to change is this one. The reasoning is
> in `products/tracker18/docs/trail/content/self_answer-1.md` § 1.1.

---

## 1. Open issues

None.

## 2. Choices to confirm

### 2.1 The pause control is a plain button and carries no pressed state
- **Drafted into DESIGN.md:** nothing yet. The run that raised this writes no design language. What it
  hands the CDO to write: in § Components, where the display controls are described, the sentence
  "It is a toggle (`aria-pressed`), and its name contains its visible word" changes. The pause
  control becomes a button with no `aria-pressed`. Its visible word says whether motion is playing or
  paused, and its accessible name is the one `CONTENT.md` fixes, § Message patterns, Display
  controls. The theme control is not part of this item.
- **Grounds:** the control's visible word already changes with its state. The same paragraph of
  `DESIGN.md` gives the word for playing and the word for paused. That follows from three settled
  documents. SRS FR-48 asks the control to say in words whether motion is playing or paused. UXD UX-F12
  and UX-S11 ask the same. UXD UX-A5 asks each display control to have a name that contains its visible
  label and says what is in effect now. A control whose word and name change with its state, and that
  also carries `aria-pressed`, states the state twice. The WAI-ARIA Authoring Practices, button
  pattern, re-read on 2026-11-17 at `https://www.w3.org/WAI/ARIA/apg/patterns/button/`, say it is
  "critical the label on a toggle does not change when its state changes", and that where the label
  changes instead, "the aria-pressed attribute would not be needed". So the pressed state is the part
  that goes. Dropping the changing words is not an option, because three upstream documents ask for
  them. `CONTENT.md` already follows the UXD and needs no change.
- **What moves if you override:** if the pressed state stays, the control's label must stop changing.
  `DESIGN.md` would show one fixed word on the control and put the playing or paused words in separate
  visible text beside it. `CONTENT.md` would then write one fixed label and name for the control,
  and move the state words elsewhere. UXD UX-A5 would need a re-read, because the name could no longer
  say what is in effect.
- **Confirm or override:** confirm, with two additions. (1) The control has three labels, not two. `CONTENT.md` § Message patterns, Display controls, also fixes "Motion reduced by your machine", shown when the machine asks for reduced motion and the saved setting is playing. That label takes the two bars, the same icon as "Motion playing", because a press on either one pauses, and the word tells the two apart. No label is cut off or shrunk, and the control takes the width its label needs. (2) Once the pressed state goes, only the label and the name change on a press. So the paragraph also says that the new label is announced as a status message without moving focus, and only once the setting is saved. A save that fails leaves the label as it was and shows UX-I5's message. This follows UX-A5 and `CONTENT.md` § Accessibility of text, and how it is built is the SDD's. Reasoning: `products/tracker18/docs/trail/design/self_answer-2.md` § 2.1.

## 3. Raised from downstream — an item from a seat that did not write the design language

None.
