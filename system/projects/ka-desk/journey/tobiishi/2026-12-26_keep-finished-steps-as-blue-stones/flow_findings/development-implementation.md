# Flow Findings — development-implementation  (audited 2026-12-26)

Findings for this step's output only, produced by the `development-audit` skill.
Change-local findings live here; skill-general findings are also raised as kaizen items.

- **[non-blocking · change-local · evidence-that-could-have-failed]** Tasks 3, 7 and 8 each land several rules behind one entry point, and the closing commit's notes never say which case goes red when each rule alone is reverted. Task 3 puts the done rule, "kept as given", the other-change reset and the non-running refusal behind `KeptSteps::take`. Task 7 puts the held-back keep, the take-back of a mark and the drop behind the compare. Task 8 has the stones, the step lines and the held-back keys behind `shown`. Where: closing commit `ac4e7203` § Developer Review Notes. A red phase says the task's cases went red, not which rule made each go red, so the suite may be green over a rule that could be deleted. The code-integrity pass later added four tests for that kind of gap, which shows the gap was real. Direction: name the discriminating case per rule, or record that none was measured.

Checked and clean:
- Language resolution (Rust, TypeScript) matches the card's `Languages:`.
- The marker is a later run's: pause commits `f3ce41b4` and `b8185987` stand between the saved review and it. A later run owes no packet opening, and none of its quotes is wrong.
- Every quoted clause matches its packet line. All 14 concerns are accounted for, and the floor is quoted.
- Step 1b block is present with both counts, and all 67 case names the instruction lists exist in the product.
- Lens 9: the closing commit's placement lines agree with the code-integrity report's Placement section, which made no move. Each new piece of logic sits in the part SDD § 3 names (`project-view`, `desk-dispatch`, `view-renderer`).
- Divergences from the instruction (no stored run count, the nameless-change case, `pub(crate)` for `ShownStep`) each carry a reason.
