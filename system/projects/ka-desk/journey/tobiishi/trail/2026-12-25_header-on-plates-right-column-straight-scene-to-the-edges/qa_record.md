# QA record — 2026-12-25_header-on-plates-right-column-straight-scene-to-the-edges

Change: 2026-12-25_header-on-plates-right-column-straight-scene-to-the-edges

Way in: browser

Base commit: b4e217494cab43e20c8f540b27e86adf973f409d

Red commit: 605b26e69df6d2bd779b4ac839e4f5ad20ccd149

Scenario: features/ka_desk_stands_the_headers_words_and_controls_on_plates.feature:24 — new or changed — CP-632 — failed

Scenario: features/ka_desk_stands_the_headers_words_and_controls_on_plates.feature:35 — new or changed — CP-631 — failed

Scenario: features/ka_desk_stands_the_headers_words_and_controls_on_plates.feature:45 — new or changed — CP-631 — failed

Scenario: features/ka_desk_stands_the_headers_words_and_controls_on_plates.feature:55 — new or changed — CP-633 — failed

Scenario: features/ka_desk_stands_the_headers_words_and_controls_on_plates.feature:65 — new or changed — CP-635 — failed

Scenario: features/ka_desk_stands_the_headers_words_and_controls_on_plates.feature:73 — new or changed — CP-637 — failed

Scenario: features/ka_desk_stands_the_headers_words_and_controls_on_plates.feature:88 — new or changed — CP-650 — failed

Scenario: features/ka_desk_stands_the_headers_words_and_controls_on_plates.feature:105 — new or changed — CP-638 — failed

Scenario: features/ka_desk_stands_the_headers_words_and_controls_on_plates.feature:120 — new or changed — CP-639 — failed

Scenario: features/ka_desk_stands_the_headers_words_and_controls_on_plates.feature:132 — new or changed — CP-636 — failed

Scenario: features/ka_desk_stands_the_headers_words_and_controls_on_plates.feature:146 — new or changed — CP-640 — failed

Scenario: features/ka_desk_stands_the_headers_words_and_controls_on_plates.feature:160 — new or changed — CP-641 — failed

Scenario: features/ka_desk_stands_the_right_column_straight_and_turns_the_left_toward_the_centre.feature:27 — new or changed — CP-645 — failed

Scenario: features/ka_desk_keeps_the_turned_scene_over_every_edge_of_the_window.feature:22 — new or changed — CP-647 — failed

Scenario: features/ka_desk_keeps_the_turned_scene_over_every_edge_of_the_window.feature:39 — new or changed — CP-647 — failed

Scenario: features/ka_desk_keeps_the_headers_buttons_keyboard_order_and_reflow.feature:20 — kept — CP-634 — passed

Scenario: features/ka_desk_keeps_the_headers_buttons_keyboard_order_and_reflow.feature:32 — kept — CP-643 — passed

Scenario: features/ka_desk_keeps_the_headers_buttons_keyboard_order_and_reflow.feature:43 — kept — CP-644 — passed

Scenario: features/ka_desk_lets_the_owner_pause_motion.feature:14 — kept — CP-643 — passed

Scenario: features/ka_desk_lets_the_owner_pause_motion.feature:61 — kept — CP-648 — passed

Scenario: features/ka_desk_lets_the_owner_pause_motion.feature:120 — kept — CP-655 — passed

Scenario: features/ka_desk_lets_the_owner_pause_motion.feature:156 — kept — CP-642 — passed

Scenario: features/ka_desk_stands_the_project_view_in_its_turned_frame.feature:72 — kept — CP-643 — passed

Scenario: features/ka_desk_stands_the_project_view_in_its_turned_frame.feature:82 — kept — CP-646 — passed

Scenario: features/ka_desk_stands_the_project_view_in_its_turned_frame.feature:101 — kept — CP-646 — passed

Scenario: features/ka_desk_stands_the_project_view_in_its_turned_frame.feature:121 — kept — CP-646 — passed

Scenario: features/ka_desk_stands_the_project_view_in_its_turned_frame.feature:141 — kept — CP-648 — passed

Scenario: features/ka_desk_stands_the_project_view_in_its_turned_frame.feature:152 — kept — CP-650 — passed

Scenario: features/ka_desk_sets_the_scene_moving.feature:21 — kept — CP-649 — passed

