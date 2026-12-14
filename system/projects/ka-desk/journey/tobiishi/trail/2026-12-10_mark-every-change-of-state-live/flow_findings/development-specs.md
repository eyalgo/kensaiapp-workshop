# Flow Findings — development-specs (audited 2026-12-14)

Findings for this step's output only, produced by the `development-audit` skill.
Change-local findings live here; skill-general findings are also raised as kaizen items.

Audit subject: `ka-desk · tobiishi · 2026-12-10_mark-every-change-of-state-live`.
Read snapshot: `7f55fdc99cfbb3788b22a6c89f0991b530d41cf0`; the folded spec's producing commit is
`a0fbe5c26cb3b6f21784a453af93b87e7f9a675f`.
References to `change_spec.md` and `change_request.md` below are within this change;
product-relative paths resolve from `project.md`'s `Product path:` through the path tool.

## Findings

- **[blocking · change-local · step-specific contract]** A required architecture test is deferred in favour of review, outside the producing skill's stated exceptions. Where: `change_spec.md §Checks the records require of this change`, CP-521, and `§Locked Answers`, Gap 7 (`change_spec.md:L225-L232,L399-L408`). NFDR QC-47 requires the core's architecture test, failing rather than skipping when its tool is absent (`products/ka-desk/docs/nfdr.md:L138-L154`); CP-521 instead gives that test to a later change and substitutes design/review now. Gap 7 expressly says this is not a records defect, while development-specs §Step 5, *A check a record above the change requires*, permits excluding such a check only through its records-defect route (`development-specs@1.44.0`, source `a9a00ff175513db4d24b4a7cda8c48f1de40bcf9`). RN-31 identifies an unmet installation prerequisite (`products/ka-desk/docs/nfdr.md:L1030-L1047`); it does not supply an exception in that skill. Direction: reconcile the required check and prerequisite under the producing contract rather than treating a review as the required test.

- **[non-blocking · change-local · evidence that could have failed]** Hypothetical command verdicts are supported by reading rather than runs on the described trees. Where: `change_spec.md §Examples` and `§Verified Claims` (`change_spec.md:L295-L301,L321-L324`). The logger-import example declares that the architecture command still passes, but the evidence records a run on the unchanged base plus a source search, not a run with the specified import. The oversized-file example declares a nonzero measurement verdict, but its evidence row reads only the configuration and documentation. These do not provide the tree, conditions and returned verdict required by development-specs §Step 6, *Claims about existing code*, and audit lens 7 (`development-specs@1.44.0`, source `a9a00ff175513db4d24b4a7cda8c48f1de40bcf9`; `development-audit` §Audit lenses, 7). Direction: record executions against the described altered trees; distinguish a setup failure from a checker verdict.

## Lens accounting

| Lens | Result |
|---|---|
| 1 — Coverage | Clean for the new behaviour: CP-502–CP-525 each have an Examples row; the required-check omission is finding 1 (`change_spec.md:L263-L301`). |
| 2 — Altitude | Clean: no additional finding; the core/surface and motion boundaries trace to the named product records (`change_spec.md:L175-L182`; `products/ka-desk/docs/SDD.md:L104-L116`). |
| 3 — Classification propagation | Clean: `feature` / `changing` match the request verbatim (`change_request.md`, Category and Behaviour; `change_spec.md:L4-L5`). |
| 4 — Divergence record | Clean: the scope choices, baseline correction, required checks and review-fold choices have reasons in Gaps 1–15 (`change_spec.md:L361-L455`). |
| 5 — Contract realized, not coincidental | No additional finding at the spec stage; replacing the required architecture test with review is finding 1 (`change_spec.md:L225-L232`). |
| 6 — Step-specific contract | Finding 1. |
| 7 — Evidence that could have failed | Finding 2; the Verified Claims section is present (`change_spec.md:L305-L328`). |
| 8 — Handed-down constraints | Clean: no additional finding; mark coverage and lifecycle are stated as properties, with line correspondence left open (`change_spec.md:L84-L136`). |
| 9 — Logic placement | Not applicable: this audit is of development-specs. |
| 10 — Product words | Not applicable: this audit is of development-specs. |

## Attribution boundary

The macOS guest requirement was added after the folded spec: its document commit is
`1d85e1859fbb66ba513e5bd28a61b7a653ca074d` (2026-12-11), while the fold is
`a0fbe5c26cb3b6f21784a453af93b87e7f9a675f` (2026-12-10); the former is not an ancestor of
the latter (`git merge-base --is-ancestor 1d85e185 a0fbe5c2` returned `1`).
Its absence from the spec is not attributed to the producing step.
