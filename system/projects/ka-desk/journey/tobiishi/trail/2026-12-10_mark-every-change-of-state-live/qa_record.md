# QA record — 2026-12-10_mark-every-change-of-state-live

**Inputs read:** Change spec no Status line · Change request no Status line · main NFDR Settled (13), section 9 · change FDR Settled (14), live, motion and keyboard rules · existing scenarios and step definitions no Status line · prior QA record no Status line · QA ask record no Status line, open null · QA loaders, red-behaviour and its two prompts, record template and governing doctrine no Status line · project card no Status line · Rust and TypeScript packet routers no Status line

Change: 2026-12-10_mark-every-change-of-state-live

Way in: browser

Base commit: 48b125042e4d48a5b5d21e6437067a3a486a0419

Red commit: 8a130643ccbb3291f8f62ca9c477d82794f10d2a

Scenario: features/ka_desk_keeps_a_header_mark_while_its_reading_is_withdrawn.feature:13 — new or changed — CP-505, CP-506, CP-508 — failed

Scenario: features/ka_desk_keeps_an_open_project_live.feature:29 — kept — CP-514 — passed

Scenario: features/ka_desk_keeps_an_open_project_live.feature:30 — kept — CP-514 — passed

Scenario: features/ka_desk_keeps_marks_when_another_reading_changes.feature:12 — new or changed — CP-504, CP-508 — failed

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

Scenario: features/ka_desk_sets_the_scene_moving.feature:137 — kept — CP-512, CP-514 — passed

Scenario: features/ka_desk_sets_the_scene_moving.feature:150 — kept — CP-512 — passed

Scenario: features/ka_desk_shows_nothing_of_a_journey_reading_the_server_stops_offering.feature:70 — kept — CP-511, CP-524 — passed

Scenario: features/ka_desk_shows_nothing_of_a_journey_reading_the_server_stops_offering.feature:83 — kept — CP-514 — passed

