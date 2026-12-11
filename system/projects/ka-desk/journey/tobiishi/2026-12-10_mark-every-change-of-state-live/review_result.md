Run: codex-development-implementation-20261211-120548-91427.phases.jsonl

Language resolution:
- Rust and TypeScript — declared in project.md Languages:, chain step 1.
- Both packet routers opened; each routes Toolchain, Layout, Quality gates, Conventions, Errors and logging, Testing, Gate environment.
- <CORE>/doctrine/engineering/languages/rust/toolchain.md:86 — "- **CI builds and tests with `--locked`.** The flag "asserts that the exact same dependencies and" → no dependency or lockfile changes; use the existing Cargo/pnpm runners.
- <CORE>/doctrine/engineering/languages/rust/layout.md:76 — "- **One module per file, and the file is named for what it holds.** A module holding the `FileTree`" → extend the existing test files listed by the plan.
- <CORE>/doctrine/engineering/languages/rust/quality_gates.md:52 — "**`-D warnings` is what makes it a gate.** `cargo clippy -- -Dwarnings` is the vendor's own form for" → run the named formatter, linter and compiler gates.
- <CORE>/doctrine/engineering/languages/rust/conventions.md:120 — "- A test file is at most 800 counted lines, counted as a production file's are, and a test file at 800 is within its budget. No line of test code counts toward a production file's size." → keep modified test files below 800 lines; typed supplied records retained.
- <CORE>/doctrine/engineering/languages/rust/testing.md:63 — "- **Layer 1 lives in a child file beside the module and may reach private items.** The module file" → ledger uses supplied Moments; Desk receives mockall ports; renderer receives checked bridge mocks.
- <CORE>/doctrine/engineering/languages/rust/environment.md:16 — "**Where the product's CI builds Rust on macOS, Rust's gates run in the macOS guest. Otherwise they run" → the whole-suite environment remains the chain close; task gates follow the landing prompt.
- <CORE>/doctrine/engineering/languages/rust/errors_logging.md — bore on nothing this run writes or runs; no error or logging policy changes.
- <CORE>/doctrine/engineering/languages/typescript/toolchain.md:52 — "## Package manager — pnpm" → no dependency or lockfile changes; use the existing Cargo/pnpm runners.
- <CORE>/doctrine/engineering/languages/typescript/layout.md:49 — "- **One module per file, and the file is named for what it exports.** A module exporting the" → extend the existing test files listed by the plan.
- <CORE>/doctrine/engineering/languages/typescript/quality_gates.md:18 — "All three run on every change and all three run in CI, in that order — formatting first, because a" → run the named formatter, linter and compiler gates.
- <CORE>/doctrine/engineering/languages/typescript/conventions.md:58 — "- **`readonly` on every property and array a caller is not meant to change**, and a function returns" → keep modified test files below 800 lines; typed supplied records retained.
- <CORE>/doctrine/engineering/languages/typescript/testing.md:72 — "- **Layer 4 runs in a real browser, not a simulated DOM.** Vitest Browser Mode runs "tests in the" → ledger uses supplied Moments; Desk receives mockall ports; renderer receives checked bridge mocks.
- <CORE>/doctrine/engineering/languages/typescript/environment.md:16 — "**TypeScript's gates run in a Linux container on the official Node image, at the Node version the" → the whole-suite environment remains the chain close; task gates follow the landing prompt.
- <CORE>/doctrine/engineering/languages/typescript/errors_logging.md — bore on nothing this run writes or runs; no error or logging policy changes.

