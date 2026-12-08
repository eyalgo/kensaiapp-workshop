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

### 2.1 Replace outdated current-state claims with pointers to their owners

> This `companion-self-answer` run raised this item on 2026-12-08; no producing run wrote it.
> Reading the architecture records against the current design and project card exposed the mismatches below.
> The existing section text is preserved; this is a newly raised choice, left for the next round.

- **Lands in:** `nfdr.md` RN-6 and `adr/README.md`'s current-definition paragraph.
- **Proposed correction:** Replace RN-6's assertion that the card still has a Python test default and blank languages with a pointer to the card. Replace the index's current SDD status/version copy with a pointer to the SDD. Preserve accepted ADR text and the NFDR header's historical input snapshot.
- **Rationale:** Checked 2026-12-08: RN-6 still asserts those defaults, while the card names Rust/TypeScript checks and languages (`products/ka-desk/docs/nfdr.md:L601-L604`; `system/projects/ka-desk/project.md:L10-L14`). The index calls SDD Draft version 4 current, but SDD is Settled version 5 (`products/ka-desk/docs/adr/README.md:L10-L14`; `products/ka-desk/docs/SDD.md:L3-L5`). Pointers prevent another status copy from becoming stale.
- **If overridden:** Explain why the live statements should retain the old values; do not rewrite accepted decisions or historical input records to make them match today.
- **Confirm-or-override:** <"confirm", or "override: <what to do instead>">

## 3. Raised from downstream — an item from a seat that did not write these records

### 3.1 Align the operational constraints and verification map with the accepted CI delivery

- **Raised by:** Principal PM — 2026-12-08.
- **Which record:** `nfdr.md` § 8, § 10 and Review Note RN-4.
- **Tracked by:** The refine report at `system/projects/ka-desk/docs/nemawashi-refine/2026-12-03_define-the-product_report.md`; the document cut follows the companion sweep.
- **What it blocks:** A consistent enforcement contract for SDD slice `install-and-use`, including the checks and environment the CI workflow must run. The SDD's owner-authorized workflow and order are already settled (`SDD.md:L331-L340,399-L408`).
- **Where it shows:** `nfdr.md:L409-L412,589-L594` derives the operational environment from an absence of CI. The current SDD requires a committed workflow at `.github/workflows/ka-desk.yml`, applicable NFDR checks and the `pick-and-see` browser check on a clean checkout, then an installer tied to the same checked revision, retained results and exclusion after a required-check failure (`SDD.md:L335-L340`). SDD RN-14 explicitly requires § 8's earlier premise to be re-derived (`SDD.md:L513-L513`).
- **Requested correction:** Derive § 8's CI environment and applicable verification obligations from SDD S-2 and RN-14, and align § 10 and RN-4. Keep the existing Behave strategy, fixture isolation, production bundle constraints and separate native owner checks (`nfdr.md:L435-L443,476-L522`; `SDD.md:L335-L339,513-L513`). This asks for enforcement of an accepted requirement, not a new workflow or a changed release bar.
- **If a document has to be written:** No separate product document is requested. Fold the correction through `product-architecture` into the records it owns.
- **Answer:** Fold the correction into `nfdr.md` § 8, § 10 and RN-4, deriving it from the accepted design in `products/ka-desk/docs/SDD.md:L331-L340,513-L513`. Require the committed CI workflow to run the applicable automated NFDR checks, including Behave, and the named `pick-and-see` browser check on a clean checkout before building the universal macOS disk image. Bind the retained results, built image and downloaded image to the same checked commit. Missing required tests, zero collected tests, failed checks, missing results or an artifact from another revision cannot establish a checked installer (`products/ka-desk/docs/SDD.md:L316-L316,335-L335`). Make § 10 identify each applicable automated check and its CI gate; retain named review gates and native owner checks as separate evidence. Preserve fixture isolation, the real-core test bridge, its exclusion from production, and QC-40's bundle constraints (`products/ka-desk/docs/nfdr.md:L297-L302,435-L443,483-L522`). Distinguish the required CI environment from the environment the local gate tool can resolve before that workflow exists. Derive local gates from the committed runner and toolchain evidence through `<CORE>/prompts/gate_suite.md` § The check; record an override only if that check establishes that a decision is owed. Do not retain absence of CI as a lasting exemption or invent a runner version, paid service or successful gate result. Keep installation, real Mac behavior and owner acceptance separate from browser success (`products/ka-desk/docs/SDD.md:L335-L339,513-L513`). Reasoning: `products/ka-desk/docs/trail/architecture/self_answer-2.md` (stand-in answer, not the owner's)

**How it closes.** `product-architecture` folds this item on its next run.
