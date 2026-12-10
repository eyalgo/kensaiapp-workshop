# QA record — 2026-12-10_set-the-scene-moving-and-let-it-stop

Change: 2026-12-10_set-the-scene-moving-and-let-it-stop

Way in: browser

Base commit: e38729aa23627bb8759025560c6da092eaab2779

Red commit: 7e76817f0a6ac6eb29a7d9ecb5c012f5fd78c533

Scenario: features/ka_desk_draws_the_scene_behind_the_project_view.feature:34 — kept — CP-474 — passed

Scenario: features/ka_desk_draws_the_scene_behind_the_project_view.feature:103 — kept — CP-472 — passed

Scenario: features/ka_desk_draws_the_scene_behind_the_project_view.feature:191 — kept — CP-490 — passed

Scenario: features/ka_desk_lets_the_owner_pause_motion.feature:14 — new or changed — CP-482 — failed

Scenario: features/ka_desk_lets_the_owner_pause_motion.feature:43 — new or changed — CP-482 — failed

Scenario: features/ka_desk_lets_the_owner_pause_motion.feature:51 — new or changed — CP-482 — failed

Scenario: features/ka_desk_lets_the_owner_pause_motion.feature:61 — new or changed — CP-483, CP-487 — failed

Scenario: features/ka_desk_lets_the_owner_pause_motion.feature:102 — new or changed — CP-484 — failed

Scenario: features/ka_desk_lets_the_owner_pause_motion.feature:120 — new or changed — CP-485, CP-486 — failed

Scenario: features/ka_desk_lets_the_owner_pause_motion.feature:156 — new or changed — CP-482, CP-485, CP-486 — failed

Scenario: features/ka_desk_screens_work_for_every_owner.feature:67 — kept — CP-485 — passed

Scenario: features/ka_desk_sets_the_scene_moving.feature:20 — new or changed — CP-472, CP-476 — failed

Scenario: features/ka_desk_sets_the_scene_moving.feature:37 — new or changed — CP-473, CP-477 — failed

Scenario: features/ka_desk_sets_the_scene_moving.feature:62 — new or changed — CP-472, CP-475, CP-476 — failed

Scenario: features/ka_desk_sets_the_scene_moving.feature:80 — new or changed — CP-478 — failed

Scenario: features/ka_desk_sets_the_scene_moving.feature:101 — new or changed — CP-488 — failed

Scenario: features/ka_desk_sets_the_scene_moving.feature:120 — new or changed — CP-479, CP-480 — failed

Scenario: features/ka_desk_sets_the_scene_moving.feature:137 — new or changed — CP-480 — failed

Scenario: features/ka_desk_sets_the_scene_moving.feature:149 — new or changed — CP-481 — failed

Scenario: features/ka_desk_stands_the_project_view_in_its_turned_frame.feature:159 — kept — CP-478 — passed

Scenario: features/ka_desk_stands_the_project_view_in_its_turned_frame.feature:170 — kept — CP-485 — passed

Review notes: (1) The way in gains one fake, because no scenario can otherwise turn macOS's reduced-motion setting on or off: the test build is started with `KA_DESK_TEST_REDUCED_MOTION`, a file standing for the setting (on while its first line reads `on`), which ka-desk must follow while it runs, and the page's emulated prefers-reduced-motion always says the same (`features/ka_desk.py`, item 2 of its contract); "opened with reduced motion" now sets both, so the three kept reduced-motion scenarios mean the Mac's own setting — the design makes the test build honour the file (CP-499). (2) The scene contract gains clouds as `data-scene-object="cloud"`, and lanterns and the running ball as marks carrying `data-scene-mark` `lantern` or `ball` with the gate's or step's name in `data-scene-for`; the pause control is the header's button named "Pause motion" with `aria-pressed` (`features/motion_page.py`; the parts are read frame by frame as `features/motion_frames.py` says) — kept as marks so that CP-474's closed set needed only clouds added. (3) Gap 11 applied as the spec says: the closed-set step and the no-reading step admit clouds, and "Nothing moves on the project view, and nothing follows the pointer" now asserts only that no part moves with the pointer; I also renamed that scenario and the no-reading one, whose names the change makes false, and gave the former a 2-second wait before the pointer moves so that the entrance is not read as a part following the pointer. (4) A rule implies it and no scenario would have shown it: pause and reduced motion are judged at the resting geometry ka-desk draws with reduced motion on at launch, so "at rest" is measured, not assumed, and the words on the screen are compared across the press (CP-487). (5) No scenario for CP-489 (contrast against the lightest and darkest colour the scene reaches behind each line) or CP-500 (no flashes): from outside each needs pixel sampling over a cloud's whole 38–60 s travel and the turn's whole range, which is the design review's and layer 4's to show. (6) No scenario for CP-491, CP-492, CP-493, CP-494, CP-495, CP-497, CP-498, CP-501 or where CP-499 reads the setting: each names its own check in another layer, a review or the close; CP-496 is QC-35's Playwright run, and the control's toggling on the first-use screen is shown here with the font hosts open. (7) Not reached: the checking and looking-for-core screens, which show only while a check runs; and the pointer leaving the window is shown by moving it outside and sending the leave events the browser sends, so the design must turn the scene back on those. (8) For the Architect, kept scenarios that run with motion on: "While the server is lost, the scene keeps what it drew" compares each scene object's own box for 3 seconds, so a cloud's drift, the ball's hop and a lantern's swing must move something inside the element carrying `data-scene-object`, not that element; and the turned-frame geometry checks run soon after the project opens, so the entrance must not carry a part out of the window or out of its column. (9) Question for the Product Owner: CP-473's second example, stones drawn while Running now shows none of their steps as running, could not be built from the readings the scripted server gives, since the stones are the steps of a change in flight; which reading gives that case? (10) The size guard refused the first red commit, because it counts this folder's Python as production code under the 400-line budget, so the new steps are split across four step files with what they share in `features/motion_context.py`, the test build's making moved whole from `features/ka_desk.py` to `features/ka_desk_build.py`, and the step "no element has a CSS animation or a CSS transition" moved whole from `steps/scene_and_frame_steps.py` to `steps/pause_steps.py`; both moved pieces are unchanged, and the verdict was asked again on the split files and accepted them. (11) Whether Behave scenario code under `.behave/` should count as production code for that guard is reported, not changed: the Python packet's test-file rule names only `tests/` folders and `test_*.py`, so step definitions count, which may be intended or may be a gap.
