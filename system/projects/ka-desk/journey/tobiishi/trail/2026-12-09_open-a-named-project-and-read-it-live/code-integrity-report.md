# Code integrity report — open-a-named-project-and-read-it-live

Integrity: pass

Six bugs were found against the spec and fixed, and two tests that used hand-written fakes or a time window were rewritten. Nothing was moved and nothing was split.

## Deferrals

None. The newest closing marker, `developer: 2026-12-09_open-a-named-project-and-read-it-live — implementation complete` (281f5a4b), carries `Deferred: none.`, so there is nothing to check.

## What was reviewed

The code the change added to ka-desk (product path `products/ka-desk`, inside this instance, so one repo takes every commit):

- `crates/ka-desk-core/src/domain/`: the desk's opening and following (`desk/opening.rs`, `desk/following.rs`), the open project and its held readings (`project.rs`), the project view (`project_screen.rs`, `project_screen/running.rs`, `project_screen/stands.rs`), the screen's offers (`screen.rs`, `screen/project.rs`), the session's openings (`session.rs`, `session/opening.rs`).
- `crates/ka-desk-app/src/adapters/journey_server.rs` with its answer checks (`journey_server/shapes.rs`) and its test fakes (`journey_server/fakes.rs`, `journey_server/fakes/mcp.rs`).
- `web/src/view/project-field.ts` and `web/src/view/list-layer.ts`.
- The tests over all of these, under `crates/*/src/**/tests.rs`, `crates/ka-desk-app/tests/` and `web/tests/`.

## The intent

The change's `tl_instruction.md` first, then `change_spec.md` (CP-59 to CP-109), with `change_design.md`, `change_text.md`, `qa_record.md` and the product's `docs/fdr.md` as context. No test was read off the code.

## Tests added or fixed

Committed red in 5006a5e1, before any code fix.

Added:

- `project_screen/tests.rs` `a_reading_no_longer_offered_shows_nothing_it_held_and_says_it_cannot_be_shown_yet` — CP-73: a reading the connected server stops offering leaves its part saying it cannot be shown yet, and nothing it held stands in. Red: the held change step and walks stayed on screen.
- `project_screen/tests.rs` `while_lost_every_line_drawn_from_a_held_reading_carries_its_old_mark` — CP-91: every part keeps its last reading, marked old with the time it was read. Red: "Nothing is running", "No station is open" and "No seed is picked" carried no mark.
- `project_screen/tests.rs` `a_lost_server_keeps_the_state_it_last_read_marked_old` — CP-89, CP-91. Green; it guards the fix above against dropping the header's held state.
- `desk/opening/tests.rs` `a_project_that_opens_clears_every_instances_refusal_as_the_list_closes` — CP-67, CP-68: a refusal shows until the list closes, and the list closes when a project opens. Red: another instance's refusal stayed.
- `desk/following/tests.rs` `a_reopening_waits_while_tools_are_missing_and_reads_once_the_list_would_show` — CP-71 with CP-59: the last project is reopened once the body would be the project list. Red: the one-time decision was spent while the missing-tools screen was the body, so the project was never reopened.
- `tests/journey_server.rs` `a_walk_step_with_null_where_the_server_declares_a_string_is_unusable_wrong_type` — CP-77: a step's `step`, `run`, `row` and `document` are strings when present, and only `move` may be null. Red: null was taken as absent.
- `tests/journey_server.rs` `a_latest_report_of_a_kind_outside_its_closed_set_is_unusable_wrong_type` — CP-77: a latest report whose kind is outside the server's declared set is an unusable answer. Red: any string passed.
- `web/tests/ui/project-field.test.ts` `when_the_control_with_focus_is_withdrawn_focus_goes_to_the_field_and_never_to_the_page` — CP-79, FDR R-124. Red: focus fell to the page body.

Fixed:

- `project_screen/tests.rs`, the not-offered case — it asserted the held state still showed while the server no longer offered walk states, which is the bug CP-73 forbids. It now asserts the state cannot be shown yet, with no old mark.
- `desk/opening/tests.rs` — a hand-written `Fake` port with call counting was replaced by mockall expectations (`withf`, `times`), with the desk reached through a `Weak` slot for re-entrant calls. The testing doctrine allows a hand-written fake only for a port that keeps state or drives time, from one test-support module.
- `desk/tests.rs` — a hand-written shared log was replaced by a mockall `MockLog` expecting the one `tool_missing` line.
- `tests/responsiveness.rs` — both tests judged a time window. They now wait on the event: the shell holds until the test releases it, and the scripted server (`fakes/mcp.rs`, test support behind the `testing` feature) holds each reply until released and signals each call. The test asserts the window still works while the call is held, then releases it. No test has a deadline of its own.

## The finding

Six bugs, each fixed in the green commit:

