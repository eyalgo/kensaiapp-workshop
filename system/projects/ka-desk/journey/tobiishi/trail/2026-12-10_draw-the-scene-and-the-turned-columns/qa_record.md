# QA record — 2026-12-10_draw-the-scene-and-the-turned-columns

Change: 2026-12-10_draw-the-scene-and-the-turned-columns

Way in: browser

Base commit: c50af402292eb7703c5bd0226338dae0224670a8

Red commit: 230f2380f67d4554bf8cd659b58104cf4002ae1d

Scenario: features/ka_desk_draws_the_scene_behind_the_project_view.feature:19 — new or changed — CP-441 — failed

Scenario: features/ka_desk_draws_the_scene_behind_the_project_view.feature:33 — new or changed — CP-443 — failed

Scenario: features/ka_desk_draws_the_scene_behind_the_project_view.feature:66 — new or changed — CP-444 — failed

Scenario: features/ka_desk_draws_the_scene_behind_the_project_view.feature:79 — new or changed — CP-445 — failed

Scenario: features/ka_desk_draws_the_scene_behind_the_project_view.feature:102 — new or changed — CP-446 — failed

Scenario: features/ka_desk_draws_the_scene_behind_the_project_view.feature:138 — new or changed — CP-448 — failed

Scenario: features/ka_desk_draws_the_scene_behind_the_project_view.feature:161 — new or changed — CP-448 — failed

Scenario: features/ka_desk_draws_the_scene_behind_the_project_view.feature:178 — new or changed — CP-449 — failed

Scenario: features/ka_desk_draws_the_scene_behind_the_project_view.feature:190 — new or changed — CP-450 — failed

Scenario: features/ka_desk_draws_the_scene_behind_the_project_view.feature:218 — kept — CP-441 — passed

Scenario: features/ka_desk_stands_the_project_view_in_its_turned_frame.feature:28 — new or changed — CP-454 — failed

Scenario: features/ka_desk_stands_the_project_view_in_its_turned_frame.feature:43 — new or changed — CP-455 — failed

Scenario: features/ka_desk_stands_the_project_view_in_its_turned_frame.feature:61 — kept — CP-456 — passed

Scenario: features/ka_desk_stands_the_project_view_in_its_turned_frame.feature:77 — new or changed — CP-457 — failed

Scenario: features/ka_desk_stands_the_project_view_in_its_turned_frame.feature:90 — kept — CP-460 — passed

Scenario: features/ka_desk_stands_the_project_view_in_its_turned_frame.feature:100 — kept — CP-458 — passed

Scenario: features/ka_desk_stands_the_project_view_in_its_turned_frame.feature:119 — kept — CP-458 — passed

Scenario: features/ka_desk_stands_the_project_view_in_its_turned_frame.feature:139 — kept — CP-458 — passed

Scenario: features/ka_desk_stands_the_project_view_in_its_turned_frame.feature:159 — kept — CP-463 — passed

Scenario: features/ka_desk_stands_the_project_view_in_its_turned_frame.feature:171 — kept — CP-463 — passed

