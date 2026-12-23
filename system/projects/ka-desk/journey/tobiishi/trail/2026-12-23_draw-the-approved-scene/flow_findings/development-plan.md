# Flow Findings — development-plan  (audited 2026-12-23)

Findings for this step's output only, produced by the `development-audit` skill.
Change-local findings live here; skill-general findings are also raised as kaizen items.

- **[non-blocking · change-local · coverage]** Spec CP-562, CP-565, CP-567 and CP-568 are cited by no task. CP-562 and CP-565 are reached by the gate's unchanged files and architecture tests, and CP-568 is named under "Held by review". CP-567 (a station opening on disk shows its gate and plate within 2 seconds) is named nowhere in the plan. Where: `tl_instruction.md` Task 2 § Cites and § Held by review. The design's § 5 maps it to Behave plus "the existing live-update tests", so the plan should say which gate file proves it or that Behave alone holds it.
- **[non-blocking · change-local · step-specific contract]** Task 2 carries 23 spec rules, about 30 named behaviours and 9 files (stylesheet, scene, three motion files and four test files). It is one task only because of the A + C atomic edge, and the plan records that reason. The edge justifies joining A and C. It does not say whether the whole stylesheet and test surface of C has to land in the same task, and no size check against the one-walk limit is recorded. Where: `tl_instruction.md` § TL Review Notes, "Task cut". Direction: state whether the split was weighed, or why none exists.

Lenses with nothing to report:
- Divergence record: the `arrange` hint correction is recorded with its reason, and `element.ts` confirms `arrange` only moves children. The two added behaviours are recorded with their reasons.
- Classification propagation: `feature` and `changing` were copied from the design unchanged.
- Dropped or enacted constraints: the atomic edge is stated as a property and the plan decided the task cut itself. Every § 5 row of the design maps to a named behaviour, and the unchanged tests are named.
- Test additions: Task 1's six behaviours match the design's six placement items.
- Ownership: `placeOf` goes in `view-renderer`'s module and the motions in `motion-controller`'s. The 400/800-line file budgets are computed.
- Gate inputs: the gate-environment block is consistent with QC-49 and the card.
