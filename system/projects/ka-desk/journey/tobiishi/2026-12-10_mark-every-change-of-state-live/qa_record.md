# QA record — 2026-12-10_mark-every-change-of-state-live

Change: 2026-12-10_mark-every-change-of-state-live

Way in: browser

Base commit: 48b125042e4d48a5b5d21e6437067a3a486a0419

Red commit: f6e64653204eefc8334b79c148831d52ec5d716f

Scenario: features/ka_desk_keeps_an_open_project_live.feature:29 — kept — CP-514 — passed

Scenario: features/ka_desk_keeps_an_open_project_live.feature:30 — kept — CP-514 — passed

Scenario: features/ka_desk_keeps_the_rest_of_the_project_view_while_read_journey_comes_and_goes.feature:71 — kept — CP-509 — passed

Scenario: features/ka_desk_marks_a_step_leaving_running_now.feature:12 — new or changed — CP-504, CP-506, CP-508 — failed

Scenario: features/ka_desk_marks_each_change_of_state_where_it_happened.feature:20 — new or changed — CP-502, CP-503 — failed

Scenario: features/ka_desk_marks_each_change_of_state_where_it_happened.feature:41 — new or changed — CP-503, CP-508 — failed

Scenario: features/ka_desk_marks_each_change_of_state_where_it_happened.feature:64 — new or changed — CP-503 — failed

Scenario: features/ka_desk_marks_each_change_of_state_where_it_happened.feature:75 — new or changed — CP-503 — failed

Scenario: features/ka_desk_marks_each_change_of_state_where_it_happened.feature:93 — new or changed — CP-503, CP-504, CP-506 — failed

Scenario: features/ka_desk_marks_each_change_of_state_where_it_happened.feature:104 — new or changed — CP-503 — failed

Scenario: features/ka_desk_marks_each_change_of_state_where_it_happened.feature:114 — new or changed — CP-505 — failed

Scenario: features/ka_desk_marks_each_change_of_state_where_it_happened.feature:126 — kept — CP-502, CP-506 — passed

Scenario: features/ka_desk_marks_each_change_of_state_where_it_happened.feature:140 — new or changed — CP-511 — failed

Scenario: features/ka_desk_marks_each_change_of_state_where_it_happened.feature:155 — new or changed — CP-508 — failed

Scenario: features/ka_desk_marks_each_change_of_state_where_it_happened.feature:180 — new or changed — CP-508, CP-522 — failed

Scenario: features/ka_desk_marks_each_change_of_state_where_it_happened.feature:199 — new or changed — CP-509 — failed

Scenario: features/ka_desk_marks_each_change_of_state_where_it_happened.feature:222 — new or changed — CP-502, CP-509 — failed

Scenario: features/ka_desk_marks_each_change_of_state_where_it_happened.feature:242 — new or changed — CP-514 — failed

Scenario: features/ka_desk_marks_each_change_of_state_where_it_happened.feature:263 — kept — CP-514 — passed

Scenario: features/ka_desk_marks_each_change_of_state_where_it_happened.feature:297 — new or changed — CP-517 — failed

Scenario: features/ka_desk_marks_each_change_of_state_where_it_happened.feature:298 — new or changed — CP-517 — failed

Scenario: features/ka_desk_moves_a_change_mark_only_while_motion_runs.feature:20 — new or changed — CP-512 — failed

Scenario: features/ka_desk_moves_a_change_mark_only_while_motion_runs.feature:36 — new or changed — CP-513 — failed

Scenario: features/ka_desk_moves_a_change_mark_only_while_motion_runs.feature:51 — new or changed — CP-513 — failed

Scenario: features/ka_desk_moves_a_change_mark_only_while_motion_runs.feature:64 — new or changed — CP-507, CP-508 — failed

Scenario: features/ka_desk_sets_the_scene_moving.feature:120 — kept — CP-512 — passed

Scenario: features/ka_desk_sets_the_scene_moving.feature:137 — kept — CP-512, CP-514 — failed

Scenario: features/ka_desk_sets_the_scene_moving.feature:150 — kept — CP-512 — passed

Scenario: features/ka_desk_shows_nothing_of_a_journey_reading_the_server_stops_offering.feature:70 — kept — CP-511, CP-524 — passed

Scenario: features/ka_desk_shows_nothing_of_a_journey_reading_the_server_stops_offering.feature:83 — kept — CP-514 — passed

