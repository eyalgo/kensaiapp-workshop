# FDR open issues — ka-desk

> Companion to `fdr.md`. The Principal PM authored the FDR non-interactively. This file holds what the
> run could not settle from its inputs: the PRD, the project's finish line and the documents the
> project card's `Source material:` line names, with the SRS and the SDD where the product has them.
> A choice that none of those inputs states stays here for you to confirm, even when the run has
> written it into the decisions document, `fdr_decisions.md`.
> **Answer inline** — fill each **Answer** / **Confirm-or-override** slot — **commit this file**, then
> re-run `product-fdr`. It folds your answers into the FDR and drops the resolved items. When nothing is
> left open, `product-fdr` **deletes this file**: no file = the FDR is done.
>
> Your answers are never thrown away. Each time the Principal PM folds them in, it first copies this
> file whole to `docs/trail/fdr/` — so what you decided, and why, stays readable and citable for good.
>
> **§ 3 is the odd one, and worth reading twice.** The Principal PM writes the FDR *and* is the seat
> most likely to raise an item against it later, cutting the same product's documents into seeds. The
> two are different acts at different times, and § 3 keeps the later one visible instead of letting
> it be quietly folded back into § 1 as though the authoring run had asked it.

---

## 1. Open issues — behavioural questions with no answer yet

### 1.1 Does the unsettled SDD require a change to this behavioral contract?
- **Why it matters:** The SDD remains Draft with its cut call unanswered in `SDD_open_issues.md` § 3.1.
  This FDR has taken the behavior its §§ 3 and 4 state, including uncertain requests and failed
  settings preservation. It has not imported delivery slices or their order. No current FDR rule
  depends on which cut wins. This item records the unsettled input without asking you to decide
  its cut here. State any resulting behavioral change, or whether the present derivation can stand.
  A rerun reads the SDD as it then stands; it does not require that document to settle first.
- **Answer:** The present behavioral derivation stands; no behavioral change is required by the outstanding delivery-cut choice. Keep the uncertain-request, settings-preservation and replacement boundaries already stated in the FDR. The SDD separates development increments from the complete product promise (`products/ka-desk/docs/SDD.md:L179-L183,309-L323,444-L450`). This answer settles only the FDR's derivation, not the cut in `products/ka-desk/docs/SDD_open_issues.md` § 3.1. On the next fold, re-read the SDD for any actual behavioral change. Reasoning: `products/ka-desk/docs/trail/fdr/self_answer-5.md` § 1.1. (stand-in answer, not the owner's)

### 1.2 Does the unsettled design language require a change to the FDR's visual constraints?
- **Why it matters:** `DESIGN_open_issues.md` §§ 1.1 and 2.3 still ask about the water edge and
  waiting motion. R-58 keeps waiting as the strongest moving item, and PD-7 keeps the approved-look
  boundary. This FDR has chosen no visual treatment and has absorbed no design specification.
  State any required change to those constraints, or whether they stand while design resolves
  its own questions. This is not a second vote on the visual alternatives.
- **Answer:** Keep R-58 and PD-7 as written. Waiting must lead motion when motion is enabled; pause and reduced motion retain their existing priority (`products/ka-desk/docs/fdr.md:L211-L216`). Keep the approved-look boundary and the owner's visual sign-off (`products/ka-desk/docs/fdr.md:L245-L245`). This answer approves neither the water edge nor the proposed waiting treatment in `products/ka-desk/docs/DESIGN_open_issues.md` §§ 1.1 and 2.3. Those choices can be resolved without specifying their geometry in the FDR. If the owner accepts a departure from the approved look, record it in the PRD first, then derive any resulting FDR change (`products/ka-desk/docs/PRD.md:L318-L328`). Reasoning: `products/ka-desk/docs/trail/fdr/self_answer-5.md` § 1.2. (stand-in answer, not the owner's)

## 2. Choices to confirm — the Principal PM drafted a best-effort answer; confirm or override

None.

## 3. Raised from downstream — an item raised against the FDR after it settled

None.
