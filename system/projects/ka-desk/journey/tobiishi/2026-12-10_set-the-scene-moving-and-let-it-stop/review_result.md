Run: claude-development-implementation-20261210-063415-44738.phases.jsonl

Language resolution:
- Rust — declared in project.md, chain step 1; TypeScript — declared in project.md, chain step 1
- Packets opened: rust/README.md and typescript/README.md, with all seven concerns each routes
- rust/toolchain.md:95 — "**A dependency is a decision, and the smallest one is none.**" → no crate added; the reader uses objc2-app-kit, already in crates/ka-desk-app/Cargo.toml
- rust/layout.md:67 — "**A module declared `mod name;` is the file `src/name.rs`, and a submodule of it is" → adapters/reduced_motion.rs, adapters/reduced_motion/scripted.rs, domain/desk/motion.rs
- rust/quality_gates.md:113 — "**`unsafe_code = \"forbid\"` is this packet's default" → WorkspaceReducedMotion writes no unsafe
- rust/conventions.md:80 — "**A unit is given its collaborators through a trait.**" → DeskPorts.motion is `Box<dyn MotionSetting>` (domain/desk.rs)
- rust/errors_logging.md:75 — "correct, the error is logged at `warn` and the line says why continuing is correct." → reduced_motion/scripted.rs warns once with continuing_because
- rust/testing.md:104 — "**What is mocked is `testing_doctrine.md`'s table, and the seam is a trait.**" → MockMotionSetting handed through DeskPorts (domain/desk/tests.rs)
- rust/environment.md:16 — nothing this change wrote or ran: the gates run on the host in this step
- typescript/toolchain.md:94 — "**A dependency is a decision, and the smallest one is none.**" → motion uses the platform's Element.animate; no package added
- typescript/layout.md:53 — "**`index.ts` holds re-exports and nothing else.**" → diverged: motion/index.ts assembles createMotion, as the design's file list requires (deferred_decisions.md)
- typescript/quality_gates.md:16 — "| Types | tsc | `pnpm exec tsc --noEmit` | `tsconfig.json` |" → run per task
- typescript/conventions.md:73 — "**A unit is given its collaborators through a type, as a constructor or function parameter.**" → the renderer is handed Motion; web/src/main.ts alone calls createMotion
- typescript/errors_logging.md:53 — "**A promise is awaited or its rejection is handled, never left floating.**" → web/src/motion/ listens for an animation's events and takes no promise from it
- typescript/testing.md:72 — "**Layer 4 runs in a real browser, not a simulated DOM.**" → the pause control and the wiring are tested in tests/ui
- typescript/environment.md:16 — nothing this change wrote or ran: the gates run on the host in this step

Step 1b review:
- Design coverage: the instruction covers change_design.md; it moves `enter` after `layer.update` (TL Review Notes), which I follow
- Task 1 — edges derived from its stated responsibility: none beyond the signature, because it declares a trait with no behaviour
- Task 2 — edges derived: "on" with surrounding spaces or other case is off → covered by absent_empty_or_off_reads_off; a CRLF file is on → covered by on_reads_on
- Task 3 — edges derived: the setting turning back off → covered by a_tick_that_reads_a_changed_setting_publishes_it_before_the_first_look_ends; a tick after the first look → covered by a_tick_after_the_first_look_follows_the_setting_too
- Task 4 — edges derived: a later age keeps the key → covered by a_change_line_is_keyed_by_its_kind_and_marks_a_change; a nested line never marks → covered by no_other_line_marks_a_change
- Task 5 — edges derived: none beyond the listed behaviours, because it declares types and fixture values only
- Task 6 — edges derived: a scene attached while stopped starts when motion starts → covered by a_scene_attached_while_stopped_starts_when_motion_starts; an entrance asked while stopped starts nothing → covered by an_entrance_asked_while_stopped_starts_nothing
- Task 7 — edges derived: a mark leaves a stone that stops running → covered by a_ball_mark_stands_on_each_stone_marked_running_and_on_no_other
- Task 8 — edges derived: the first draw with reduced motion on runs no entrance → covered by the listed nothing_runs_on_any_body_with_pause_on_or_with_reduced_motion_on; a pause set on one screen holds on the next → to be added
- Cases added beyond the instruction: 4 so far
- Instruction cases not delivered: 0 so far
- Task 1 to 8 placement: the reduced-motion read → native-services and the desk; running and marks_change → project-view; effects → motion-controller; drawing and the pause control → view-renderer
