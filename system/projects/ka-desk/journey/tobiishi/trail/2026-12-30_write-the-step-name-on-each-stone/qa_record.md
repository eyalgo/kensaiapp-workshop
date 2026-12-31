# QA record — 2026-12-30_write-the-step-name-on-each-stone

Change: 2026-12-30_write-the-step-name-on-each-stone

Way in: browser

Base commit: 8d5fa80b701782b48c2d0f317176dc0ed3f5ad1f

Red commit: 4beead0d9163997837da013578227588d8ad29a2

Scenario: features/ka_desk_draws_the_approved_gate_post_and_stones.feature:19 — kept — CP-712 — passed

Scenario: features/ka_desk_draws_the_approved_gate_post_and_stones.feature:117 — kept — CP-712 — passed

Scenario: features/ka_desk_draws_the_scene_behind_the_project_view.feature:34 — new or changed — CP-703 — failed

Scenario: features/ka_desk_draws_the_scene_behind_the_project_view.feature:195 — kept — CP-712 — passed

Scenario: features/ka_desk_keeps_each_scene_object_in_its_place.feature:75 — kept — CP-712 — passed

Scenario: features/ka_desk_keeps_each_scene_object_in_its_place.feature:85 — kept — CP-710 — passed

Scenario: features/ka_desk_keeps_finished_steps_as_blue_stones.feature:19 — kept — CP-712 — passed

Scenario: features/ka_desk_keeps_finished_steps_as_blue_stones.feature:86 — kept — CP-712 — passed

Scenario: features/ka_desk_keeps_finished_steps_as_blue_stones.feature:123 — kept — CP-712 — passed

Scenario: features/ka_desk_keeps_finished_steps_as_blue_stones.feature:156 — kept — CP-712 — passed

Scenario: features/ka_desk_keeps_finished_steps_as_blue_stones.feature:185 — kept — CP-712 — passed

Scenario: features/ka_desk_writes_each_steps_name_on_its_stone.feature:22 — new or changed — CP-700 — failed

Scenario: features/ka_desk_writes_each_steps_name_on_its_stone.feature:54 — new or changed — CP-701 — failed

Scenario: features/ka_desk_writes_each_steps_name_on_its_stone.feature:80 — new or changed — CP-711 — failed

Scenario: features/ka_desk_writes_each_steps_name_on_its_stone.feature:97 — new or changed — CP-704 — failed

Scenario: features/ka_desk_writes_each_steps_name_on_its_stone.feature:123 — new or changed — CP-705 — failed

Scenario: features/ka_desk_writes_each_steps_name_on_its_stone.feature:158 — new or changed — CP-706 — failed

Scenario: features/ka_desk_writes_each_steps_name_on_its_stone.feature:168 — new or changed — CP-712 — failed

Scenario: features/ka_desk_writes_each_steps_name_on_its_stone.feature:184 — new or changed — CP-712 — failed

Scenario: features/ka_desk_writes_each_steps_name_on_its_stone.feature:260 — new or changed — CP-709 — failed

Scenario: features/ka_desk_writes_each_steps_name_on_its_stone.feature:261 — new or changed — CP-709 — failed

Scenario: features/ka_desk_writes_each_steps_name_on_its_stone.feature:314 — new or changed — CP-709 — failed

Scenario: features/ka_desk_writes_each_steps_name_on_its_stone.feature:315 — new or changed — CP-709 — failed

Scenario: features/ka_desk_keeps_each_scene_object_in_its_place.feature:75 — removed — the scenario "Thirteen stones, the gate and four posts follow the reference's winding line on the water plane", and with it the step definition "the first {stones:d} stones, the gate and the first {posts:d} posts stand on the water plane within 3% of its width and depth of the reference's places, after one shift shared by all" in features/steps/approved_scene_place_steps.py, which no remaining scenario calls — "The stones grow and stand in rows of about three so that nothing hides a name."

Scenario: features/ka_desk_keeps_each_scene_object_in_its_place.feature — words alone — the feature's title and description no longer say that the stones lie along the reference's winding line — "The stones grow and stand in rows of about three so that nothing hides a name."

Scenario: features/ka_desk_draws_the_approved_gate_post_and_stones.feature — words alone — the feature's description no longer calls the gate's plate the scene's only words — "The words are on the stone they belong to."

Review notes: (1) This run answers the developer's accepted ask, read beside the spec. The ask named three scenarios; the whole scenario set run on the finished code showed nine failing, all now answered: the scene-behind scenario at line 34, whose step "every word the scene shows is shown by a part of the project view" also failed (the stones say "Plan", the panel "Step: plan"; the ask missed it) and whose two word checks are rewritten to CP-703 and CP-711's terms; the winding-line scenario, removed; and seven kept scenarios of a stone's colour and ink ring, whose pixel looks read the new words in a stone's middle as the stone. The shared pixel look in features/approved_scene_page.py now hides a stone's words with its marks, as it hides its ball. That changes no step and no step definition, and those seven pass on the code before the change and on the finished code, so they are recorded as kept, CP-712 ("A blue stone still means done, and a light stone with its ball still means running."). (2) The winding-line scenario also held the gate and four posts to the reference's places, which this change keeps; a kept scenario with 17 stones holds that half. The stones' new rows are not pinned, because the request leaves their sizes, places and stance to the design; CP-707 to CP-709, which the rows exist for, are shown instead, with each stone farther than the one before and nearer than the gate. (3) CP-708: no scenario can make the product sink its words through the way in. So the paint check was run on the finished build with every stone's words stood upright about their centre. It failed on every stone, with 44 to 166 of their pixels unpainted, and it also failed on faint words (contrast) and on 6px words (size). It passes on the words as built. (4) Readings the spec leaves open, taken without changing what it means: "every part of them is inside their stone" is read on the screen, as every letter's box inside the stone's box as drawn; "letters measured on the screen" is the computed text size times the words' drawn scale, the smaller of across and down; "nothing hides any part of them" is read pixel by pixel, as every pixel the letters cover changing when the words are drawn; the hop is looked at at 6 moments, at rest and with the pointer at each corner. (5) Question for the Product Owner: CP-710 names "both wide windows", and the existing kept scenario that shows the two nearest stones clear checks 1440 by 900 and 1280 by 800, not 960 by 900. It is left as it stands. (6) CP-713 and CP-714 change docs/DESIGN.md and docs/CONTENT.md, which the browser way in does not reach, so they have no scenario. (7) Locked Answer Gap 1's two-hyphen case, two spaces, is not shown: the words are read with their spaces collapsed, as a browser shows them. Its other cases, "Spec ReVIEW" and "X_y", are shown, and so are an audit run of only hyphens, which reads "Audit" (CP-701, Gaps 2 and 3), and Gap 3's "Audit Development". (8) CP-712's other kept parts already have scenarios that pass on the finished code (places kept when one appears, the scene hidden from assistive technology, no move asked, only the steps given drawn), and only the one this change's code passes through most is named. (9) In the verdict's second run on the code before the change, features/ka_desk_starts_keyboard_reading_on_the_leading_line.feature:27, outside this change's scenarios, failed once. It passed in the whole scenario set run on the finished code, so it reads as sensitive to timing, and it is named here for whoever meets it next.
