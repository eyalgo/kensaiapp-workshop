# QA record — 2026-12-14_start-keyboard-reading-on-the-leading-line

**Inputs read:** Change spec no Status line · Change request no Status line · NFDR Settled (main) · FDR Settled · existing Behave scenarios and their fixture helpers no Status line.

Change: 2026-12-14_start-keyboard-reading-on-the-leading-line

Way in: browser

Base commit: 1b65167f331c8c23d42a106a0c0493dcbe9c3f8d

Red commit: ce4d876fb0e46041a92668bef0740a24651ccece

Scenario: features/ka_desk_keeps_independent_mark_ages_while_reading.feature:6 — kept — CP-538 — passed
Scenario: features/ka_desk_lets_the_owner_pause_motion.feature:14 — kept — CP-528, CP-530 — passed
Scenario: features/ka_desk_lets_the_owner_pause_motion.feature:120 — kept — CP-530 — passed
Scenario: features/ka_desk_marks_each_change_of_state_where_it_happened.feature:199 — kept — CP-538 — passed
Scenario: features/ka_desk_marks_each_change_of_state_where_it_happened.feature:245 — kept — CP-531, CP-538, CP-539 — passed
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

Review notes: The owner confirmed that existing update marks stay hidden while the server is unreachable. The keyboard-reading spec now keeps that rule under CP-538 (change_spec.md:L31,L57). The existing browser scenario checks that all marks are hidden during loss and immediately verifies that the standing review mark returns at its original age after recovery, with no fresh mark. An immediate check distinguishes retained age from an age that reset and later reached the same value. The change keeps the scenario at line 199 and moves the following mark-and-focus scenario to line 245. The full draft verdict accepted the red against the base recorded above. The unchanged baseline had 154 passing scenarios. With the revised scenarios on that baseline, 157 passed and the eight new or changed opening scenarios failed as expected. Both outage-mark and mark-and-focus checks passed.