1. **A withdrawn reading kept showing what it held** (CP-73). `project_screen/running.rs` now shows a reading the connected server does not offer as "can't be shown yet", and the header shows walk state only while walk states are offered or the server is lost.
2. **Lines drawn from a held reading lost their old mark while the server was lost** (CP-91). "Nothing is running", "No station is open" and "No seed is picked" now carry the mark. `project_screen.rs` gains `old_since` and `read_at_mark` to build it.
3. **Opening a project left other instances' refusals behind** (CP-67, CP-68). `desk/opening.rs` now clears every instance's refusal and unusable line when the project opens.
4. **The reopening was decided too early** (CP-71, CP-59). `desk/following.rs` now waits to decide while a tool is missing or a core is being looked for. The unused `_now` parameter of `land` was removed.
5. **Two answer shapes were checked too loosely** (CP-77). In `shapes.rs`, a step's null is now accepted only for `move`, and a report's kind must be one of `shukuba-refine` or `nemawashi-refine`.
6. **Focus fell to the page when the open control was withdrawn while it had focus** (CP-79, FDR R-124). `project-field.ts` now moves focus to the field the control opens.

Two test repairs, covered under *Tests added or fixed*: the hand-written fakes and the time-window tests.

Tests run, by the runner the card names, from the product root:

- Red (5006a5e1): core lib 218 passed and 5 failed. `journey_server` 2 failed. Web `project-field` 1 failed.
- Green: core lib 223 passed and 0 failed. `journey_server` 17 passed. `responsiveness` 2 passed. `native_fakes` (with `test-bridge`) 8 passed. Web vitest 164 passed in 19 files. Playwright e2e 18 passed.
- Clean: `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `cargo fmt --all -- --check`, `tsc --noEmit`, `oxlint --type-aware --deny-warnings` and `oxfmt --check`.

This run also ran the whole Rust workspace suite and the e2e suite, which the skill leaves to the close. All passed. The close's own run still stands.

## Calls made

1. **The Behave step files were not split.** `.behave/features/steps` is QA's work, written as acceptance tests, and is not production code under the budget. The earlier ka-desk changes took the same reading. Owner: Principal Architect. If ruled otherwise, the step files would be split by the budget rule in a later change.
2. **The old mark on "Nothing is running" uses the older of its two reads.** The line draws on both the change step and the walk states (CP-82), and CP-91 marks a line with "the time it was read". Showing the older time never claims the screen is fresher than it is. Owner: the content seat, through `change_text.md`. If ruled otherwise, the line would show the newer time, or one mark per reading.
3. **The reopening waits while a tool is missing or a core is being looked for.** CP-71 says the reopening happens "after the first look", and CP-59 puts the missing-tools and looking-for screens in front of the list. Read together, the decision waits until the list would be the body. Owner: PM. If ruled otherwise, the reopening would be spent at the first look and lost behind those screens.
4. **The e2e "within two seconds" tests stay.** Each is a time-window test, but NFDR QC-32 fixes the two-second bar as a product requirement, so it is the requirement under test, not a test's own deadline. Owner: Principal Architect. If ruled otherwise, the bar would be proved another way and the tests rewritten.
5. **Extra properties in an answer are tolerated.** CP-77 names a missing field, a wrong type and non-JSON as unusable. The declared output shapes do not forbid extra properties, so none was added as a rule. Owner: Architect. If ruled otherwise, `shapes.rs` would refuse unknown keys.
6. **No new doc examples.** The functions this review added are `pub(super)`, and the Rust packet's worked-example rule covers public items. Earlier changes put examples only on pure value functions. Owner: Principal Architect.
7. **Focus moves to the field when the control is withdrawn.** CP-79 says focus "goes to what takes its place". The withdrawn control has no successor in its place, and the field it opens is the nearest control the keyboard can reach. The page itself is ruled out by FDR R-124. Owner: the UX seat. If ruled otherwise, focus would go to the withdrawn line.

Handed on:

- **The journey reading withdrawn while a project is open** goes to shukuba-refine, as an entry appended to `deferred_decisions.md`. Fixing it needs words `change_text.md` does not have.
- **For the PM: the card's `Test command:` never runs `tests/native_fakes.rs`.** That file needs `--features test-bridge`, and the command does not pass it. It holds the layer-2 bridge tests, including the new warn-line cases. They pass when run with the feature. The command, or the file's feature gate, needs a decision.

## Placement

The parts table, `docs/SDD.md` § 3, was read. Every piece of logic the change's commits added is already in its owning part. The domain rules are in `ka-desk-core`, the server transport and answer checks in `ka-desk-app`'s journey-server adapter, and the drawing in `web/src/view`. Nothing was moved, so there is no placement commit.

## Split

None. Every production file the change touched is within the Rust and TypeScript budgets of 400 counted lines per file and 50 per function. The largest touched files are `session.rs` at 329 lines and `desk/following.rs` at 327 lines (280 counted). After the fixes: `project_screen/running.rs` 206, `shapes.rs` 234, `desk/opening.rs` 195, `project-field.ts` 132.

## The language resolution

The resolution stopped at its first step: `project.md` `Languages:` names Rust and TypeScript. Both packets were read with all their concern files: the Rust packet and the TypeScript packet under `<CORE>/doctrine/engineering/languages/`, with `<CORE>/doctrine/engineering/languages/README.md` and `developer_standards.md`. `arch_defaults.md` and `testing_doctrine.md` were read beside them. The testing doctrine's rule on hand-written fakes and time windows drove the two test repairs above.