Scenario: features/ka_desk_sets_the_scene_moving.feature:83 — kept — CP-648 — passed

Scenario: features/ka_desk_draws_the_sun_its_rays_and_its_ring.feature:21 — kept — CP-649 — passed

Scenario: features/ka_desk_draws_the_scene_behind_the_project_view.feature:20 — kept — CP-649 — passed

Scenario: features/ka_desk_marks_the_header_when_the_walks_reading_goes_or_comes_back.feature:137 — kept — CP-637 — passed

Scenario: features/ka_desk_marks_the_header_when_the_walks_reading_goes_or_comes_back.feature:171 — kept — CP-637 — passed

Scenario: features/ka_desk_marks_the_header_when_the_walks_reading_goes_or_comes_back.feature:186 — kept — CP-650 — passed

Scenario: features/ka_desk_keeps_the_headers_words_through_a_lost_server.feature:19 — kept — CP-655 — passed

Review notes: (1) Part names: the spec names the parts by the design language's labels ("Where it stands", "What comes next"); the product's headings, which this change keeps, read "Where the project stands" and "Seeds not yet picked", so the scenarios use the headings the screen shows. (2) Changed scenario moved: the base scenario "In a wide window, both columns turn toward the centre and the trail band does not turn" pinned the right column turned and would fail the close once the change is built; it is moved out of `ka_desk_stands_the_project_view_in_its_turned_frame.feature` into a feature of its own and changed to pin "Where the project stands" facing straight within 0.001 and keeping its outer margin (CP-645), keeping its left-column, trail-band and mirroring checks (CP-646), with a 960 by 900 check added from the spec's Examples; the old feature's description now says the right column does not turn. (3) Turn reading made design-neutral: `features/motion_page.py` read the scene's turn from the sky and the horizon alone, so a design that keeps them still and turns the ground plane, the way the approved reference does and CP-649 allows, would have failed the kept turn scenarios at the close; it now reads the turn added since rest from the sky, the horizon and the water, as whole transform chains, so a tilted plane reads the added turn and not its own tilt; the 24 scenarios of the three features that use it still pass on the base. (4) CP-635 reach: the core gives the header only "Walk running" and "State cannot be shown yet" today (the spec's Verified Claims), so the waiting chip and the ink chip's "Resting", "No journey yet" and "Not read yet" get no scenario, because nothing the browser way in can do makes the core give them. (5) CP-647 is read from screen pixels: the page's root and body grounds are painted magenta, everything that is not the scene or its ancestor is hidden, and the four edges are read from screenshots; rest is checked with the pointer at the window's centre, and each corner turn is first confirmed at 6 degrees or more on both axes; the check relies on the existing contract that everything the scene draws lies inside the element carrying `data-scene`; at the base the rest passes and the first corner turn shows the ground along the left and bottom edges, as the spec measured. (6) CP-641 is measured as the window renders it: the outline bar against every pixel within 8 CSS px around each plate with the header hidden, at rest and at the four corner turns, three samples each while the scene moves; the text bar from computed colours against each text's own plate; a plate's 1.5px outline is accepted between 1 and 2 CSS px because Chromium rounds borders to device pixels. (7) One rule per record line: CP-631 to CP-633 and CP-641 are also shown on the first-use scenario, CP-633 with CP-635 on the progress-chip scenario, CP-637 with CP-650 on the paused-mark scenario, and CP-636 with CP-640 on both wrap scenarios. (8) No scenario, outside the way in or not a product behaviour: CP-651 (no 3D engine, no webgl context), CP-652's ban on `innerHTML` and the like, CP-650's structural `animate(` and `console.` checks and CP-656's in-code tests are checks on the code, which the browser way in does not reach; CP-654 is the close itself; CP-653 stays held by the Scenario Outline in `ka_desk_needs_no_network_but_the_font_service.feature`, which is not listed here because an outline's rows carry no single location, and the header's plates on those screens are shown by the scenarios above. (9) Observed, not this change's: in the verdict's red run, which ran the whole scenario folder, the untouched scenario at `features/ka_desk_returns_to_the_last_project.feature:15` failed once; it passed in the same verdict's run of main's scenarios and passed twice more when run alone on the change's worktree, and it uses none of the steps this red adds or changes, so it is recorded here as a possible flaky scenario for the close to watch, not as a defect shown.
