# UXD open issues — ka-desk

> Companion to `UXD.md`. The CDO authored the UXD non-interactively; this file holds
> what it could not settle from the inputs (the PRD, the project's finish line and its doctrine, the
> SRS when present, and any context the owner handed over) — and, when a design run has produced
> output for this product, the pointer to it. **Answer inline** — fill each **Answer** / **Confirm-or-override**
> slot — **commit this file**, then re-run `product-uxd`. It folds your answers into the UXD
> and drops the resolved items. When nothing is left open, `product-uxd` **deletes this file**:
> no file = the UXD is done.
>
> **Commit before re-running.** The run that finishes a round removes this file, and git
> refuses to remove a file with uncommitted edits in it — so an uncommitted answer stops
> that run before it can commit anything, and the round's work is left on the floor.
>
> Your answers are never thrown away. Each time the CDO folds them in, it first copies this
> file whole to `docs/trail/uxd/` — so what you decided, and why, stays readable and citable
> for good.
>
> **A third source of items, and it is not the CDO.** § 3 holds what a seat downstream of the UXD
> found missing while working from documents the UXD fed. It is answered here and folded by the same
> run, but it was never this run's question.


> Opened by the CTO's companion-self-answer run on `products/ka-desk/docs/SDD_open_issues.md`, while reviewing item 3.2 and SDD Review Note RN-13, on 2026-12-05.
> No product-uxd run wrote this companion. It carries the alignment required by PRD version 8; it does not request another visual preference decision.
> The report is `products/ka-desk/docs/trail/sdd/self_answer-4.md`.

---

## 1. Open issues — experience questions with no answer yet

None.

## 2. Choices to confirm — the CDO drafted a best-effort answer; confirm or override

### 2.1 Align the visual baseline and attention motion with PRD version 8

- **Seat:** cdo
- **Drafted into the UXD:** The current direction forbids soft glow, blur and colour fade, and requires another owner decision for departures (`products/ka-desk/docs/UXD.md:L421-L431`). Proposed correction: carry the PRD's expected reference baseline, including soft water edges where written material conflicts, and its permission for improvements preserving that baseline. Require other animations to quiet down without completely stopping while attention is needed and motion is enabled. Keep pause and reduced-motion behavior unchanged. This correction has not yet been folded into the UXD.
- **Rationale:** PRD version 8 states those requirements, including the continuing background motion (`products/ka-desk/docs/PRD.md:L191-L196,323-L346`). The owner's answer gives the same direction (`products/ka-desk/docs/trail/prd/cycle-8.md:L47-L48`). UXD version 4 derives from PRD version 7, and UX-I7 requires only relative prominence (`products/ka-desk/docs/UXD.md:L5-L6,387`). A reader could therefore forbid the required soft edges or stop background motion entirely. Align the experience requirement; leave visual values and implementation to the design run, as SDD § 4 already does (`products/ka-desk/docs/SDD.md:L209-L215`).
- **If overridden:** Explain how UXD § 9 and UX-I7 meet the current PRD without forbidding its reference baseline or losing its continuing-motion requirement. Retain the fully stopped behavior under pause or reduced motion (`products/ka-desk/docs/UXD.md:L396,412`). Update the affected traceability and review notes with the same reading; do not reopen the owner's settled preference.
- **Confirm or override:** <"confirm", or "override: <what to do instead>">

## 3. Raised from downstream — an item from a seat that did not write the UXD

None.
