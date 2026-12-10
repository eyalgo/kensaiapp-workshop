Run: none

Language resolution:
- Rust and TypeScript — project.md Languages, chain step 1; both packet routers opened.
- <CORE>/doctrine/engineering/languages/rust/conventions.md:115 — "A production file is at most 400 counted lines, and a function is at most 50 lines, counted as the definitions below say. Each is a ceiling: a file or a function at the number is within budget, and one line more is over." — applies to this repair; existing modules and test locations retained, no dependency added, format/lint/type gates required.
- <CORE>/doctrine/engineering/languages/rust/layout.md:76 — "- **One module per file, and the file is named for what it holds.** A module holding the `FileTree`" — applies to this repair; existing modules and test locations retained, no dependency added, format/lint/type gates required.
- <CORE>/doctrine/engineering/languages/rust/testing.md:63 — "- **Layer 1 lives in a child file beside the module and may reach private items.** The module file" — applies to this repair; existing modules and test locations retained, no dependency added, format/lint/type gates required.
- <CORE>/doctrine/engineering/languages/rust/quality_gates.md:52 — "**`-D warnings` is what makes it a gate.** `cargo clippy -- -Dwarnings` is the vendor's own form for" — applies to this repair; existing modules and test locations retained, no dependency added, format/lint/type gates required.
- <CORE>/doctrine/engineering/languages/rust/toolchain.md:95 — "- **A dependency is a decision, and the smallest one is none.** The floor's YAGNI rule" — applies to this repair; existing modules and test locations retained, no dependency added, format/lint/type gates required.
- <CORE>/doctrine/engineering/languages/rust/errors_logging.md — read; no error handling or environment setup is changed by this repair. The whole-suite environment remains the close step's.
- <CORE>/doctrine/engineering/languages/rust/environment.md — read; no error handling or environment setup is changed by this repair. The whole-suite environment remains the close step's.
- <CORE>/doctrine/engineering/languages/typescript/conventions.md:58 — "- **`readonly` on every property and array a caller is not meant to change**, and a function returns" — applies to this repair; existing modules and test locations retained, no dependency added, format/lint/type gates required.
- <CORE>/doctrine/engineering/languages/typescript/layout.md:49 — "- **One module per file, and the file is named for what it exports.** A module exporting the" — applies to this repair; existing modules and test locations retained, no dependency added, format/lint/type gates required.
- <CORE>/doctrine/engineering/languages/typescript/testing.md:72 — "- **Layer 4 runs in a real browser, not a simulated DOM.** Vitest Browser Mode runs "tests in the" — applies to this repair; existing modules and test locations retained, no dependency added, format/lint/type gates required.
- <CORE>/doctrine/engineering/languages/typescript/quality_gates.md:18 — "All three run on every change and all three run in CI, in that order — formatting first, because a" — applies to this repair; existing modules and test locations retained, no dependency added, format/lint/type gates required.
- <CORE>/doctrine/engineering/languages/typescript/toolchain.md:44 — "**Vite does not type-check, and a green build is not evidence that the types hold.** "Vite only" — applies to this repair; existing modules and test locations retained, no dependency added, format/lint/type gates required.
- <CORE>/doctrine/engineering/languages/typescript/errors_logging.md — read; no error handling or environment setup is changed by this repair. The whole-suite environment remains the close step's.
- <CORE>/doctrine/engineering/languages/typescript/environment.md — read; no error handling or environment setup is changed by this repair. The whole-suite environment remains the close step's.

Step 1b review:
- Scope: owner-requested repair of same-project reopening, supporting Task 4 and CP-508. This run does not reimplement Tasks 1–9 or restart the halted walk.
- The view currently carries only project identity, and list-layer closes only on identity change (products/ka-desk/web/src/view/list-layer.ts:31-34,79-90). Add the successful opening serial already held by OpenProject; do not introduce a second counter.
- Required checks: same-project successful reopen closes the layer and focuses the project; a refresh, a pending opening, a refusal and a superseded response do not count as successful openings; standing marks retain their age.
- Placement: successful opening identity belongs in the existing core view record and screen projection; dismissal and focus belong in the existing view-renderer list layer; the bridge mirrors the view type (products/ka-desk/docs/SDD.md:106,115).
- The mark ledger remains keyed by instance/project, independent of opening serial (change_spec.md CP-508 and change_design.md Architect Review Notes, Where the ledger lives).
- No new published words, module boundary, package, persistence or animation behavior.
- Original instruction cases are retained; this repair adds regressions for a missing page-level case. Existing review reports are context, not proof of the repair.
- Task 4 placement: expose opening identity in project-view; already in place.
- Cases added beyond the instruction: planned core opening-identity and page reopening regressions.
- Instruction cases not delivered: none removed by this repair; inherited suite is not claimed rerun.
