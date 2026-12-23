# QA record — 2026-12-23_draw-the-approved-scene

Change: 2026-12-23_draw-the-approved-scene

Way in: browser

Base commit: a4b1756d46caf1b32a3bbf86e34f4f3a9ed5e316

Red commit: 432c009b35a42de135fee9c24010ad893b7ccdf9

Scenario: features/ka_desk_draws_the_approved_gate_post_and_stones.feature:18 — new or changed — CP-548 — failed

Scenario: features/ka_desk_draws_the_approved_gate_post_and_stones.feature:34 — new or changed — CP-549 — failed

Scenario: features/ka_desk_draws_the_approved_gate_post_and_stones.feature:48 — new or changed — CP-550 — failed

Scenario: features/ka_desk_draws_the_approved_gate_post_and_stones.feature:59 — new or changed — CP-551 — failed

Scenario: features/ka_desk_draws_the_approved_gate_post_and_stones.feature:78 — new or changed — CP-552 — failed

Scenario: features/ka_desk_draws_the_approved_gate_post_and_stones.feature:91 — new or changed — CP-552 — failed

Scenario: features/ka_desk_draws_the_approved_gate_post_and_stones.feature:101 — new or changed — CP-553 — failed

Scenario: features/ka_desk_draws_the_approved_gate_post_and_stones.feature:116 — new or changed — CP-569 — failed

Scenario: features/ka_desk_draws_the_approved_gate_post_and_stones.feature:132 — new or changed — CP-566 — failed

Scenario: features/ka_desk_draws_the_scene_behind_the_project_view.feature:34 — new or changed — CP-561 — failed

Scenario: features/ka_desk_draws_the_scene_behind_the_project_view.feature:69 — new or changed — CP-545 — failed

Scenario: features/ka_desk_draws_the_scene_behind_the_project_view.feature:105 — new or changed — CP-540 — failed

Scenario: features/ka_desk_draws_the_scene_behind_the_project_view.feature:141 — kept — CP-561 — passed

Scenario: features/ka_desk_draws_the_scene_behind_the_project_view.feature:164 — new or changed — CP-567 — failed

Scenario: features/ka_desk_draws_the_scene_behind_the_project_view.feature:182 — new or changed — CP-564 — failed

Scenario: features/ka_desk_draws_the_scene_behind_the_project_view.feature:195 — kept — CP-560 — passed

Scenario: features/ka_desk_draws_the_sun_its_rays_and_its_ring.feature:21 — new or changed — CP-541 — failed

Scenario: features/ka_desk_draws_the_sun_its_rays_and_its_ring.feature:32 — new or changed — CP-542 — failed

Scenario: features/ka_desk_draws_the_sun_its_rays_and_its_ring.feature:42 — new or changed — CP-543 — failed

Scenario: features/ka_desk_draws_the_sun_its_rays_and_its_ring.feature:60 — new or changed — CP-559 — failed

Scenario: features/ka_desk_draws_the_water_at_the_approved_weight.feature:18 — new or changed — CP-546 — failed

Scenario: features/ka_desk_draws_the_water_at_the_approved_weight.feature:28 — new or changed — CP-547 — failed

Scenario: features/ka_desk_keeps_each_scene_object_in_its_place.feature:18 — new or changed — CP-554 — failed

Scenario: features/ka_desk_keeps_each_scene_object_in_its_place.feature:44 — new or changed — CP-554 — failed

Scenario: features/ka_desk_keeps_each_scene_object_in_its_place.feature:64 — kept — CP-555 — passed

Scenario: features/ka_desk_keeps_each_scene_object_in_its_place.feature:75 — new or changed — CP-556 — failed

Scenario: features/ka_desk_keeps_each_scene_object_in_its_place.feature:85 — kept — CP-557 — passed

Scenario: features/ka_desk_keeps_independent_mark_ages_while_reading.feature:6 — kept — CP-562 — passed

Scenario: features/ka_desk_sets_the_scene_moving.feature:21 — new or changed — CP-558 — failed

Scenario: features/ka_desk_sets_the_scene_moving.feature:65 — new or changed — CP-544 — failed

Scenario: features/ka_desk_sets_the_scene_moving.feature:104 — kept — CP-563 — passed

Review notes: (1) The browser contract gains the object kinds sun, rays, ring and plate and a water plane tilted 64 degrees (features/approved_scene.py), because the scene shows no words to find these by; the design makes them testable. (2) Pixel checks hide the parts and the header for one look, hit checks make the scene hit-testable for one look, and plane checks draw the plane untilted for one look; each puts the page back and changes no word, box or reading. (3) CP-549 is shown by its 3px ink outline, because the ball is already blue with a 2px ink outline before the change and a colour-only scenario would pass there. (4) CP-555 and CP-557 already hold before the change, so their scenarios are kept ones that guard the new placement. (5) CP-547's scenario fails before the change because the road, which is ground other than water, reaches the window's bottom edge; the feedback's strip of sky under the scrolled view did not reproduce at 1440 by 900 or 1280 by 800. (6) CP-546's travel is read from the browser's own report of the water lines' animation (9 seconds, linear, without end, 46px), because drawing the plane untilted to measure it would stop a travel drawn as a transform; the line weight and spacing are measured in pixels on the untilted plane at half strength, within 1px and 2px. (7) CP-552 is checked at nine pointer places (the middle, each edge and each corner), not at every turn the pointer can cause. (8) CP-553's 10% reads the cap's side as the mean of its outlined width and height (the reference's 25 by 28, so 26.5px) and "square" as a width-to-height ratio of 0.8 to 1.25, because the reference's cap is not square; the sizes are layout sizes, before the perspective. (9) CP-556's 3% is read as fractions of each plane's own width and depth, the reference's plane being 1400 by 1600, after the shared shift that makes the largest offset smallest. (10) CP-558's rates are checked within 15% over a 6.5 second watch, and the swell must span at least 0.028 of its 0.035. (11) CP-569 is checked at rest, not at every moment of motion or with a water stroke passing: the ball against the running stone's fill, the running fill against ink, and the stone's unbroken ink outline. (12) CP-548's dark unreached stone gets no scenario: the core marks every stone it gives running (the spec's Verified Claims), so the browser way in reaches no unreached stone. (13) The kept scenario of CP-561 no longer compares the sun, the rays and the ring while the server is lost, because their own motion moves them by design; the cloud and path steps the change retires are removed. (14) CP-563's motion and architecture test runs, CP-565 and CP-568 state commands the Developer and the close run, not behaviour the browser way in shows, so they get no scenario; CP-563's "effects neither delay actions nor hide focus" is kept by the scenario at ka_desk_sets_the_scene_moving.feature:104. (15) The scenario at ka_desk_marks_each_change_of_state_where_it_happened.feature:199, which this change does not touch, failed once in a red run and passed when run alone and in the next red run; it waits a minute on a mark's age across a lost and restarted server, so a slow machine may fail it.
