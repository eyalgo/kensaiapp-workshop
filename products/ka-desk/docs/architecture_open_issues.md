# Architecture open issues — ka-desk

> Companion to `adr/` and `nfdr.md`. Answer inline in the **Answer** / **Confirm-or-override**
> slots, commit this file, then re-run `product-architecture`. The Principal Architect folds the
> answers into the records and preserves this companion whole in `docs/trail/architecture/`.
> When nothing remains open, that run deletes this file; its absence is the done signal.
>
> **Raised from downstream:** The Principal PM's `seeds-from-product-docs` run opened this companion on
> 2026-12-08 while cutting the settled SDD (version 8). No `product-architecture` run wrote this item.

## 1. Open issues — questions with no answer yet

None.

## 2. Choices to confirm — the Principal Architect drafted a best-effort answer; confirm or override

None.

## 3. Raised from downstream — an item from a seat that did not write these records

### 3.1 Name `look-and-read`'s browser check in the CI obligation

- **Raised by:** Principal PM — 2026-12-08.
- **Which record:** `nfdr.md` QC-45, and any row of § 10 or text of § 8 that repeats its test name.
- **Tracked by:** `ka-desk · nemawashi · 2026-12-08_name-the-look-and-read-check-in-the-ci-obligation`.
- **What it blocks:** The CI workflow of SDD slice `install-and-use`. Its first slice is now `look-and-read`, and the workflow cannot run a check for a slice that is third in the order.
- **Where it shows:** `nfdr.md` QC-45 names `pnpm --dir web exec playwright test tests/e2e/pick-and-see.spec.ts` as CI's required browser check. SDD § 6 S-2 requires `pnpm --dir web exec playwright test tests/e2e/look-and-read.spec.ts`, and SDD RN-14 says QC-45 "must be re-derived to `look-and-read`'s" (`SDD.md` § 6 S-2, RN-14).
- **Requested correction:** Re-derive QC-45 and the text that repeats its test name from SDD S-2, so CI requires the `look-and-read` browser check. Keep the rest of QC-45 and QC-46 as they stand. Later slices add their own named checks as they are delivered, under QC-45's rule that applicability follows the delivered SDD workflows.
- **If a document has to be written:** No separate product document is requested. Fold the correction through `product-architecture` into the records it owns.
- **Answer:** <the owner fills this in>

**How it closes.** `product-architecture` folds this item on its next run.