Review notes: (1) The testability contract for the design. The scene is hidden from assistive technology and need show no words, so nothing a person reads tells its objects apart. The scenarios find them through three page attributes, stated at the head of features/steps/scene_and_frame_steps.py: the scene carries data-scene; each object carries data-scene-object with its kind (water, sky, horizon, path, stone, gate, post, or mark); and each stone, gate, post and mark carries data-scene-for with the server's name of the step or station. The design makes these testable, and may send the walk back once if it would rather name them otherwise. (2) "Near" and "far" are read as CP-443 sets them: by the bottom edge of each object's drawn box in a 1440 by 900 window. (3) "Turned" is read as the direction a part's face points once every transform the browser computes for it and for the elements around it is applied: more than about one degree left or right is turned, facing right for the left column and left for the right one. A face pointing away, or a negative scale, counts as mirrored. CP-455's "at its outer edge" is not measured; CP-454's placement covers where the columns stand. (4) CP-442's closed set is checked two ways: every object's kind is one of the eight, every mark marks a drawn stone or gate, and every drawn leaf element in the scene lies inside some object. A sun drawn with no kind therefore fails. A drawing made only with CSS pseudo-elements cannot be seen from outside, and no scenario claims to see it. (5) CP-442, CP-447, CP-449's words and CP-451's waiting colours are checked in CP-443's scenario, as the spec's first Example has it, not each alone. (6) CP-446's case is reached by withdrawing read_journey while the project is open, because the base opens no project without it. The same scenario carries CP-448's return of the objects. (7) CP-448 has two scenarios: the lost server, where the scene must hold for 3 seconds after the parts are marked old, and a change on disk, which must reach the scene within 2 seconds. (8) CP-450's "absent from the accessibility tree" is checked as the scene, or an element around it, being aria-hidden or inert. Its "a click on the scene changes nothing" is checked on a point of the water where no part, header or control is hit: the words, the address, the parts' places and the scene stay as they were. Focus is not compared, because a click on a blank point clears focus in every browser. (9) CP-457 was sorted as kept, but it fails on the code before the change: in the flat stack at 1440 by 900, "Where the project stands" ends at 900.5, half a pixel past the window. It is recorded as new or changed. Its red rests on that half pixel, and the frame's right column is what puts it inside. (10) Kept scenarios added for behaviour the frame touches: CP-456's reading and Tab order, CP-458 at 320 pixels, at 200% text wide and at 200% text narrow, CP-460 in a wide window (and CP-460 again inside each CP-458 scenario), CP-463 with reduced motion off and on, with the pointer moved across the window, and CP-441's first-use and project-list bodies drawing no scene. 200% text is set as the product's own tests set it, by the root font size. (11) Every frame scenario first waits for all three readings to land (the state file's path, the open station, the trail's count of 79). Without that wait, the order and motion scenarios failed on the code before the change because the running part grew after they had measured. (12) Kept and already held, so no second scenario: CP-449's page-level "adds no element", as "A station's name is drawn as text, and adds no element to the page" in features/ka_desk_shows_an_open_projects_journey.feature; CP-461's words and controls, by the earlier units' scenarios that pin each part's lines, "Copy path", the header and the title; CP-464, as "A change to the journey shows within 2 seconds, with no reload and no focus moved" and "A lost server leaves every part marked old, the window usable, and the reading comes back on its own" in features/ka_desk_keeps_an_open_project_live.feature; CP-465's guardrail, by "the screen offers no move control and no answer field" and the byte-for-byte folder checks; CP-470, by features/ka_desk_needs_no_network_but_the_font_service.feature. (13) Untouched, with no scenario: CP-452, CP-453, CP-462 and CP-466 to CP-469 and CP-471 are checks the records place in the architecture test, the design review, the change text and the Playwright check, not behaviour seen through the browser. CP-441's "the project list's layer covers the scene" is left to CP-460's checks once the list is open. (14) Question for the Product Owner: CP-459 asks for 4.5 to 1 against the lightest and the darkest colour the scene draws behind a text. That colour range cannot be read from the page without fixing how the scene is painted (gradient, image or element colours). So no scenario shows it, and it falls to the design's own measured test. Should it stay there, or should the spec name a measure the browser can read? (15) CP-451's word beside a colour that marks a state is not shown, because which object is coloured for a state is the design's call, and the spec lets a design mark no state by colour. (16) Re-run on the developer's accepted ask, read beside the spec: the scenario "The scene is hidden from assistive technology, takes no focus, and lets every click through to the parts" took its picture of the screen before the change's reading had landed, so "Running now" still read "Reading the journey" and changed half a second later, after the click. Before its checks and its click it now waits until the scene draws both stones, "plan" then "review", the project view shows "2026-12-09_first", and no part still says "Reading the journey" (a new step, waiting for every first reading to land). CP-450's meaning is unchanged: the click still must change nothing. The ask asked for no rule to change, so no question for the Product Owner. On the change's code as the developer left it, in a throwaway copy, the scenario passed in each of three runs.
