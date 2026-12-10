Run: claude-development-implementation-20261210-053658-16611.phases.jsonl

Language resolution:
- Rust — declared in project.md, chain step 1; TypeScript — declared in project.md, chain step 1
- Packets opened: rust/README.md and typescript/README.md, with all seven concerns each routes (toolchain, layout, quality_gates, conventions, errors_logging, testing, environment)
- rust/toolchain.md:95 — "**A dependency is a decision, and the smallest one is none.**" → no crate is added; the reader uses objc2-app-kit already in the manifest
- rust/layout.md:67 — "**A module declared `mod name;` is the file `src/name.rs`, and a submodule of it is" → adapters/reduced_motion.rs with adapters/reduced_motion/scripted.rs, domain/desk/motion.rs
- rust/quality_gates.md:113 — "**`unsafe_code = \"forbid\"` is this packet's default" → no unsafe is written
- rust/conventions.md:80 — "**A unit is given its collaborators through a trait.**" → the desk is handed `Box<dyn MotionSetting>` through DeskPorts
- rust/errors_logging.md:74 — "the error path both turn a failure into behaviour nobody can find. Where continuing really is" → the scripted reader's unreadable file writes one warn naming why continuing is correct
- rust/testing.md:104 — "**What is mocked is `testing_doctrine.md`'s table, and the seam is a trait.**" → core tests hand MockMotionSetting through DeskPorts
- rust/environment.md:16 — nothing this change wrote or ran: the gates run on the host in this step
- typescript/toolchain.md:94 — "**A dependency is a decision, and the smallest one is none.**" → motion uses the platform's Element.animate; no package added
- typescript/layout.md:53 — "**`index.ts` holds re-exports and nothing else.**" → diverged: motion/index.ts assembles createMotion, as the design's file list requires (deferred_decisions.md)
- typescript/quality_gates.md:16 — "| Types | tsc | `pnpm exec tsc --noEmit` | `tsconfig.json` |" → run per task
- typescript/conventions.md:73 — "**A unit is given its collaborators through a type, as a constructor or function parameter.**" → motion/index.ts hands the one effects object to ambient, turn, entrance and rise; the renderer is handed Motion
- typescript/errors_logging.md:53 — "**A promise is awaited or its rejection is handled, never left floating.**" → each Animation.finished promise is handled
- typescript/testing.md:72 — "**Layer 4 runs in a real browser, not a simulated DOM.**" → motion effects are tested in tests/ui
- typescript/environment.md:16 — nothing this change wrote or ran: the gates run on the host in this step

Step 1b review:
- Design coverage: the instruction covers change_design.md; it moves `enter` after `layer.update` (TL Review Notes), which I follow
- Task 1 — edges derived from its stated responsibility: none beyond the signature, because it declares a trait with no behaviour
- Task 2 — edges derived: a first line with surrounding spaces is not "on" → in absent_empty_or_off_reads_off; a CRLF file → read by line, in on_reads_on
- Task 3 — edges derived: the setting turning back off → covered by a_tick_that_reads_a_changed_setting; a tick with a project open → to cover beside the checking screen
- Task 4 — edges derived: nested lines carry no mark → no_other_line_marks_a_change
- Task 5 — edges derived: none, because types only
- Task 6 — edges derived: a scene attached while stopped starts when motion starts; an entrance asked while stopped starts nothing
- Task 7 — edges derived: a mark leaves a stone that stops running → listed
- Task 8 — edges derived: the first draw with reduced motion on runs no entrance → nothing_runs_on_any_body
- Cases added beyond the instruction: 0 so far
- Instruction cases not delivered: 0 so far
- Task 1 to 8 placement: reduced-motion read → native-services and the desk; running/marks_change → project-view; effects → motion-controller; drawing → view-renderer
