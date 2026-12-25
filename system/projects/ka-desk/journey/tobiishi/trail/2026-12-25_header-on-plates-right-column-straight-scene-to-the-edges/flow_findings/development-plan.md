# Flow Findings — development-plan  (audited 2026-12-25)

Findings for this step's output only, produced by the `development-audit` skill.
Change-local findings live here; skill-general findings are also raised as kaizen items.

Read: `tl_instruction.md` against `change_design.md` and `change_spec.md` (ADR/NFDR/FDR cross-check as the design already did). Lens 9 and 10 do not apply to this step.

- **[non-blocking · change-local · step-specific contract]** The plan's `Size:` line reads "not shown — largest task: Task 1 — missing: the figures", so the plan states no size for the change and no task. Where: `tl_instruction.md` header. Nothing upstream gave figures (`change_design.md §Sizing` argues the boundary only), so the plan says what is missing, but the one-walk fit stays unjudged. Direction: have the producing step carry or derive the figures, or say who owns them.

Checked and clean:
- **Coverage.** Every spec rule the change alters (CP-631 to CP-641, CP-645 to CP-649, CP-655, CP-656) is cited by a task with a test. CP-642 to CP-644 and CP-650 to CP-654 are held by existing tests that the design names, and the task gates run the files that hold CP-642 to CP-644 and CP-650. The close runs the rest. Rule-implied edges (lost-state kind, kind change in place, 320 px and 200% reflow, first-use screen) each have a row.
- **Altitude / classification.** `feature` / `changing` copied from the spec.
- **Divergence record.** The split of D1 into Tasks 6 to 9, the state chip's base moving into Task 8, the two extra Task 3 behaviours, the three no-red tasks (2, 6, 7) with reasons, and the one held-green test are all in `## TL Review Notes` with reasons.
- **Handed-down constraints.** Both ordering edges (Task 6 before chips, Task 7 before the waiting rule) and both atomic-landing edges (Body field + constructed view + public-items list in Task 1; `port.ts` + fixture in Task 2) are kept as edges, and no design constraint is dropped. `deferred_decisions.md` is read and left standing.
- **Corrections owed** each ride a task that opens the file.
