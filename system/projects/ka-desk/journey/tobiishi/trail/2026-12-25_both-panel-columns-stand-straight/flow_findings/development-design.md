# Flow Findings — development-design  (audited 2026-12-26)

Findings for this step's output only, produced by the `development-audit` skill.
Change-local findings live here; skill-general findings are also raised as kaizen items.

Read against `change_spec.md` (CP-657 to CP-671, Locked Answers Gaps 1 to 6) and the product's `docs/` records. Header Category `feature` and Behaviour `changing` match the spec verbatim. Every spec rule maps to a row in § 5 (the CP-657 to CP-671 map is complete, including the 959-pixel edge of CP-660). `Needs a plan: no` holds, since one part and one stylesheet rule are involved. No handed-down constraint is enacted or dropped. Divergences are recorded in `## Architect Review Notes`, each with its reason.

- **[non-blocking · change-local · coverage]** CP-666 says no comment and no test name in the web surface describes a panel column as turned. The design lists only the one `.project-view` comment and the two renamed tests, and gives no sweep for other occurrences. Where: `change_design.md §4 Code Strategy, §5 Test Additions`. The frame test still carries a fixture string, "Station: draw the scene and the turned columns" (`web/tests/ui/frame.test.ts`, line 249). It is data, not a comment or a test name, so it probably falls outside CP-666. The design neither names it nor says it was considered. Direction: one sentence recording why CP-666's reach stops at the named sites.

Other lenses: Clean — no flow-issues found.