Review notes: (1) A mark is found by its shape alone, as Gap 11 pins it: a word, " · ", an age in CONTENT.md's words and no period after it, inside the line's own words, outside the lines nested under it and outside its controls (`features/change_marks.py`). The mark's word and the line of CP-504 stay the content seat's, so no step names them. For the Architect: the mark must be text inside the changed line's own list item, not in a nested list or a button, and its age must be text of its own, because the motion steps watch the element around the age. (2) Behaviour a rule implies and no example showed, added: under CP-503, the seed's own line and the unchanged "Route cut · ticked" carry no mark when one seed station is ticked; under CP-508, "Step: review" is gone once "Step: close" replaces it. (3) CP-507 and CP-508 are shown together in one slow scenario of about 70 seconds. The mark's age must reach "1 min ago" before the same project is opened again, because two marks both reading "just now" could not show that the kept mark is aged from when it first showed rather than drawn new. The same watch shows that an age change moves nothing. (4) CP-517's timing proof is Playwright's, in `web/tests/e2e`, and extending those tests stays the Developer's. The Behave outline shows the same behaviour through the browser way in, at 14 trail stations and at 79 with 28 unpicked seeds. (5) Kept behaviour added, both passing today: a reading of the walks that stops being offered marks nothing (CP-502, CP-506, the spec's example row), and focus on the "Copy path" of an open station that leaves goes to the line that takes its place (CP-514), where CP-504 now adds a line. Kept behaviour already held and named, not rewritten: the 2-second live change at 12 and 79 entries, a server lost and found again marking nothing, the newer view that runs no entrance, the change line's rise, the Gap 8 step that CP-511's words must keep passing, and focus after a withdrawal. (6) CP-505: the header scenario also checks that the window's title reads exactly "tracker18 — State cannot be shown yet", with no mark. (7) CP-512's rise is checked as the kept change-line scenario checks a rise: at least 2 CSS pixels and at rest within 0.4 seconds, against the design row's 8 pixels in 240 ms, leaving room for the browser's frames. (8) No scenario, with the reason: CP-510 is where the words come from, which the content step owns. CP-515's contrast is measured at layer 4 (`web/tests/ui/reflow-and-contrast.test.ts`), as CP-489 was, and its words-not-colour clause is shown by every mark check. CP-516, which side works out the marks, cannot be seen through the page. CP-518 to CP-523 and CP-525 name checks of other layers, reviews and the code-quality measurement. CP-524 is the close, which runs every scenario. (9) Not reached: CP-504's place in Walked so far is not shown, and CP-508's case of the project view coming back from another screen is not shown, because no committed step replaces an open project view with another screen and brings it back without quitting ka-desk. Both are in CP-518's list for the core's unit tests. (10) The new step code is split across `features/change_marks.py` and two step files, each under 400 lines, because the size guard counts this folder's Python as production code, as the last QA record reported. (11) This invocation found the existing red and record on the branch and keeps their scenarios and every committed step unchanged. Added the CP-504 removal case in Running now, which the earlier record left uncovered: two successive steps leave while the change and walk remain, each removal must end the part with exactly one unnamed marked line, and unchanged lines acquire no mark. This distinguishes a removal from an added or changed surviving line and shows CP-508 replacing the removal line, without choosing its content word. Product language resolution is Rust and TypeScript through the card, step 1; both packet routers were read. The Behave helper is Python, required by the skill, and its .py extension additionally led to the Python packet for the helper. (12) Sort: CP-502 new or changed for answer differences, kept for its first-answer and availability exclusions; CP-503 to CP-505 new or changed for marks and removal lines, with CP-505 window-title words kept; CP-506 kept truthful and unavailable readings applied to the new marks; CP-507 and CP-508 new or changed mark ages and lifetime, with existing age grammar kept; CP-509 new or changed hiding and restoring marks, with old readings kept; CP-510 kept content ownership and grammar; CP-511 changed return words, with the other three lines kept; CP-512 and CP-513 new or changed mark motion, with existing entrance and stopped-motion rules kept; CP-514 and CP-515 kept focus, text, announcements, meaning and contrast as applied to new marks; CP-516 kept ownership boundaries; CP-517 changed timing assertions to require the mark; CP-518 to CP-525 kept required checks, privacy, settings and review boundaries applied to the new fields. These follow the spec clauses that add a mark or extend existing rules, and its explicit keep and unchanged clauses. Untouched behaviours in Out of Scope receive no scenario. (13) The second removal checks only that the removed change step is gone, not that every step is gone: the scripted walk independently keeps a step named specs. The first draft failed before the change at the missing removal line, as intended. The corrected scenario also ran through the browser on the existing change branch: 1 scenario and 18 steps passed. The chain verdict is asked again after this correction, so the accepted red covers the final step definitions rather than the earlier draft. (14) Kept behaviour added by naming the existing entrance-interruption scenario at features/ka_desk_sets_the_scene_moving.feature:137 (CP-512 and CP-514): a key press finishes the entrance and still performs its action. The first draft verdict returned qa red: accepted, but its full report also named that unlisted scenario failed in the candidate run after it passed in the base run. Its steps remain unchanged; naming it as kept makes the final verdict check that outcome explicitly. Validation of the corrected new scenario was uv run --locked behave features/ka_desk_marks_a_step_leaving_running_now.feature: 1 scenario passed, 18 steps passed, exit 0. (15) Final verdict: main is red — features/ka_desk_sets_the_scene_moving.feature:137: failed. The final baseline report held 129 passed and 1 failed. Its failed step was "a part was still entering when Tab was pressed", with "ASSERT FAILED: Every part stood at rest, fully opaque, when Tab was pressed: no entrance was under way." The same existing scenario failed in the candidate report too. It is recorded as kept and failed, not reclassified as new; its committed steps remain unchanged, and main's red is handed to dependency-repair under the skill's main-is-red outcome. No further test run was made to turn this failure green.