Review notes: (1) A mark is found by its shape alone, as Gap 11 pins it: a word, " · ", an age in CONTENT.md's words and no period after it, inside the line's own words, outside the lines nested under it and outside its controls (`features/change_marks.py`). The mark's word and the line of CP-504 stay the content seat's, so no step names them. For the Architect: the mark must be text inside the changed line's own list item, not in a nested list or a button, and its age must be text of its own, because the motion steps watch the element around the age. (2) Behaviour a rule implies and no example showed, added: under CP-503, the seed's own line and the unchanged "Route cut · ticked" carry no mark when one seed station is ticked; under CP-508, "Step: review" is gone once "Step: close" replaces it. (3) CP-507 and CP-508 are shown together in one slow scenario of about 70 seconds. The mark's age must reach "1 min ago" before the same project is opened again, because two marks both reading "just now" could not show that the kept mark is aged from when it first showed rather than drawn new. The same watch shows that an age change moves nothing. (4) CP-517's timing proof is Playwright's, in `web/tests/e2e`, and extending those tests stays the Developer's. The Behave outline shows the same behaviour through the browser way in, at 14 trail stations and at 79 with 28 unpicked seeds. (5) Kept behaviour added, both passing today: a reading of the walks that stops being offered marks nothing (CP-502, CP-506, the spec's example row), and focus on the "Copy path" of an open station that leaves goes to the line that takes its place (CP-514), where CP-504 now adds a line. Kept behaviour already held and named, not rewritten: the 2-second live change at 12 and 79 entries, a server lost and found again marking nothing, the newer view that runs no entrance, the change line's rise, the Gap 8 step that CP-511's words must keep passing, and focus after a withdrawal. (6) CP-505: the header scenario also checks that the window's title reads exactly "tracker18 — State cannot be shown yet", with no mark. (7) CP-512's rise is checked as the kept change-line scenario checks a rise: at least 2 CSS pixels and at rest within 0.4 seconds, against the design row's 8 pixels in 240 ms, leaving room for the browser's frames. (8) No scenario, with the reason: CP-510 is where the words come from, which the content step owns. CP-515's contrast is measured at layer 4 (`web/tests/ui/reflow-and-contrast.test.ts`), as CP-489 was, and its words-not-colour clause is shown by every mark check. CP-516, which side works out the marks, cannot be seen through the page. CP-518 to CP-523 and CP-525 name checks of other layers, reviews and the code-quality measurement. CP-524 is the close, which runs every scenario. (9) Not reached: CP-504's place in Walked so far is not shown, and CP-508's case of the project view coming back from another screen is not shown, because no committed step replaces an open project view with another screen and brings it back without quitting ka-desk. Both are in CP-518's list for the core's unit tests. (10) The new step code is split across `features/change_marks.py` and two step files, each under 400 lines, because the size guard counts this folder's Python as production code, as the last QA record reported. (11) The prior QA invocation found the existing red and record on the branch and keeps their scenarios and every committed step unchanged. Added the CP-504 removal case in Running now, which the earlier record left uncovered: two successive steps leave while the change and walk remain, each removal must end the part with exactly one unnamed marked line, and unchanged lines acquire no mark. This distinguishes a removal from an added or changed surviving line and shows CP-508 replacing the removal line, without choosing its content word. Product language resolution is Rust and TypeScript through the card, step 1; both packet routers were read. The Behave helper is Python, required by the skill, and its .py extension additionally led to the Python packet for the helper. (12) Sort: CP-502 new or changed for answer differences, kept for its first-answer and availability exclusions; CP-503 to CP-505 new or changed for marks and removal lines, with CP-505 window-title words kept; CP-506 kept truthful and unavailable readings applied to the new marks; CP-507 and CP-508 new or changed mark ages and lifetime, with existing age grammar kept; CP-509 new or changed hiding and restoring marks, with old readings kept; CP-510 kept content ownership and grammar; CP-511 changed return words, with the other three lines kept; CP-512 and CP-513 new or changed mark motion, with existing entrance and stopped-motion rules kept; CP-514 and CP-515 kept focus, text, announcements, meaning and contrast as applied to new marks; CP-516 kept ownership boundaries; CP-517 changed timing assertions to require the mark; CP-518 to CP-525 kept required checks, privacy, settings and review boundaries applied to the new fields. These follow the spec clauses that add a mark or extend existing rules, and its explicit keep and unchanged clauses. Untouched behaviours in Out of Scope receive no scenario. (13) The second removal checks only that the removed change step is gone, not that every step is gone: the scripted walk independently keeps a step named specs. The first draft failed before the change at the missing removal line, as intended. The corrected scenario also ran through the browser on the existing change branch: 1 scenario and 18 steps passed. The chain verdict is asked again after this correction, so the accepted red covers the final step definitions rather than the earlier draft. (14) Kept behaviour added by naming the existing entrance-interruption scenario at features/ka_desk_sets_the_scene_moving.feature:137 (CP-512 and CP-514): a key press finishes the entrance and still performs its action. The first draft verdict returned qa red: accepted, but its full report also named that unlisted scenario failed in the candidate run after it passed in the base run. Its steps remain unchanged; naming it as kept makes the final verdict check that outcome explicitly. Validation of the corrected new scenario was uv run --locked behave features/ka_desk_marks_a_step_leaving_running_now.feature: 1 scenario passed, 18 steps passed, exit 0. (15) Prior verdict: main is red — features/ka_desk_sets_the_scene_moving.feature:137: failed. The final baseline report held 129 passed and 1 failed. Its failed step was "a part was still entering when Tab was pressed", with "ASSERT FAILED: Every part stood at rest, fully opaque, when Tab was pressed: no entrance was under way." The same existing scenario failed in the candidate report too. It is recorded as kept and failed, not reclassified as new; its committed steps remain unchanged, and main's red is handed to dependency-repair under the skill's main-is-red outcome. No further test run was made to turn this failure green. (16) Narrow entrance-test repair: the recorder must hold a complete project frame before real Tab, and an empty pre-Tab recording has a separate assertion (`products/ka-desk/.behave/features/steps/entrance_steps.py:65-83,197-225`). Preserve the existing scenario and all three behavioural checks. The validation commands and their actual outputs are below. CP-524's normal unchanged-step boundary is set aside only for this owner-authorized repair; the spec itself is unchanged. Product languages resolve through the card (step 1: Rust and TypeScript); the edited Behave helper resolves through its .py extension (step 3: Python); their packet routers were read. (17) CP-508 says "Nothing else ends a mark" and keeps the unnamed removal line in the same cases. The added scenario therefore checks two independent lifetimes together: a removal line survives a newer journey answer, and a station mark survives a newer change-step answer; opening the same project again keeps both. This covers unrelated updates rather than duplicating the existing replacement and age scenarios. All existing feature text and step definitions are unchanged. Rust and TypeScript resolve from the project card Languages line (step 1); their packet routers were read. The new feature reuses committed Python steps and adds no Python code. A single branch validation, uv run --locked behave features/ka_desk_keeps_marks_when_another_reading_changes.feature --format plain, exited 1 before opening the app: 5 steps passed, 1 failed, 18 skipped; the test bridge reported "Operation not permitted (os error 1)". That command was not retried. The required chain verdict is requested with command approval so the throwaway test builds can open their loopback bridges. (18) Added the case of an existing header mark hidden while read_walk_states is withdrawn and restored with the same answer, from CP-505, CP-506 and CP-508 together (change_spec.md:L99-L127). The existing withdrawal scenario starts with no mark, so cannot detect losing one already standing (products/ka-desk/.behave/features/ka_desk_marks_each_change_of_state_where_it_happened.feature:L126-L138). The new scenario waits for the unavailable-walks sentence before checking that marks are hidden, because the header's words alone are unchanged across withdrawal and its existing check only waits for those words (products/ka-desk/.behave/features/steps/project_steps.py:L877-L879; products/ka-desk/.behave/features/ka_desk_keeps_a_header_mark_while_its_reading_is_withdrawn.feature:L23-L28). The new feature reuses committed steps and changes no existing scenario or step (8a130643ccbb3291f8f62ca9c477d82794f10d2a: one new feature, 28 insertions). Product languages resolve to Rust and TypeScript from the project card's Languages line, step 1 (system/projects/ka-desk/project.md:L14). Feature location follows the Behave starter README, What you add, and the instance structure section 3, product code and tests.

## Repair validation

The commands below ran from `products/ka-desk/.behave/`, except the chain and static checks. Scratch output paths are written as `<scratch>`; cache environment prefixes are omitted. These are one planned validation set, with no failed run retried for a pass.

1. Controlled recorder schedule: a temporary test hook deferred the first six callbacks holding all five project parts, without changing the product. `QA_SCHEDULE_PROBE=1 uv run --locked behave features/ka_desk_sets_the_scene_moving.feature:137 --no-capture --no-capture-stderr --format plain --outfile <scratch>/original-schedule.txt` on the original step exited 1: `11 steps passed, 1 failed`; probe output was `frames_before_tab: 0`, Tab at `1009.1000000238419` ms, first complete frame at `1104.1000000238419` ms. The failure said `Every part stood at rest, fully opaque, when Tab was pressed: no entrance was under way.`
2. The same schedule on the repaired step, with output `<scratch>/repaired-schedule.txt`, exited 0: `1 scenario passed`, `14 steps passed`; `frames_before_tab: 1`, first complete frame at `1087.8999999761581` ms, Tab at `1089.8999999761581` ms, `focus_moved_to_next: true`. This establishes a recorded frame before Tab under the controlled late-recorder schedule, while the unchanged pre-Tab motion check still passes.
3. Cancellation mutation: the temporary browser hook suppressed only the captured, passive entrance listeners for `keydown`, `pointerdown`, `wheel` and `focusin`, leaving the recorder and real keyboard input active. `QA_SCHEDULE_PROBE=1 QA_DISABLE_CANCELLATION=1 uv run --locked behave features/ka_desk_sets_the_scene_moving.feature:137 --no-capture --no-capture-stderr --format plain --outfile <scratch>/cancellation-disabled.txt` exited 1: `12 steps passed, 1 failed`. The pre-Tab motion assertion passed; cancellation failed with `The entrance went on after Tab was pressed`, with moving parts at 48, 64, 82, 98 and 116 ms after Tab. Probe output: `frames_before_tab: 1`, `focus_moved_to_next: true`, and all four suppressed listener names.
4. Probe removal: `cmp features/environment.py <scratch>/environment.py` exited 0 after restoring the original bytes. Recorder scheduling was altered only in each probe process, and the cancellation mutation was browser-only. Before validation, `git diff --name-only` under the scenario folder printed only `products/ka-desk/.behave/features/steps/entrance_steps.py`; the feature text and every other scenario file were unchanged.
5. Repeated scenario validation: ten separately launched `uv run --locked behave features/ka_desk_sets_the_scene_moving.feature:137 --format plain` invocations each exited 0 with `1 scenario passed, 0 failed, 7 skipped` and `14 steps passed, 0 failed, 118 skipped`. The driver stopped on any nonzero exit; its final output was `All 10 independent scenario runs passed; no failure was retried.`
6. Full entrance feature: `uv run --locked behave features/ka_desk_sets_the_scene_moving.feature --format plain --outfile <scratch>/full-entrance-feature.txt` exited 0: `1 feature passed`, `8 scenarios passed, 0 failed, 0 skipped`, `132 steps passed, 0 failed, 0 skipped`.
7. Static checks from the change worktree: `python3 -m compileall -q products/ka-desk/.behave/features/steps/entrance_steps.py` and `git diff --check` each exited 0 with no output.
8. Chain verdict, one invocation: `<CORE>/tools/locked_python.sh <CORE>/tools/chain_development.py --check-qa-red 2026-12-10_mark-every-change-of-state-live --draft --instance-root <the instance> --project ka-desk` exited 0: `qa red: accepted`, `Base commit: 48b125042e4d48a5b5d21e6437067a3a486a0419`. Its candidate output held 152 scenarios: 132 passed and 20 failed; all 10 declared kept scenarios passed and all 20 declared new or changed scenarios failed. `Scenario: features/ka_desk_sets_the_scene_moving.feature:137 — passed`. The saved baseline report held 130 passed and no failure, including the original entrance scenario, so the baseline's intermittent original test did not block this invocation. The chain command writes nothing outside its throwaway directory (`<CORE>/tools/chain_development.py:5911-5933`); this was a verdict ask, not a journey restart.

The verdict accepts this QA red; it is not the final-code close and does not declare the whole change complete. The committed step repair is `46822543836638b0223fcefe4105ad13e217d3c6`; `git show --stat` reports one file changed, 13 insertions and one deletion. No product code, spec, design or plan is part of that commit.

## Mark lifetime validation

One approved invocation of `<CORE>/tools/locked_python.sh <CORE>/tools/chain_development.py --check-qa-red 2026-12-10_mark-every-change-of-state-live --draft --instance-root <the instance> --project ka-desk` exited 0 with `qa red: accepted` and `Base commit: 48b125042e4d48a5b5d21e6437067a3a486a0419`. The base report held 130 passed scenarios. The candidate report held 153 scenarios: 132 passed and 21 failed. All 21 declared new or changed scenarios failed, including `features/ka_desk_keeps_marks_when_another_reading_changes.feature:12`; all 10 declared kept scenarios passed. The earlier sandboxed branch command failed before opening the app and was not retried. This verdict checks the scenarios against pre-change code; it does not establish that the added scenario passes on the finished change. The red commit adds one feature file and changes no committed step definition.


## Target measurement repair — owner-authorized QA follow-up

The owner approved a 0.001 CSS pixel tolerance for the rendered target assertion. Commit
`80070d6d` keeps the 44px requirement and visibility checks, and changes no product code or feature
wording. Review notes: the assertion moves into
`products/ka-desk/.behave/features/steps/ka_desk_steps_targets.py`, still imported under its old name,
because `developer_standards.md` § One job, within a budget requires moving a piece out when an
oversized module is touched. The helper stays beside its source module per the Python layout packet.
Rust and TypeScript resolve from the project card (step 1); Python resolves from the edited Behave
support's extension (step 3). Their packet routers were read.

Validation ran on the host in headless Chromium, from `products/ka-desk/.behave/`, except the static
checks. It is targeted QA evidence, not the formal complete-suite gate.

1. A temporary `uv run --locked python -u -` probe called the repaired assertion against real
   rendered buttons and links. Its section had `top:243.1875px; translate:0 0.724074px`; controls had
   `width:44px; height:44px; padding:0; border:0; box-sizing:border-box`. Output:
   `44px translated controls accepted`, with measured height `43.99998474121094`. Setting each
   control's width and height independently to `43.99px` and `43px` produced eight expected
   assertion failures. Output ended `All eight undersized controls rejected; restored 44px controls
   accepted.` Exit 0. This probe and the repeated scenarios below preceded extracting the identical
   assertion body into its own helper.
2. Ten independent invocations of
   `uv run --locked behave features/ka_desk_screens_work_for_every_owner.feature:37 --no-skipped --format plain`
   each exited 0: `1 scenario passed, 0 failed, 4 skipped` and
   `17 steps passed, 0 failed, 81 skipped`. The driver stopped on any failure and ended
   `All 10 independent runs passed; no failure was retried.`
3. After extraction, the complete feature command
   `uv run --locked behave features/ka_desk_screens_work_for_every_owner.feature --no-skipped --format plain`
   exited 0: `1 feature passed`, `5 scenarios passed, 0 failed, 0 skipped`, and
   `98 steps passed, 0 failed, 0 skipped`.
4. From the worktree root,
   `python3 -m compileall -q products/ka-desk/.behave/features/steps/ka_desk_steps.py products/ka-desk/.behave/features/steps/ka_desk_steps_targets.py`
   and `git diff --check` exited 0 with no output.

The formal gate was not run by this repair. The complete Rust and TypeScript suite remains governed
by `products/ka-desk/docs/nfdr.md` QC-49 on main, which selects the macOS guest. Neither the host
browser results above nor this record establish guest readiness, full-suite success or a successful
close. This QA run did not restart the walk or merge the branch.

## Header mark coverage — first draft verdict

The first invocation of `<CORE>/tools/locked_python.sh <CORE>/tools/chain_development.py --check-qa-red 2026-12-10_mark-every-change-of-state-live --draft --instance-root <the instance> --project ka-desk` exited 1 with `main is red — features/ka_desk_screens_work_for_every_owner.feature:37: failed` and `Base commit: 48b125042e4d48a5b5d21e6437067a3a486a0419`. Its baseline report held 129 passed and one failed scenario. The failed target-size assertion measured two controls at `43.99998474121094` CSS pixels high against 44. This was an assertion failure, not a sandbox refusal or an approval denial. The branch already carries the owner-authorized measurement repair in `80070d6d2aec8622ae5d08d7d1bfa5736ad76b6e`; no repair was repeated here.

Its candidate report held 154 scenarios: 132 passed and 22 failed. The new header-mark scenario failed at its first mark assertion: `The header does not carry a mark beside 'State cannot be shown yet'`. All 22 declared new or changed scenarios failed, and all 10 declared kept scenarios passed. During the run, review found that the new scenario needed to wait for the unavailable-reading message before checking that marks were hidden. The corrected draft adds that display barrier, reusing an existing step, and needs its own verdict. The first run's baseline failure remains recorded; the second verdict judges a revised draft rather than retrying an unchanged draft for a passing baseline.

## Header mark coverage — final draft verdict

`<CORE>/tools/locked_python.sh <CORE>/tools/chain_development.py --check-qa-red 2026-12-10_mark-every-change-of-state-live --draft --instance-root <the instance> --project ka-desk` exited 0 with `qa red: accepted` and `Base commit: 48b125042e4d48a5b5d21e6437067a3a486a0419`. The live baseline report reader printed `base.json: 25 completed features; 130 scenarios; {'passed': 130}`. The final candidate output contained 154 scenario outcomes: 132 passed and 22 failed. Comparing every declared location and kind with that output gave `22 new or changed`, `10 kept`, and `mismatches: []`; every new or changed declaration failed and every kept declaration passed. The Scenario slots above retain those actual outcomes, not a reclassification of the earlier baseline failure.

The final draft's new scenario failed on the pre-change page at `the header carries a mark beside its state words "State cannot be shown yet", ending "· just now"`; its report said `ASSERT FAILED: The header does not carry a mark beside 'State cannot be shown yet': 'KensaiApp host tracker18 State cannot be shown yet Pause motion'`. This is the missing new behavior, not a setup exception. The earlier baseline target-size assertion failure is preserved in the preceding section. No product code or existing step was changed by this invocation; the red commit's stat is `1 file changed, 28 insertions(+)`. This verdict checks the red against pre-change code and establishes no final-code close or whole-suite gate result.
