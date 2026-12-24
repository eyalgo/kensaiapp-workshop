# Flow Findings — development-plan  (audited 2026-12-24)

Findings for this step's output only, produced by the `development-audit` skill.
Change-local findings live here; skill-general findings are also raised as kaizen items.

Read against `change_design.md` and `change_spec.md`. Lenses 1 to 8 walked; lenses 9 and 10 do not apply to this step. Classification (`feature` / `changing`) is copied verbatim. Every § 5 test row, the atomic-landing edge and the new public items map to a task. Each divergence from the design (task split, build order, test names, added cases, public-item list placement) is in TL Review Notes with its reason. The plan names no string and leaves the words to `change_text.md`.

- **[non-blocking · change-local · divergence-record]** The dead-code note for the tasks that land before their caller omits Task 3's two new `words.rs` constants, which Task 5 first uses. Where: `tl_instruction.md` §TL Review Notes, "Dead-code warnings between tasks" (lists `latest`, the header record and `keep_journey_change` only). A developer who sees a warning on the constants after Task 3 has no recorded answer. Direction: add the constants to the list. The closing clippy run is unaffected.
- **[non-blocking · change-local · step-specific]** Task 5 is wide. It changes eight files and carries the wiring, the `Drawing` swap, the two renamed Gap 10 tests and fourteen new cases across three test files. The plan says why the wiring and the two Gap 10 tests are one task (the atomic-landing edge). It does not say why the ledger-level and desk-level new cases are not split into a following task. Where: `tl_instruction.md` Task 5. Direction: weigh a separate task for the new desk-level `header.rs` cases that need no atomic partner. Task 7 already adds to that file.
