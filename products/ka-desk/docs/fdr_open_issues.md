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


> Opened by companion-self-answer on 2026-12-07 while reviewing `products/ka-desk/docs/architecture_open_issues.md` item 2.1 and its inputs. No FDR-producing run wrote this companion. The PRD's newer motion requirement prompted this item (`products/ka-desk/docs/PRD.md:L338-L347`; `products/ka-desk/docs/fdr.md:L6,L212`).

---

## 1. Open issues — behavioural questions with no answer yet

None.

## 2. Choices to confirm — the Principal PM drafted a best-effort answer; confirm or override

### 2.1 Carry the current motion requirement into the behavioural contract

- **Seat:** principal-pm
- **Drafted into the FDR:** R-58 requires the waiting item to move more than anything else; PD-7 preserves the approved look and the owner's sign-off (`products/ka-desk/docs/fdr.md:L212,L245`). Its input record names PRD version 7, and RN-33 retains those rules pending an upstream change (`products/ka-desk/docs/fdr.md:L6,L373`).
- **Proposed correction:** Derive the motion rules and their examples from PRD version 8 and SRS FR-66. While attention is needed and motion is enabled, other animations must become quieter while remaining observable. Preserve the waiting item's prominence, the full-stop priority of pause and reduced motion, and non-moving state marks. Reconcile PD-7 with the expected reference baseline and welcome improvements that preserve it; leave visual values and treatment to their owning design run.
- **Rationale:** Something upstream moved and the FDR has not folded its consequence. The PRD now states quieter continuing background motion, baseline-preserving improvements and the reference's soft edges (`products/ka-desk/docs/PRD.md:L329-L347`). SRS FR-66 and AC-31 carry the motion requirement and its failure cases (`products/ka-desk/docs/SRS.md:L172,L307`). Relative prominence alone permits unchanged background motion, so R-58 does not carry the full requirement (`products/ka-desk/docs/fdr.md:L212`). This asks for derivation from settled requirements, not a new aesthetic choice.
- **If overridden:** Identify the current upstream requirement supporting the alternative. Preserve pause, reduced motion and readable state changes in every attention state; neither this item nor its confirmation replaces the owner's visual sign-off (`products/ka-desk/docs/PRD.md:L191-L196,L342-L347`; `products/ka-desk/docs/SRS.md:L288-L289,L307`).
- **Confirm or override:** <"confirm", or "override: <what to do instead>">

## 3. Raised from downstream — an item raised against the FDR after it settled

None.
