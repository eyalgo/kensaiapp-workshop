# Flow Findings — development-design (audited 2026-12-14)

Findings for this step's output only, produced by the `development-audit` skill.
This file owns the flow-audit assessment of `ka-desk · tobiishi · 2026-12-10_mark-every-change-of-state-live`, design step.

## Findings

- **[non-blocking · change-local · coverage]** The measurement obligation is reduced to a table of intended file budgets. Where: `change_design.md §5 Test Additions`, lines 237–249, especially the Example 35 mapping at line 249. CP-525 requires each touched production file's size to be measured, as well as within budget (`change_spec.md:250–259`), and Example 35 requires the measurement to reject an over-budget file (`change_spec.md:301`). The design maps this only to §2's file table (`change_design.md:65–112,249`); neither that table nor §5 maps the measurement command or its unmeasured-file failure condition. A declared ceiling cannot establish that a file was measured; carry that validation obligation explicitly alongside the budget mapping, without requiring the design run itself to execute it (`products/ka-desk/docs/code-quality.md:63–85`).

## Remaining lenses

- **Coverage, remaining checks — Clean.** No additional gap found in the behaviour, boundary and lifetime mappings, including empty versus absent answers, independent reading updates and same-project reopening (`change_spec.md:64–246`; `change_design.md:218–248`).
- **Altitude — Clean for this step.** The design places the comparison and mark memory in the core and the DOM work in the renderer; its matching decision uses drawn words and supplied keys (`change_design.md:38–55,135–179,202–210`), within the split CP-516 requires (`change_spec.md:176–182`).
- **Classification propagation — Clean.** Both headers read `Category: feature` and `Behaviour: changing` (`change_spec.md:4–5`; `change_design.md:4–5`).
- **Divergence record — Clean.** The matching rule, placeholder removal, mark reappearance, independent lifetimes, opening identity and atomic landing decisions have reasons in the review notes (`change_design.md:294–307`).
- **Contract realized, not coincidental — Clean.** Per-source records retain independent marks, opening identity is separate from project identity, and the renderer tracks standing mark keys across positional DOM changes (`change_design.md:140–149,159–161,173–176,303–305`).
- **Step-specific contract — Clean.** The design names parts, files and budgets, interface contracts, ordering edges, strategy and test mappings, with both routing verdicts and its Rust/TypeScript resolution (`change_design.md:4–10,36–252`); placement agrees with the parts table (`products/ka-desk/docs/SDD.md:102–116`).
- **Evidence that could have failed — Clean for this step.** The delegated architecture reviews give their verdicts and reasoning, and the cold-read note explicitly claims no acceptance or product-suite execution (`change_design.md:285–306`); the core architecture-test deferral is supported by NFDR RN-31 (`products/ka-desk/docs/nfdr.md:1030–1046`).
- **Handed-down constraints — Clean.** The bridge/fixture coupling is stated as an atomic-landing property with its reason (`change_design.md:188–193,307`), as the design contract requires (`<CORE>/../skills/architect/.claude/skills/development-design/prompts/design.md:103–106`).
- **Lenses 9 and 10 — Not applicable.** Their scope is implementation and content respectively (`<CORE>/../skills/kensaiapp-auditor/.claude/skills/development-audit/SKILL.md:137–139`).

No skill-general finding is raised by this assessment.
