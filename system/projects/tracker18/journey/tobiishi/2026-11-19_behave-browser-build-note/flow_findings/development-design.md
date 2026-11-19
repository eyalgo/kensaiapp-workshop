# Flow Findings — development-design  (audited 2026-11-19)

Findings for this step's output only, produced by the `development-audit` skill.
Change-local findings live here; skill-general findings are also raised as kaizen items.

Lenses 1–6 and 8 walked against `change_design.md` beside `change_spec.md`. Lens 7 applies to
`development-specs` and `development-implementation` only; lenses 9 and 10 to other steps.

- **[non-blocking · change-local · divergence-record]** The design adds two things to the note that the spec's four points do not ask for: a due date (2026-12-11) inside "The owner's call", and every feed's URL in "Read on" (the spec's point 3 asks for the date only). Neither has an entry in `## Architect Review Notes`, which records the section order and the "carries the fix" reading but not these. Where: `change_design.md §3 Layout Plan` (sections table), `§Architect Review Notes`. Both are small and consistent with the spec's intent; they are load-bearing for the note's content, so each wants a one-line entry with its reason.

No other flow-issues found: the spec's four points, the note's name and date, the no-machine-names rule and each Invariant map to a section or a check (coverage); Category and Behaviour are copied verbatim; no mechanism leaks into a rule; the "carries the fix" contract is realized by evidence, not by comparing numbers; nothing downstream is enacted.