Step 1b review:
- Design coverage: the instruction covers change_design.md, with the departures its TL Review Notes name
- Task 1 — edges derived from its stated responsibility: a view with no mark serializes as before, and a line with no mark field reads back → covered by a_line_without_a_mark_and_a_view_without_a_state_mark_serialize_as_before; the age's unit boundaries → covered by the three age_words tests
- Task 2 — edges derived from its stated responsibility: a nested line that leaves under a kept parent draws the gone line → added as a_nested_line_leaving_draws_the_gone_line; a line that left and comes back is new → added as a_line_that_left_and_comes_back_is_marked_new; a second draw changes nothing → covered by drawing_again_against_the_returned_ledger_changes_nothing
- Task 3 — edges derived from its stated responsibility: a returning journey reading with no answer yet has no group → covered by a_reading_not_shown_unread_or_unreachable_has_no_group; a lost server that offers nothing still names its held groups → covered by a_lost_server_with_held_answers_still_names_its_groups
- Task 4 — edges derived from its stated responsibility: none beyond the listed behaviours, because publish, reopen, hidden screen and relaunch are the four ways the session's memory is read or lost
- Task 5 — edges derived from its stated responsibility: none beyond the listed behaviours, because it changes one constant; the kept key, place and age are covered by the existing change-line and age tests
- Task 6 — edges derived from its stated responsibility: none, because it declares types only
- Task 7 — edges derived from its stated responsibility: a mark the view stops giving is removed → added as a_mark_the_view_no_longer_gives_is_removed; markup in a mark's words is drawn as text → added as a_marks_words_are_drawn_as_text; a redraw of the same view starts no second rise → asserted inside a_newly_given_mark_rises_once_and_the_lines_words_do_not_move
- Task 8 — edges derived from its stated responsibility: a newer age starts nothing and a replaced key rises again → added as a_newer_age_starts_nothing_on_the_header_mark_and_a_replaced_key_rises_again; a new header mark while motion is paused shows its words and nothing animates → added as with_motion_paused_a_new_header_mark_shows_its_words_and_nothing_animates; the mark sits in no button and no live region → asserted inside the_header_mark_sits_after_the_state_words_and_before_old; controls drawn again after another screen do not raise a standing mark → covered by a_header_mark_on_the_first_draw_of_the_controls_does_not_rise
- Task 9 — edges derived from its stated responsibility: none beyond the listed behaviours, because it adds one requirement to the shared body of the two timing tests
- Cases added beyond the instruction: 6
- Instruction cases not delivered: 0
- Task 1 placement: age words → project-view, written in domain/age.rs instead of project_screen/changed.rs
- Task 2 placement: comparing views and keeping marks → project-view, already in place
- Task 3 placement: naming the lines each answer drew → project-view, already in place
- Task 4 placement: holding the marks → instance-session's session record, already in place; drawing with them → project-view, already in place
- Task 5 placement: no new logic
- Task 6 placement: no new logic
- Task 7 placement: drawing a mark and choosing which to raise → view-renderer, already in place; the rise → motion-controller's existing rise
- Task 8 placement: drawing the header's mark → view-renderer, already in place; the rise → motion-controller's existing rise
- Task 9 placement: no new logic

- Task 10 — edges derived from its stated responsibility: empty versus absent sources must differ → planned empty_absent_and_unchanged_returning_groups_keep_independent_stamp_lifetimes; cross-source removals → planned only_another_removal_in_the_same_part_replaces_that_parts_removal_stamp
- Task 10 placement: no new logic
- Task 11 — edges derived from its stated responsibility: the journey-only intermediate opening must publish before following → planned same_project_reopening_keeps_both_stamps_through_the_journey_only_view; same name across instances → planned the_same_project_name_on_another_instance_starts_without_marks
- Task 11 placement: no new logic
- Task 12 — edges derived from its stated responsibility: zero is still a required number; non-project screens carry no serial → planned a_project_view_always_serializes_its_successful_opening_as_a_number
- Task 12 placement: no new logic
- Task 13 — edges derived from its stated responsibility: successful navigation must preserve mark DOM identity and prevent a new rise → planned same_project_success_closes_the_layer_without_replacing_standing_marks and a_same_project_success_and_age_only_view_start_no_new_rise_for_a_standing_mark
- Task 13 placement: no new logic

Developer Review Notes (vs tl_instruction.md):
- Inherited tasks 1–9 remain landed; appended tasks 10–13 use the already-green lane after checking the implementations named by their reasons.
- Process departure: a review prompt range was opened directly after the review phase had been entered; subsequent phase prompts are obtained only through phase_prompt.py.
