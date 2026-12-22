# Flow Findings — development-implementation (audited 2026-12-14)

Findings for this step's output only, produced by the `development-audit` skill.
Change-local findings live here; skill-general findings are also raised as kaizen items.

## Scope and method

Change: `ka-desk · tobiishi · 2026-12-10_mark-every-change-of-state-live`.
Audited checkout: `7f55fdc9`; newest implementation closing marker:
`42fc7c40030da805553c03e8996df6ad4b3bfce6`, which supersedes `46adc42f` in its
Developer Review Notes.

Language resolution: Rust and TypeScript, step 1 from
`system/projects/ka-desk/project.md:14`; opened both packet routers and their seven
concern destinations under `<CORE>/doctrine/engineering/languages/`.
Product source and tests were read under `products/ka-desk`, the relative product
binding returned by `development_path.py resolve` for this change.
This was a static audit of the contracts, source, assertions and commit records;
no product test or gate command was executed by this audit.

## Findings

- **[non-blocking · change-local · evidence-that-could-have-failed / coverage]** The zero not-delivered count overlooks a required mark-key assertion. Where: `tl_instruction.md §Task 11`, line 494; `products/ka-desk/crates/ka-desk-core/src/domain/desk/tests/change_marks.rs:255-286`; closing marker `42fc7c40030da805553c03e8996df6ad4b3bfce6 §Step 1b review`. Task 11 requires adding key assertions where the existing successful-opening tests check only mark text, but `pending_refused_and_superseded_openings_keep_the_published_opening_serial` retains only the final `Updated · just now` text assertion and never captures or compares the standing mark's key; the closing marker nevertheless reports `Instruction cases not delivered: 0`. A replacement key carrying the same text is indistinguishable to this case; complete the requested identity evidence and reconcile the count, without inferring a runtime defect from this proof gap.

- **[non-blocking · change-local · evidence-that-could-have-failed]** Rule-discrimination evidence stops at the header work. Where: closing marker `42fc7c40030da805553c03e8996df6ad4b3bfce6 §Developer Review Notes`; task landings `f04685f9` and `9843b33d`; `products/ka-desk/crates/ka-desk-core/src/domain/change_marks.rs:146-171`; `products/ka-desk/web/src/view/project-view.ts:178-202`. The marker names four isolated-rule failures for Task 8, but none for Task 2's `ChangeMarks::mark` path, which combines project reset, loss suppression, per-source comparison and header marking, or Task 7's new-key/previous-view-key rise path; their landing bodies give requirement-to-test mappings and overall green results only. The implementation contract requires a case that fails when each separately removable rule alone is reverted (`<CORE>/../skills/developer/.claude/skills/development-implementation/prompts/build.md:56-58`); record that discrimination, or why no discriminating case can exist, for these entry points.

- **[non-blocking · change-local · step-specific-contract]** Focused verification was performed outside the packets' required environments. Where: closing marker `42fc7c40030da805553c03e8996df6ad4b3bfce6 §Language resolution`, Rust and TypeScript environment entries. Both entries explicitly report host execution, whereas `<CORE>/doctrine/engineering/languages/rust/environment.md:16-17` requires a macOS guest or Linux container and `<CORE>/doctrine/engineering/languages/typescript/environment.md:16-26` requires the CI-aligned container environment, with the published Playwright image for browser tests. The disclosed departure does not establish the prescribed focused-gate evidence, and leaving whole-suite placement to the chain does not supply it; obtain that evidence or retain the limitation explicitly when assessing these task landings.

## Lens accounting

- **1 — Coverage:** finding above for Task 11's missing key assertion; independent-source ages, journey-only reopening, instance switching and required/optional wire fields have explicit assertions (`products/ka-desk/crates/ka-desk-core/src/domain/change_marks/tests/header_and_ends.rs:242-376`; `products/ka-desk/crates/ka-desk-core/src/domain/desk/tests/change_marks.rs:372-484`; `products/ka-desk/crates/ka-desk-core/src/domain/view/tests.rs:512-578`).
- **2 — Altitude:** not applicable to authoring PO rules in this implementation audit; no finding attributed to implementation under this lens.
- **3 — Classification propagation:** Clean — the spec, design and plan retain `feature` / `changing` in their headers, and the marker records the appended tests as the plan's already-green lane (`change_spec.md §header`; `change_design.md §header`; `tl_instruction.md §header`; `42fc7c40030da805553c03e8996df6ad4b3bfce6 §Developer Review Notes`).
- **4 — Divergence record:** Clean for the inspected implementation choices — module placement, simultaneous-removal source selection, positional focus, reopening repair and the host-environment departure are recorded in the plan's TL Review Notes or the marker's Developer Review Notes/Language resolution (`tl_instruction.md §TL Review Notes`; `42fc7c40030da805553c03e8996df6ad4b3bfce6`).
- **5 — Contract realized, not coincidental:** Clean — records are updated by `(part, source)` and removal stamps only on removal; publication stores ledger and view under the same lock; the renderer suppresses rises using supplied keys across the preceding view (`products/ka-desk/crates/ka-desk-core/src/domain/change_marks.rs:190-215`; `products/ka-desk/crates/ka-desk-core/src/domain/desk.rs:125-138`; `products/ka-desk/web/src/view/project-view.ts:178-202`).
- **6 — Step-specific contract:** environment finding above; inspected TDD task pairs and already-green landings remain on the change history, with the newest marker made as a re-close (`b30a747e`, `f04685f9`, `d061c200`, `9843b33d`, `dfba769b`, `d9bb2194`, `1beb41b3`, `2e5591fa`, `42fc7c40030da805553c03e8996df6ad4b3bfce6`).
- **7 — Evidence that could have failed:** two findings above; both declared languages match the card, all seven destinations per router have individual entries, and all fourteen quoted packet excerpts occur at their cited lines (card `system/projects/ka-desk/project.md:14`; closing marker `42fc7c40030da805553c03e8996df6ad4b3bfce6 §Language resolution`; Rust/TypeScript packet `README.md §The seven concerns and where each is answered`). A read-only comparison printed `Plan names 85 cases; absent names: []`, and seven destinations with no absent entry for each language; name presence was supplemented by reading assertions, and does not discharge the Task 11 finding.
- **8 — Handed-down constraints:** Clean — the inspected implementation contains the required numeric opening serial and its callers together, and tests all four combinations of optional marks without introducing a successor's task choreography (`products/ka-desk/crates/ka-desk-core/src/domain/view.rs:143-147`; `products/ka-desk/web/src/bridge/port.ts:165-170`; `products/ka-desk/crates/ka-desk-core/src/domain/view/tests.rs:539-578`).
- **9 — Logic placement:** Clean — the parts table is present, and no contradiction with the integrity report's Placement entries was found: comparison and ages stay in core domain code; DOM identity/focus stay in view modules; effects are requested through the supplied motion service (`products/ka-desk/docs/SDD.md:104-116`; `products/ka-desk/crates/ka-desk-core/src/domain/change_marks.rs:146-171`; `products/ka-desk/crates/ka-desk-core/src/domain/change_marks/place.rs:11-69`; `products/ka-desk/web/src/view/project-view.ts:178-202`; `products/ka-desk/web/src/view/header.ts:89-101`; `code-integrity-report.md §Placement`).
- **10 — Words the product can keep:** not applicable; this invocation audits implementation, not development-content.

All three findings are change-local and non-blocking; no skill-general finding or kaizen item is raised by this audit.
