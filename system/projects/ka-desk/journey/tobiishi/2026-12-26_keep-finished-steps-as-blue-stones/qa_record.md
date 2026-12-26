# QA record — 2026-12-26_keep-finished-steps-as-blue-stones

Change: 2026-12-26_keep-finished-steps-as-blue-stones

Way in: browser

Base commit: 12512a22bf4421e3d7e6623e1c4977972aeaecaf

Red commit: 3afb20b04c9aea4256fe78bd302579af83242cba

Scenario: features/ka_desk_draws_the_approved_gate_post_and_stones.feature:18 — kept — CP-679 — passed

Scenario: features/ka_desk_draws_the_scene_behind_the_project_view.feature:195 — kept — CP-683 — passed

Scenario: features/ka_desk_keeps_finished_steps_as_blue_stones.feature:19 — new or changed — CP-672, CP-678, CP-679, CP-680, CP-682, CP-684, CP-687, CP-696 — failed

Scenario: features/ka_desk_keeps_finished_steps_as_blue_stones.feature:55 — new or changed — CP-672, CP-673 — failed

Scenario: features/ka_desk_keeps_finished_steps_as_blue_stones.feature:86 — new or changed — CP-672, CP-680, CP-685 — failed

Scenario: features/ka_desk_keeps_finished_steps_as_blue_stones.feature:123 — new or changed — CP-673, CP-680, CP-685 — failed

Scenario: features/ka_desk_keeps_finished_steps_as_blue_stones.feature:156 — new or changed — CP-672, CP-673, CP-678, CP-684 — failed

Scenario: features/ka_desk_keeps_finished_steps_as_blue_stones.feature:185 — new or changed — CP-675, CP-676, CP-677 — failed

Scenario: features/ka_desk_keeps_finished_steps_as_blue_stones.feature:225 — new or changed — CP-676 — failed

Scenario: features/ka_desk_keeps_finished_steps_as_blue_stones.feature:255 — new or changed — CP-675, CP-689 — failed

Scenario: features/ka_desk_keeps_finished_steps_as_blue_stones.feature:288 — new or changed — CP-681, CP-688 — failed

Scenario: features/ka_desk_keeps_finished_steps_as_blue_stones.feature:309 — new or changed — CP-686 — failed

Scenario: features/ka_desk_keeps_finished_steps_as_blue_stones.feature:328 — new or changed — CP-694 — failed

Scenario: features/ka_desk_keeps_marks_when_another_reading_changes.feature:12 — new or changed — CP-672, CP-684 — failed

Scenario: features/ka_desk_keeps_stones_still_while_motion_is_stopped_and_lets_a_leaving_stone_go_at_once.feature:16 — new or changed — CP-681, CP-688 — failed

Scenario: features/ka_desk_keeps_stones_still_while_motion_is_stopped_and_lets_a_leaving_stone_go_at_once.feature:37 — kept — CP-674, CP-677 — passed

Scenario: features/ka_desk_keeps_the_turned_scene_over_every_edge_of_the_window.feature:22 — kept — CP-690 — passed

Scenario: features/ka_desk_marks_a_step_leaving_running_now.feature:12 — kept — CP-673 — passed

Scenario: features/ka_desk_marks_each_change_of_state_where_it_happened.feature:42 — new or changed — CP-672, CP-684 — failed

Scenario: features/ka_desk_moves_the_stone_of_a_step_that_changes.feature:19 — new or changed — CP-680, CP-681 — failed

Scenario: features/ka_desk_moves_the_stone_of_a_step_that_changes.feature:61 — kept — CP-676 — passed

Scenario: features/ka_desk_moves_the_stone_of_a_step_that_changes.feature:98 — new or changed — CP-681, CP-689 — failed

Scenario: features/ka_desk_reads_through_the_cores_own_journey_server.feature:14 — kept — CP-690 — passed

Scenario: features/ka_desk_stands_both_panel_columns_straight.feature:30 — kept — CP-690 — passed

Review notes: (1) Five existing scenarios had clauses that pin the old model, where a step that gives way leaves. Each is rewritten as the spec's Gap 11 states, and none is loosened: the pause scenario, the two stone-movement scenarios, the first scenario of the marks-kept feature and "A new step under the same change". They are recorded as changed because each now fails before the change. Without the rewrite, the close would fail them on the finished code, and the developer may not edit the scenario folder. (2) The spec's Example rows for CP-672 to CP-690 are collapsed into 11 new scenarios, one per behaviour, so that no two show the same thing. Row 1 and row 2 are one scenario, and so are rows 10 and 11, rows 16 to 18, rows 19 and 20, and rows 14 and 15. The "Pause motion" row is the changed pause scenario. (3) Added: the step-order step reads only the lines nested under "Change in flight", because "Running now" also lists a walk's own step lines, and CP-684 puts done lines under the change's line. (4) Added: the existing check "Running now ends with exactly one unnamed removal line" cannot hold once a done line keeps its own "just now" mark (Example row 5). The new scenario uses a step that checks the last line is an unnamed removal line, without counting other marks. (5) Not shown: CP-685's rule that a done line drawn again after a change with no name keeps its first age. Showing that a reused age is not a fresh one needs a mark at least a minute old, so it is left to the core's unit tests at layer 1 (CP-698). (6) Not shown: the "ka-desk quits and opens again" row of CP-676. ka-desk holds nothing between launches, and the project-switch scenario already shows the kept steps going. (7) No scenario: CP-691 to CP-693, CP-695 and CP-697 to CP-699 state checks on the build, not behaviour seen from outside, as the spec's own coverage note says. CP-674's "nothing from before the opening" and CP-679's running look are kept behaviour, already held. (8) The mark words "New" and "Updated" are the content seat's, so no step names them. CP-685 is shown by comparing marks: a step that comes back done carries the same word as a newly given step, and a step that turns done carries a different one. (9) The word "done" is named in steps because CP-684 fixes it exactly. The chip check holds it to DESIGN.md's chip-done colours, primary on white.
