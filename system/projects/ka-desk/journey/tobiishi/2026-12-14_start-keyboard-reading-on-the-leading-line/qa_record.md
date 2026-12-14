# QA record — 2026-12-14_start-keyboard-reading-on-the-leading-line

**Inputs read:** Change spec no Status line · Change request no Status line · NFDR Settled (main) · FDR Settled · existing Behave scenarios and their fixture helpers no Status line.

Change: 2026-12-14_start-keyboard-reading-on-the-leading-line

Way in: browser

Base commit: 1b65167f331c8c23d42a106a0c0493dcbe9c3f8d

Red commit: b111e8be2af53edd0f3c3b4e0545a7002cd86b0c

Scenario: features/ka_desk_keeps_independent_mark_ages_while_reading.feature:6 — kept — CP-538 — passed
Scenario: features/ka_desk_lets_the_owner_pause_motion.feature:14 — kept — CP-528, CP-530 — passed
Scenario: features/ka_desk_lets_the_owner_pause_motion.feature:120 — kept — CP-530 — passed
Scenario: features/ka_desk_marks_each_change_of_state_where_it_happened.feature:199 — kept — CP-538 — failed
Scenario: features/ka_desk_marks_each_change_of_state_where_it_happened.feature:247 — kept — CP-531, CP-538, CP-539 — passed
Scenario: features/ka_desk_moves_a_change_mark_only_while_motion_runs.feature:36 — kept — CP-538 — passed
Scenario: features/ka_desk_moves_a_change_mark_only_while_motion_runs.feature:51 — kept — CP-538 — passed
Scenario: features/ka_desk_opens_a_project_the_owner_names.feature:41 — kept — CP-532, CP-539 — passed
Scenario: features/ka_desk_preserves_keyboard_reading_through_live_updates.feature:34 — kept — CP-531, CP-539 — passed
Scenario: features/ka_desk_preserves_keyboard_reading_through_live_updates.feature:35 — kept — CP-531, CP-539 — passed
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

Review notes: Accepted implementation re-run: the ask record has open.phase re-run and the implementation answer accepted. The reason requests revising the old assertion that cleared all marks on server loss because CP-538 keeps an existing item's word until that item changes or the project switches (change_spec.md:L31). Revised the existing loss/recovery scenario in place, rather than duplicating it: age the review mark to 1 min ago before loss; require that same item and age during loss and after recovery; require it to remain the only marked item with no just-now mark. This distinguishes retaining a standing mark from creating a fresh update and makes an age reset observable; recovery and no-spurious-update proof remain. Reused the committed scripted-server fixture and browser steps, adding one immediate browser assertion to change_mark_steps.py. It reads the surviving line once after the loss/recovery status is visible: waiting for the age could let a reset mark grow back to 1 min ago and falsely pass. No product code or dependencies changed, and neither design nor instruction was read. Language resolution: step 1 project-card Languages selects Rust and TypeScript, whose routers were opened; this layer-7 glue uses Python, whose router and seven concerns were read, with NFDR § 9 and the Behave starter fixing its home. The Python compile gate and git diff --check exited 0. Sort: CP-526/CP-527 opening focus and CP-532 successful list-return focus are changed, because the spec replaces first-button focus with the leading reading line (change_spec.md:L21-L22,L30). CP-528 keyboard traversal/actions/Escape, CP-529 entrance/interruption, CP-530 stopping controls, CP-531 live focus/scroll/replacement, CP-532 refusal/Escape, CP-538 item identity/independent ages/word lifetime and CP-539 announcements are kept: the spec requires preserving those parts of the opening operation (change_spec.md:L23-L32). CP-533 through CP-536 are proof/isolation obligations, not additional user behaviours; the prescribed machine, architecture, security and native checks belong to their named stages (change_spec.md:L36-L39). CP-537's altered-target reflow remains covered by the existing opening variants; unrelated layout/font implementation is untouched (change_spec.md:L40,L97). All existing opening, live-focus, motion, list and independent-age scenarios remain in place. The revised CP-538 scenario is kept, not relabelled new to disguise a pre-existing failure. The record's outcomes are supplied by this run's draft verdict, not by the accepted ask's account of developer tests. Homes: structure map § 3 Product and Behave starter § What you add for scenarios; § 2 Per-project and development_path target --kind qa for this record. This run's verdict: --check-qa-red --draft exited 1, reporting main is red for features/ka_desk_marks_each_change_of_state_where_it_happened.feature:199. Base 1b65167f331c8c23d42a106a0c0493dcbe9c3f8d passed all 154 baseline scenarios; the overlaid run reported 165 scenarios, 156 passed and 9 failed. Eight new opening/list variants failed before the change; the revised kept CP-538 scenario failed because the surviving review line had no mark during server loss (assertion output: The surviving line 'Step: review' in 'Running now' did not keep its mark aged '1 min ago': ['Step: review']). No recovery pass is claimed for that scenario. Both kept live-focus/connection scenarios at features/ka_desk_preserves_keyboard_reading_through_live_updates.feature:34 and :35 passed in this verdict. Base and red slots use this run's answer and new red commit, replacing the prior run's values.
