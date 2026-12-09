# QA record — 2026-12-09_keep-the-project-view-truthful

Change: 2026-12-09_keep-the-project-view-truthful

Way in: browser

Base commit: 946f0892aed8431506ecb96b3712366187453b20

Red commit: 7e9f71c05f5f49b7919652c6fb0ffce84e6d4711

Scenario: features/ka_desk_keeps_the_rest_of_the_project_view_while_read_journey_comes_and_goes.feature:22 — kept — CP-113 — passed

Scenario: features/ka_desk_keeps_the_rest_of_the_project_view_while_read_journey_comes_and_goes.feature:47 — kept — CP-114 — passed

Scenario: features/ka_desk_keeps_the_rest_of_the_project_view_while_read_journey_comes_and_goes.feature:61 — kept — CP-114 — passed

Scenario: features/ka_desk_keeps_the_rest_of_the_project_view_while_read_journey_comes_and_goes.feature:71 — kept — CP-439 — passed

Scenario: features/ka_desk_keeps_the_rest_of_the_project_view_while_read_journey_comes_and_goes.feature:82 — kept — CP-440 — passed

Scenario: features/ka_desk_shows_nothing_of_a_journey_reading_the_server_stops_offering.feature:26 — new or changed — CP-110 — failed

Scenario: features/ka_desk_shows_nothing_of_a_journey_reading_the_server_stops_offering.feature:40 — new or changed — CP-111 — failed

Scenario: features/ka_desk_shows_nothing_of_a_journey_reading_the_server_stops_offering.feature:53 — new or changed — CP-112 — failed

Scenario: features/ka_desk_shows_nothing_of_a_journey_reading_the_server_stops_offering.feature:70 — new or changed — CP-439 — failed

Scenario: features/ka_desk_shows_nothing_of_a_journey_reading_the_server_stops_offering.feature:83 — new or changed — CP-115 — failed

Scenario: features/ka_desk_tells_same_named_steps_apart_without_the_word_run.feature:16 — new or changed — CP-116 — failed

Review notes: (1) CP-110 and CP-111 each get a scenario of their own, so a fix to one part cannot pass for the other. (2) CP-112's scenario first waits for the withdrawn state, because a return checked alone already passes before the change: the base keeps drawing the held reading and reads afresh once offered. (3) CP-110's "the words name both" is checked as one line naming the stations and the seed, as the spec's example has it ("One place in the part says"). (4) CP-439's words are looked for inside the part, reading "beside the part ... in Where the project stands" as within it; the scenarios check "just now", that the return words name what is back, and that they hold no "cannot be shown", "could not" or "sorry". They do not wait a minute to see the time move as a clock, which is left to the core's tests (CP-118). (5) CP-439's last sentence, that a lost and found server is not a change of state, is added as a kept scenario: it passes before the change and fails if the change marks a reconnection as a return. (6) CP-115's "an element the keyboard can reach" is checked as focus inside the part, on an element still on the page, not the page itself. Question for the Product Owner: must it be reachable with Tab, when the base hands focus to a line the Tab key skips and the spec's example says "the line that takes its place"? (7) CP-114's failed-check case uses an answer that lacks open_stations, not the example's line that is not JSON, because a broken line may be taken as a lost server, which would show CP-91's case rather than CP-77's check. (8) CP-114's "with the time it was read" is checked as the "old" mark only, as the earlier units' scenarios do, because the spec pins no time format. (9) CP-113's list check first sees "Open the project" offered before the withdrawal, so its "not offered" after it cannot pass for want of a control. (10) CP-116 folds the spec's two examples into one scenario: audit-a and audit-b, run-1 and run-2, and merge with no line. (11) CP-440's (2) is checked as the instance folder byte for byte as it was; ka-desk's own setting lies outside it. (12) Kept and already held: CP-114 with every reading offered, as "A lost server leaves every part marked old, the window usable, and the reading comes back on its own" in features/ka_desk_keeps_an_open_project_live.feature; CP-116's same-named steps told apart, as "What is running now names the change and each step it waits on with its run, and no role" in features/ka_desk_shows_an_open_projects_journey.feature; CP-117's other lines keeping their words, by the earlier scenarios that pin "No station is open", "No seed is picked", "Nothing is running", "Walk running" and "State cannot be shown yet". (13) Untouched: CP-117's exact new sentences are the change text's and no scenario pins them (Locked Answers, Gap 6); CP-118 to CP-124 are checks the records require, not behaviour seen from outside. (14) The kept scenarios read "Open the project" with a check of their own, in one look at the page, and require "not offered" to hold for 1.5 seconds: the earlier units' step for it waits 30 seconds on a control the list draws again while it is read, and errored two of these scenarios on the code before the change when run as a whole suite though each passed alone.
