# QA record — 2026-12-25_both-panel-columns-stand-straight

Change: 2026-12-25_both-panel-columns-stand-straight

Way in: browser

Base commit: 0efbfac2d233f135901ba08e65df1a1126b1918a

Red commit: 19d270f6f5b9e4d5eba5cf144975af63ce488010

Scenario: features/ka_desk_stands_both_panel_columns_straight.feature:30 — new or changed — CP-657 — failed

Scenario: features/ka_desk_stands_both_panel_columns_straight.feature:60 — kept — CP-658 — passed

Scenario: features/ka_desk_stands_the_project_view_in_its_frame.feature:29 — kept — CP-659 — passed

Scenario: features/ka_desk_stands_the_project_view_in_its_frame.feature:97 — kept — CP-660 — passed

Scenario: features/ka_desk_stands_the_project_view_in_its_frame.feature:114 — kept — CP-660 — passed

Scenario: features/ka_desk_stands_the_project_view_in_its_frame.feature:133 — kept — CP-660 — passed

Scenario: features/ka_desk_stands_the_project_view_in_its_frame.feature:153 — kept — CP-660 — passed

Review notes: (1) CP-657 and CP-658 split: the old scenario showed the left column's turn, the right part, the margins, the trail band and unmirrored text together; the left column's straight face is now a new-or-changed scenario of its own at 1440 by 900 and 960 by 900, and the rest is a kept scenario that passes before the change, so a failure of the new behaviour no longer hides whether the kept behaviour still holds. (2) Kept scenarios were tightened to the spec's bound: the old wide-window check measured the right part at "no more than 0.001" sideways only and the trail band at about one degree; both now lean sideways and up or down by less than 0.001, and every part leans up or down by less than 0.001 (CP-658, Locked Answer Gap 1). (3) CP-659 widened in the existing two-column scenario: it held the places at 1440 by 900 only and checked neither the level left edges nor the gap; it now checks, at 1440 by 900 and 960 by 900, the left edges level within 0.5 CSS pixel, the matching margins within 1 CSS pixel and the gap wider than the margin, because the change moves the left parts' drawn boxes, which every one of those measures reads. (4) CP-660 gets a kept scenario at 959 by 900, the width the spec names and no scenario held, because the change's rule sits exactly at the 960-pixel boundary; the three existing one-column scenarios now bound each part at less than 0.001 both ways in place of about one degree. (5) Kept behaviours already held, with no second scenario: CP-661 in "The parts are read and tabbed in the order they always were"; CP-662 in "The scene turns toward the pointer, never past 7 degrees, and back when the pointer leaves, while the parts and the header stay where they are" and in the pause scenario of the pause-motion feature, with "No part of the project view follows the pointer" and its reduced-motion twin; CP-669 in the two plate-clear scenarios of the gate-post feature; CP-670 in the focus scenarios of the frame feature. (6) CP-670 gap, not closed here: the Behave focus step checks the focused control's own box inside the window, not the 5 CSS pixels of its ring; the frame test checks the ring, and widening the shared step would also bind the scene-motion scenario that calls it, which this change does not touch. (7) CP-663, CP-664, CP-665, CP-666, CP-668 and CP-671 state the product's own tests, a source comment, the close and the developer's commits, none of them behaviour a person or program sees through the browser, so no scenario shows them. (8) CP-667 is met by this step: the two feature files are renamed to ka_desk_stands_both_panel_columns_straight.feature and ka_desk_stands_the_project_view_in_its_frame.feature, their titles, descriptions and the two step files' opening docstrings no longer call a panel column turned, and the step "these parts are turned about a vertical axis to face {side}, toward the window's centre", with its one-caller companion '"{name}" is not turned' and the about-one-degree "no part is drawn with a 3D turn", is removed in favour of steps that bound a part's lean at 0.001. (9) The panel-column steps live in steps/panel_column_steps.py, renamed from right_column_steps.py, because the commit size guard refused growing the shared frame step file, which is over its budget; the shared file now ends shorter than at the base. The verdict was asked again on that layout and accepted it. (10) Not this change's: in the second verdict run, the scenario at features/ka_desk_lets_the_owner_pause_motion.feature:61 failed once on the folder pass; it passed in the first run and in three single runs at the red commit, and none of its steps is one this change touched, so it reads as timing under load rather than a defect, but the close runs it again.
