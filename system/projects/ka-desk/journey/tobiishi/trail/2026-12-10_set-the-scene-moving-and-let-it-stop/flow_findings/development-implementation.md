# Flow Findings — development-implementation  (audited 2026-12-10)

Findings for this step's output only, produced by the `development-audit` skill.
Change-local findings live here; skill-general findings are also raised as kaizen items.

No blocking findings.

- **[non-blocking · change-local · coverage]** No unit or UI test proves that "Pause motion" returns a scene to unturned once its pointer turn has **finished**. Where: `web/src/motion/effects.ts` `start` (the `fill !== "forwards"` guard); `web/tests/ui/motion.test.ts` §stopping. With the guard replaced by `if (true)` in a throwaway copy of `web/` at fdf5bdfc, `vitest run tests/ui tests/unit tests/architecture` still passed 257 of 257, and a probe that finished the turn and then paused found the scene still turned (a `matrix3d` transform where `none` was expected). As built, the probe passes: this is a missing test, not a product defect, against CP-483. The stop cases cancel animations part way, and the turn cases that finish one never pause afterwards. The Behave pause-while-turned scenario was not run against the broken copy, and the card's `Test command:` does not run Behave. The same copy also stayed green with `forgetRemoved(scene)` deleted from `ambient.ts`, a rule the closing commit describes ("so they do not pile up") and no case asserts. Direction: a case that lets the turn settle before pausing, and one that reads the animation of a removed mark.

- **[non-blocking · skill-general · evidence]** Tasks 2, 3, 6, 7 and 8 each landed several rules behind one entry point without proving them one at a time. Where: closing commit b8549d4a §Developer Review Notes. The notes say so openly ("landed together, not one at a time; the mapping below is read off each case's assertions"); only task 4 shows each rule turning its case green. A mapping read off assertions cannot show a rule that no case would miss, and the finding above is two such rules in task 6. Direction: the step should make the one-rule-reverted check a condition of closing a task, because an admitted omission passes as a record. → kaizen `rule-discrimination-skipped-by-admission`.

- **[non-blocking · skill-general · evidence]** Both gate-environment lines of the `Language resolution:` block say the concern bore on nothing, although it governs where the run's own gate commands run. Where: closing commit b8549d4a §Language resolution, `typescript/environment.md:16` and `rust/environment.md:16`, each "nothing this change wrote or ran: the gates ran on the host". The packets say TypeScript's gates "run in a Linux container on the official Node image", and Rust's in the macOS guest or a Linux container on the official Rust image. Neither line quotes its clause, and running on the host is not recorded as a divergence. The sentence's own second half shows the concern did bear on the run. Direction: quote the clause and state the host run as a departure, with its reason. → kaizen `gate-environment-recorded-as-not-bearing`.

- **[non-blocking · change-local · coverage]** The run did not find a Behave scenario that its new header button made false. Where: task 8's gate (four named features); fixed afterwards in 64bad96d (`ka_desk_checks_for_the_tools_kensaiapp_needs.feature`, "A missing tool is named alone"). The Developer Review Notes list the vitest and Playwright assertions replaced because "the change adds a header button", but the same sweep did not reach the scenarios outside the four the instruction named, so the close went red on three examples. Direction: when a change adds a control to every screen, look for "offers only" assertions in every feature, not only the change's own. Already fixed; recorded as flow signal.

## Lenses with no finding

- **Placement (lens 9):** clean. Read against `docs/SDD.md` § 3, every animation starts in `web/src/motion/`, the view draws and asks, the running and change marks are decided in the core, and the native reading sits in `native-services`. `desk/motion.rs` has no owning part, as the design records. The code-integrity report's **Placement** section is not contradicted by what was read.
- **Step 1b block:** present, with both counts (5 added, 0 not delivered). Every case name under the instruction's *Behaviours to verify* was found in the tree, and the test diffs read for this audit showed no named assertion missing.
- **Language resolution, other lines:** all seven concerns of each packet are accounted for. The `index.ts` departure is quoted and handed on in `deferred_decisions.md`.
- **Divergence record, contract by construction, handed-down constraints:** no finding. Stopping by `cancel()` realizes the resting pose by construction.
- **Lenses 2, 3 and 10:** not applicable to this step.

## What this audit ran

Only the throwaway-copy `vitest` runs named above. The Rust suite, Playwright and Behave were not run; their results here are the ones the commits report.
