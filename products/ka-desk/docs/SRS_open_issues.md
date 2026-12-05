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


> Opened by the CTO's companion-self-answer run on `products/ka-desk/docs/SDD_open_issues.md`, while reviewing item 3.2 and the conditions inherited by every slice, on 2026-12-05.
> No product-srs run wrote this companion. It carries a requirement added by PRD version 8 after the SRS's recorded input version.
> The report is `products/ka-desk/docs/trail/sdd/self_answer-4.md`.

---

## 1. Open issues — technical questions with no answer yet

None.

## 2. Choices to confirm — the CTO drafted a best-effort answer; confirm or override

### 2.1 Carry quieter continuing background motion into requirements and acceptance

- **Seat:** cto
- **Drafted into the SRS:** FR-57 requires the waiting item to be the most prominent moving thing; FR-58 and FR-59 govern stopped motion (`products/ka-desk/docs/SRS.md:L169-L173`). Proposed addition: while attention is needed and motion remains enabled, other animations must quiet down without completely stopping. Preserve the full-stop priority of pause and reduced motion. Add observable acceptance coverage and align C-8 and AC-13 with the current PRD's reference baseline and permitted improvements. These additions have not been folded into the SRS.
- **Rationale:** SRS version 4 records PRD version 7 as its input (`products/ka-desk/docs/SRS.md:L5-L6`). PRD version 8 adds the continuing-background-motion requirement and clarifies the reference baseline (`products/ka-desk/docs/PRD.md:L191-L196,323-L346`). Relative prominence alone could pass with all background motion stopped, so FR-57 and the present acceptance bars do not enforce that addition (`products/ka-desk/docs/SRS.md:L170-L173,287-L288`). SDD § 4 already carries it into every slice, making the requirements gap relevant to the first workflow (`products/ka-desk/docs/SDD.md:L209-L215`).
- **If overridden:** Identify how the existing requirements and acceptance checks enforce quieter but continuing background motion when enabled. Keep the pause and reduced-motion cases distinct. Specify observable behavior and retain the owner's final visual sign-off; set no animation values or rendering mechanism (`products/ka-desk/docs/PRD.md:L191-L196,338-L346`).
- **Confirm or override:** <"confirm", or "override: <what to do instead>">

## 3. Raised from downstream — an item from a seat that did not write the SRS

None.
