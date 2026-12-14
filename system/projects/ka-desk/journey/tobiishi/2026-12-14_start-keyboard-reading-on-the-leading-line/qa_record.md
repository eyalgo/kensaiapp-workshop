# QA record — 2026-12-14_start-keyboard-reading-on-the-leading-line

**Inputs read:** Change spec no Status line · Change request no Status line · NFDR Settled (main) · FDR Settled · existing Behave scenarios and their fixture helpers no Status line.

Change: 2026-12-14_start-keyboard-reading-on-the-leading-line

Way in: browser

Base commit: 9b27c642280b207147eb7e058a50bb6e8dd90f51

Red commit: dce891788ff24bb23c073b9bb654d997ae5e18cf

Scenario: features/ka_desk_keeps_independent_mark_ages_while_reading.feature:6 — kept — CP-538 — passed
Scenario: features/ka_desk_lets_the_owner_pause_motion.feature:14 — kept — CP-528, CP-530 — passed
Scenario: features/ka_desk_lets_the_owner_pause_motion.feature:120 — kept — CP-530 — passed
Scenario: features/ka_desk_marks_each_change_of_state_where_it_happened.feature:242 — kept — CP-531, CP-538, CP-539 — passed
Scenario: features/ka_desk_moves_a_change_mark_only_while_motion_runs.feature:36 — kept — CP-538 — passed
Scenario: features/ka_desk_moves_a_change_mark_only_while_motion_runs.feature:51 — kept — CP-538 — passed
Scenario: features/ka_desk_opens_a_project_the_owner_names.feature:41 — kept — CP-532, CP-539 — passed
Scenario: features/ka_desk_preserves_keyboard_reading_through_live_updates.feature:34 — kept — CP-531, CP-539 — failed
Scenario: features/ka_desk_preserves_keyboard_reading_through_live_updates.feature:35 — kept — CP-531, CP-539 — failed
Scenario: features/ka_desk_returns_to_the_last_project.feature:39 — kept — CP-528, CP-532 — passed
Scenario: features/ka_desk_sets_the_scene_moving.feature:120 — kept — CP-529 — passed
Scenario: features/ka_desk_sets_the_scene_moving.feature:137 — kept — CP-528, CP-529 — passed
Scenario: features/ka_desk_shows_nothing_of_a_journey_reading_the_server_stops_offering.feature:83 — kept — CP-531 — passed
Scenario: features/ka_desk_starts_keyboard_reading_on_the_leading_line.feature:26 — new or changed — CP-526, CP-527, CP-528, CP-529 — failed
Scenario: features/ka_desk_starts_keyboard_reading_on_the_leading_line.feature:27 — new or changed — CP-526, CP-527 — failed
Scenario: features/ka_desk_starts_keyboard_reading_on_the_leading_line.feature:28 — new or changed — CP-526, CP-527, CP-530 — failed
Scenario: features/ka_desk_starts_keyboard_reading_on_the_leading_line.feature:29 — new or changed — CP-526, CP-527, CP-530 — failed
Scenario: features/ka_desk_starts_keyboard_reading_on_the_leading_line.feature:30 — new or changed — CP-526, CP-527, CP-537 — failed
Scenario: features/ka_desk_starts_keyboard_reading_on_the_leading_line.feature:31 — new or changed — CP-526, CP-527, CP-537 — failed
Scenario: features/ka_desk_starts_keyboard_reading_on_the_leading_line.feature:45 — new or changed — CP-526, CP-532 — failed
Scenario: features/ka_desk_starts_keyboard_reading_on_the_leading_line.feature:46 — new or changed — CP-526, CP-532 — failed

Review notes: Sort: CP-526 and CP-527's initial focus are changed; CP-528's traversal, activation and Escape, CP-529's entrance/interruption, CP-530's stopping controls and CP-531's retention/replacement are kept; CP-532's successful list-return target is changed while refusal/Escape are kept; CP-538's identity/independent ages and CP-539's announcements are kept (change_spec.md:L21-L32). CP-533–CP-536 are required proof and isolation obligations, not additional user behaviours; their machine, architecture, security and native checks remain at their prescribed stages (change_spec.md:L36-L39). CP-537's altered-target reflow is checked in the opening variants; unrelated layout/font implementation is untouched (change_spec.md:L40,L97). The first-paint observer sharpens E1/E3 by observing before opening; six variants distinguish keyboard/pointer, pause, reduced motion, narrow reflow and doubled text (change_spec.md:L46-L56). The existing entrance scenario's Tab oracle accepts a programmatically focused reading line outside the recurring Tab order, retaining the actual-key/next-control assertion without inventing a stop (change_spec.md:L23; products/ka-desk/.behave/features/steps/entrance_steps.py, TAB_ORDER_NOTE). Existing kept scenarios remain in place, named above rather than duplicated. The added independent-age scenario explicitly waits for the initial running step before changing the server; its initial assertion failed without that precondition and the corrected scenario passed in the last verdict (products/ka-desk/.behave/features/ka_desk_keeps_independent_mark_ages_while_reading.feature:L17-L18; --check-qa-red --draft: features/ka_desk_keeps_independent_mark_ages_while_reading.feature:6 — passed). Connection checks allow ordinary contractions of loss wording and report missing contextual announcements as assertion failures with observed live-region text; the first draft's two connection checks reported error, while the last verdict reported failed (change_spec.md:L32; --check-qa-red --draft: features/ka_desk_preserves_keyboard_reading_through_live_updates.feature:34 — failed; :35 — failed). Both kept failures concern loss announcements saying 'this instance' without naming host, contrary to CP-539; later recovery assertions were skipped, so no recovery pass is claimed (last verdict: main is red — features/ka_desk_preserves_keyboard_reading_through_live_updates.feature:34: failed, features/ka_desk_preserves_keyboard_reading_through_live_updates.feature:35: failed; change_spec.md:L32). Product languages resolve at step 1 to Rust and TypeScript, whose packet routers were opened; this layer-7 browser glue additionally uses the Python packet, with the product's NFDR § 9 overriding generic test layout (system/projects/ka-desk/project.md:L14; products/ka-desk/docs/nfdr.md:L620-L679). Scenario/step homes follow the structure map § 3 Product and the Behave starter § What you add; the record home is the path tool's qa target under the structure map § 2 Per-project.
