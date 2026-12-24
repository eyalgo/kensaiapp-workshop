# QA record — 2026-12-23_mark-step-and-reading-changes-live

Change: 2026-12-23_mark-step-and-reading-changes-live

Way in: browser

Base commit: 7272d8826fc9b7a01587c60d0df91f9b802414c4

Red commit: 8746bc54b0b61f048731ca4c88c93823e04687c1

Scenario: features/ka_desk_keeps_a_header_mark_while_its_reading_is_withdrawn.feature:13 — new or changed — CP-581 — failed

Scenario: features/ka_desk_keeps_stones_still_while_motion_is_stopped_and_lets_a_leaving_stone_go_at_once.feature:16 — kept — CP-572 — passed

Scenario: features/ka_desk_keeps_stones_still_while_motion_is_stopped_and_lets_a_leaving_stone_go_at_once.feature:36 — kept — CP-573 — passed

Scenario: features/ka_desk_marks_each_change_of_state_where_it_happened.feature:126 — new or changed — CP-581 — failed

Scenario: features/ka_desk_moves_the_stone_of_a_step_that_changes.feature:19 — new or changed — CP-571 — failed

Scenario: features/ka_desk_moves_the_stone_of_a_step_that_changes.feature:43 — new or changed — CP-570 — failed

Scenario: features/ka_desk_moves_the_stone_of_a_step_that_changes.feature:61 — new or changed — CP-570 — failed

Scenario: features/ka_desk_moves_the_stone_of_a_step_that_changes.feature:80 — new or changed — CP-570 — failed

Scenario: features/ka_desk_moves_the_stone_of_a_step_that_changes.feature:98 — new or changed — CP-570 — failed

Scenario: features/ka_desk_moves_the_stone_of_a_step_that_changes.feature:118 — kept — CP-570 — passed

Scenario: features/ka_desk_says_when_a_running_now_reading_stops_being_given_or_is_given_again.feature:22 — new or changed — CP-575 — failed

Scenario: features/ka_desk_says_when_a_running_now_reading_stops_being_given_or_is_given_again.feature:74 — new or changed — CP-575 — failed

Scenario: features/ka_desk_says_when_a_running_now_reading_stops_being_given_or_is_given_again.feature:102 — kept — CP-574 — passed

Scenario: features/ka_desk_says_when_a_running_now_reading_stops_being_given_or_is_given_again.feature:113 — new or changed — CP-577 — failed

Scenario: features/ka_desk_says_when_a_running_now_reading_stops_being_given_or_is_given_again.feature:144 — new or changed — CP-574 — failed

Scenario: features/ka_desk_says_when_a_running_now_reading_stops_being_given_or_is_given_again.feature:162 — new or changed — CP-579 — failed

Scenario: features/ka_desk_says_when_a_running_now_reading_stops_being_given_or_is_given_again.feature:180 — new or changed — CP-579 — failed

Scenario: features/ka_desk_says_when_a_running_now_reading_stops_being_given_or_is_given_again.feature:196 — new or changed — CP-580 — failed

Scenario: features/ka_desk_says_when_a_running_now_reading_stops_being_given_or_is_given_again.feature:213 — kept — CP-581 — passed

Scenario: features/ka_desk_says_when_a_running_now_reading_stops_being_given_or_is_given_again.feature:229 — kept — CP-581 — passed

Review notes: (1) Gap 10's header-mark scenario now requires the walks withdrawal line right after "Which walks are running can't be shown yet." rather than only allowing it, because CP-575 says the line is drawn; so both Gap 10 scenarios are changed scenarios that fail before the change, and each keeps every other assertion Gap 10 lists. (2) Kept scenarios were added for behaviour the change's scene and Running now code passes through and must keep: a standing mark drawn again on reopening or after a lost server moves no stone (CP-570), Pause keeps the stone still (CP-572), a leaving stone goes at once (CP-573), a reading not listed at opening draws no line when listed (CP-574), the journey reading coming and going draws no line in Running now and a standing mark survives the walks reading coming and going (CP-581). (3) No scenario for CP-571's later view 100 ms into a movement, CP-572's pause 120 ms into one, or CP-579's view 100 ms into a rise: the scripted server is polled, so the browser way in cannot place a view or a press at a set point inside 240 ms; CP-585's motion tests carry them. (4) No scenario for CP-570's walk-step negative: with no change in flight the scene draws no stone, so it could not fail; nor for the age-only redraw example, since drawing a standing mark again is shown on reopening and after a lost server, and an age moving on is shown on the withdrawal line (scenario at line 113, which also shows CP-576). (5) CP-578's rule that the words say the age is when ka-desk first showed the line has no measure from outside, so the scenarios check the other rules: the two readings' lines differ, a withdrawal and its return differ, no ruled-out word, no change key, step, run, walk or project name, the line ends with " · " and its age with no period, and a return line holds no "show", "shows" or "shown". (6) No scenario for CP-582 or CP-583 to CP-591: they are the core and page split, the Developer's tests, measurements and reviews, not behaviour reached through the browser; CP-590's behave run is the chain's close. (7) Stillness is measured as a share of the scene's size, and the kept reopening uses the keyboard alone, because the scene turns toward the pointer and that turn is not a stone's movement; a stone is found by its step's name, and a run name's stone as the second stone of that name, through the scene's data-scene-for contract only.
