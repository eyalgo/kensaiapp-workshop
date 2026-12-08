# Architecture open issues — ka-desk

> Companion to `adr/` and `nfdr.md`. Answer inline in the **Answer** / **Confirm-or-override**
> slots, commit this file, then re-run `product-architecture`. The Principal Architect folds the
> answers into the records and preserves this companion whole in `docs/trail/architecture/`.
> When nothing remains open, that run deletes this file; its absence is the done signal.
>
> **Raised from downstream:** The Principal PM's `nemawashi-refine` run opened this companion on
> 2026-12-08 while answering `ka-desk · nemawashi · 2026-12-03_define-the-product`.
> No `product-architecture` run wrote this item. It records an alignment owed after the SDD accepted
> installation and CI as the second delivery (`SDD.md:L331-L340,513-L513`).

## 1. Open issues — questions with no answer yet

None.

## 2. Choices to confirm — the Principal Architect drafted a best-effort answer; confirm or override

None.

## 3. Raised from downstream — an item from a seat that did not write these records

### 3.1 Align the operational constraints and verification map with the accepted CI delivery

- **Raised by:** Principal PM — 2026-12-08.
- **Which record:** `nfdr.md` § 8, § 10 and Review Note RN-4.
- **Tracked by:** The refine report at `system/projects/ka-desk/docs/nemawashi-refine/2026-12-03_define-the-product_report.md`; the document cut follows the companion sweep.
- **What it blocks:** A consistent enforcement contract for SDD slice `install-and-use`, including the checks and environment the CI workflow must run. The SDD's owner-authorized workflow and order are already settled (`SDD.md:L331-L340,399-L408`).
- **Where it shows:** `nfdr.md:L409-L412,589-L594` derives the operational environment from an absence of CI. The current SDD requires a committed workflow at `.github/workflows/ka-desk.yml`, applicable NFDR checks and the `pick-and-see` browser check on a clean checkout, then an installer tied to the same checked revision, retained results and exclusion after a required-check failure (`SDD.md:L335-L340`). SDD RN-14 explicitly requires § 8's earlier premise to be re-derived (`SDD.md:L513-L513`).
- **Requested correction:** Derive § 8's CI environment and applicable verification obligations from SDD S-2 and RN-14, and align § 10 and RN-4. Keep the existing Behave strategy, fixture isolation, production bundle constraints and separate native owner checks (`nfdr.md:L435-L443,476-L522`; `SDD.md:L335-L339,513-L513`). This asks for enforcement of an accepted requirement, not a new workflow or a changed release bar.
- **If a document has to be written:** No separate product document is requested. Fold the correction through `product-architecture` into the records it owns.
- **Answer:** <the owner fills this in>

**How it closes.** `product-architecture` folds this item on its next run.
