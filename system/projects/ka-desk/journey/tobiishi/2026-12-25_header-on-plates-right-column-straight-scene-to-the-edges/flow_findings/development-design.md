# Flow Findings — development-design  (audited 2026-12-25)

Findings for this step's output only, produced by the `development-audit` skill.
Change-local findings live here; skill-general findings are also raised as kaizen items.

- **[non-blocking · change-local · divergence record]** The design reads CP-641's 3:1 outline bar as met against the scene's grounds, not its thin ink lines, which is narrower than the spec's "every colour the scene shows behind it". Where: `change_design.md §Architect Review Notes` (the plates' outline bar). This is recorded with its reason, and handed on in `deferred_decisions.md` with status open. It is noted only because it leaves a spec clause unmet in a narrow window, so `shukuba-refine` should place it.

Lenses walked with nothing found:
- Coverage: every CP-631 to CP-656 rule maps to a sub-job, a test row or a named existing test, and the rule-implied edges (lost state, kind change, first-use screen, list layer, mid-turn) are listed.
- Altitude, classification (`feature` / `changing` copied from the spec), contract-by-construction (the backstop carries cover beyond 3840 by 2160), constraints stated rather than enacted, and step contract (parts table placement, file budgets, Needs-a-plan line, `Publishes text: no`).
- Lenses 7, 9 and 10 do not apply to this step.
