# Flow Findings — development-design  (audited 2026-12-24)

Findings for this step's output only, produced by the `development-audit` skill.
Change-local findings live here; skill-general findings are also raised as kaizen items.

- **[non-blocking · change-local · divergence record]** The design cites the two committed Gap 10 tests at lines 303 and 626 (§ 5), while the spec's Gap 10 cites 285 and 605, and the test functions sit at 285 and 605 at the design's commit. The 303 and 626 are probably the `state_mark` assertion lines inside each test, but the design does not say so, and the difference from the spec's numbers is not recorded. Where: `change_design.md §5 Test Additions`. A builder who opens the cited line may land mid-test; direction: say "the assertion at line N" or cite the function.

All other lenses checked, with no finding:
- Coverage: every CP-592 to CP-597 rule and its Examples rows map to a § 5 row. The rule-implied edges (return while unread or not given, second withdrawal with no view between, first listed with an unread view between, loss) are listed under "Rule-implied edges".
- Altitude: not applicable at design altitude; mechanism is the design's to state.
- Classification: `feature` / `changing` copied verbatim from the spec.
- Divergence: the two readings not carried (CP-597 "being read" words, CP-611 "Not read yet") are in the Architect Review Notes with reasons, and in `deferred_decisions.md`.
- Contract by construction: header-mark newness rests on the key `issued` only grows. The line-key rule leans on the existing kind-only keys, an existing behaviour.
- Handed-down constraint: the atomic-landing edge between A1 and the two Gap 10 tests is stated as a property, with no task split or commit shape prescribed.
- Step contract: `Publishes text: yes`, with places named; `Needs a plan` carries a reason; language resolution present; base line counts in § 2 match the base tree; ADR, NFDR and FDR sweeps are recorded.
