Run: claude-development-implementation-20261210-113001-32097.phases.jsonl

Language resolution:
- Rust — declared in project.md, chain step 1; TypeScript — declared in project.md, chain step 1
- Rust packet opened (rust/README.md): Toolchain, Layout, Quality gates, Conventions, Errors and logging, Testing, Gate environment
- rust/conventions.md:68 — "A value with a closed set of possibilities is an `enum`, never a string." → the source of a group of lines and the kind of a mark are enums in change_marks
- rust/conventions.md:49 — "**A `///` on a public item carries a worked example, and the example is a test.**" → each new public item gets a doc example
- rust/conventions.md:115 — "A production file is at most 400 counted lines" → the ledger is split into four files, each within it
- rust/layout.md:78 — "**A bounded area is a directory under `src/` with a file of its own beside it**" → domain/change_marks.rs beside domain/change_marks/
- rust/testing.md:63 — "**Layer 1 lives in a child file beside the module and may reach private items.**" → age/tests.rs, change_marks/tests.rs, desk/tests/change_marks.rs
- rust/quality_gates.md:52 — "**`-D warnings` is what makes it a gate.**" → each core task runs clippy with it, and cargo fmt --check
- rust/toolchain.md:95 — "**A dependency is a decision, and the smallest one is none.**" → no crate added
- rust/errors_logging.md — bore on nothing this change writes or runs: no operation added can fail and no event is emitted
- rust/environment.md — bore on nothing this change writes or runs
- TypeScript packet opened (typescript/README.md): Toolchain, Layout, Quality gates, Conventions, Errors and logging, Testing, Gate environment
- typescript/conventions.md:58 — "**`readonly` on every property and array a caller is not meant to change**" → Mark's fields are readonly
- typescript/conventions.md:36 — "**`type` for a data shape; `interface` only where declaration merging or `implements` is" → Mark is a type
- typescript/conventions.md:73 — "**A unit is given its collaborators through a type, as a constructor or function parameter.**" → change-mark.ts is handed its Document, and motion stays handed in through Surface and the header's parameter
- typescript/conventions.md:112 — "A production file is at most 400 counted lines" → change-mark.ts is new and project-view.ts and header.ts stay within it
- typescript/layout.md:49 — "**One module per file, and the file is named for what it exports.**" → web/src/view/change-mark.ts exports createChangeMark
- typescript/testing.md:72 — "**Layer 4 runs in a real browser, not a simulated DOM.**" → web/tests/ui/change-marks.test.ts runs under Vitest Browser Mode
- typescript/quality_gates.md:18 — "All three run on every change and all three run in CI, in that order" → oxfmt, oxlint and tsc run on the web tasks
- typescript/toolchain.md — bore on nothing this change writes or runs beyond running the gates through pnpm: no package added
- typescript/errors_logging.md — bore on nothing this change writes or runs: no failure is raised and nothing is logged
- typescript/environment.md — bore on nothing this change writes or runs

Step 1b review:
- Design coverage: the instruction covers change_design.md, with the departures its TL Review Notes name
- Task 1 — edges derived from its stated responsibility: a view with no mark serializes as before → covered by a_line_without_a_mark_and_a_view_without_a_state_mark_serialize_as_before; the age's unit boundaries → covered by the three age_words tests
- Task 2 — edges derived from its stated responsibility: a nested line that leaves under a kept parent draws the gone line → added as a_nested_line_leaving_draws_the_gone_line; a line that left and comes back is new → added as a_line_that_left_and_comes_back_is_marked_new; a second draw changes nothing → covered by drawing_again_against_the_returned_ledger_changes_nothing
- Task 3 — edges derived from its stated responsibility: a returning journey reading with no answer yet has no group → covered by a_reading_not_shown_unread_or_unreachable_has_no_group
- Task 4 — edges derived from its stated responsibility: none beyond the listed behaviours, because publish, reopen, hidden screen and relaunch are the four ways the session's memory is read or lost
- Task 5 — edges derived from its stated responsibility: none beyond the listed behaviours, because it changes one constant
- Task 7 — edges derived from its stated responsibility: a mark the view stops giving is removed → added as a_mark_the_view_no_longer_gives_is_removed; markup in a mark's words is drawn as text → added as a_marks_words_are_drawn_as_text
- Task 8 — edges derived from its stated responsibility: controls recreated after another screen do not raise a standing mark → covered by a_header_mark_on_the_first_draw_of_the_controls_does_not_rise
- Cases added beyond the instruction: 4 planned
- Instruction cases not delivered: 0 — none known at review
- Task 1 placement: age words → project-view, written there instead of project_screen/changed.rs
- Task 2 placement: comparing views and keeping marks → project-view, already in place
- Task 3 placement: naming the lines each answer drew → project-view, already in place
- Task 4 placement: holding the ledger → instance-session's session record, already in place; drawing with it → project-view, already in place
- Task 5 placement: no new logic
- Task 6 placement: no new logic
- Task 7 placement: drawing a mark → view-renderer, already in place; the rise → motion-controller's existing rise
- Task 8 placement: drawing the header's mark → view-renderer, already in place
- Task 9 placement: no new logic
