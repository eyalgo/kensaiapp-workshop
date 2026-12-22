# QA record — 2026-12-09_open-a-named-project-and-read-it-live

Change: 2026-12-09_open-a-named-project-and-read-it-live

Way in: browser

Base commit: adbdc8bcf9d2903304406817f3b49e27905ea430

Red commit: b4a6f7c9bf2efc0ad46f65ab2484cc5dde12155c

Scenario: features/ka_desk_keeps_an_open_project_live.feature:29 — new or changed — CP-79 — failed

Scenario: features/ka_desk_keeps_an_open_project_live.feature:30 — new or changed — CP-79 — failed

Scenario: features/ka_desk_keeps_an_open_project_live.feature:32 — new or changed — CP-91 — failed

Scenario: features/ka_desk_keeps_an_open_project_live.feature:54 — new or changed — CP-75 — failed

Scenario: features/ka_desk_lists_and_removes_an_instance.feature:13 — kept — CP-90 — passed

Scenario: features/ka_desk_names_each_screen_in_its_title.feature:8 — kept — CP-90 — passed

Scenario: features/ka_desk_opens_a_project_the_owner_names.feature:18 — new or changed — CP-62 — failed

Scenario: features/ka_desk_opens_a_project_the_owner_names.feature:31 — new or changed — CP-67 — failed

Scenario: features/ka_desk_opens_a_project_the_owner_names.feature:41 — new or changed — CP-68 — failed

Scenario: features/ka_desk_opens_a_project_the_owner_names.feature:53 — new or changed — CP-66 — failed

Scenario: features/ka_desk_opens_a_project_the_owner_names.feature:65 — new or changed — CP-65 — failed

Scenario: features/ka_desk_opens_a_project_the_owner_names.feature:76 — new or changed — CP-65 — failed

Scenario: features/ka_desk_opens_a_project_the_owner_names.feature:87 — new or changed — CP-61 — failed

Scenario: features/ka_desk_opens_a_project_the_owner_names.feature:97 — new or changed — CP-63 — failed

Scenario: features/ka_desk_opens_a_project_the_owner_names.feature:107 — new or changed — CP-63 — failed

Scenario: features/ka_desk_opens_a_project_the_owner_names.feature:127 — new or changed — CP-77 — failed

Scenario: features/ka_desk_opens_a_project_the_owner_names.feature:128 — new or changed — CP-77 — failed

Scenario: features/ka_desk_opens_a_project_the_owner_names.feature:129 — new or changed — CP-77 — failed

Scenario: features/ka_desk_opens_a_project_the_owner_names.feature:131 — kept — CP-60 — passed

Scenario: features/ka_desk_reads_through_the_cores_own_journey_server.feature:14 — new or changed — CP-72 — failed

Scenario: features/ka_desk_reads_through_the_cores_own_journey_server.feature:27 — new or changed — CP-73 — failed

Scenario: features/ka_desk_returns_to_the_last_project.feature:15 — new or changed — CP-71 — failed

Scenario: features/ka_desk_returns_to_the_last_project.feature:21 — new or changed — CP-71 — failed

Scenario: features/ka_desk_returns_to_the_last_project.feature:30 — new or changed — CP-71 — failed

Scenario: features/ka_desk_returns_to_the_last_project.feature:39 — new or changed — CP-60 — failed

Scenario: features/ka_desk_returns_to_the_last_project.feature:49 — new or changed — CP-59 — failed

Scenario: features/ka_desk_screens_work_for_every_owner.feature:15 — kept — CP-64 — passed

Scenario: features/ka_desk_screens_work_for_every_owner.feature:37 — kept — CP-97 — passed

Scenario: features/ka_desk_screens_work_for_every_owner.feature:52 — kept — CP-97 — passed

Scenario: features/ka_desk_shows_an_open_projects_journey.feature:17 — new or changed — CP-83 — failed

Scenario: features/ka_desk_shows_an_open_projects_journey.feature:44 — new or changed — CP-81 — failed

Scenario: features/ka_desk_shows_an_open_projects_journey.feature:59 — new or changed — CP-85 — failed

Scenario: features/ka_desk_shows_an_open_projects_journey.feature:68 — new or changed — CP-82 — failed

Scenario: features/ka_desk_shows_an_open_projects_journey.feature:85 — new or changed — CP-82 — failed

Scenario: features/ka_desk_shows_an_open_projects_journey.feature:94 — new or changed — CP-82 — failed

Scenario: features/ka_desk_shows_an_open_projects_journey.feature:105 — new or changed — CP-86 — failed

Review notes: (1) A kept step was widened, not a rule: the first unit's step "focus is on a control of the new body" counted only buttons and links as controls, and CP-64 now puts focus in the "Project name" field when the project list becomes the body. A text field is a control, as the step's own sentence says, so the step now counts one, and the keyboard scenario is kept, passing before and after. Without this, the close would fail on a scenario the Developer may not edit. (2) CP-61's rule that an instance marked "Missing" shows no field would already pass before the change, because no screen has a field yet. Its scenario first shows the field, then deletes the folder, so it fails before the change. (3) CP-60's "Escape does nothing while the project list is the body" is behaviour the base already has, and the change keeps it, so it gets a kept scenario. (4) CP-99 to CP-105 and CP-107 to CP-109 are checks run on the code, its test suites, its audits and the card's test command. The browser way in reaches none of them, so they get no scenario. CP-106 is the close itself. CP-108 is a design review gate. (5) Some examples get no scenario of their own. The list at 320 pixels and at 200% text is held by the kept reflow scenario. Two instances sharing one core cannot be set up while ka-desk lists one instance, so that example rests on CP-102's layer-2 test. "KENSAIAPP_SEAT is not removed" needs ka-desk started with the variable set, and the test build starts ka-desk with a fixed environment that holds none, so only "not set" is shown. The build-idea queue's row, and an unusable `read_change_step` answer marking the running part "old", are left to layer 1 and layer 2. (6) Words: each step looks only for the words the spec pins (its Gap 15) and the server's own words. A line whose sentence is the change text's is checked by the fact it carries: the name is shown, the field keeps the name, nothing opens. (7) "Announced" is read as the refusal showing inside a live region (`aria-live`, alert, status or log). (8) Logging is read from standard error, where CP-93 writes the same line it writes to the system log, and the step looks only for the project's name, because the words that name the reading are the design's. (9) The 2-second bars are measured from the moment the scripted server's answer changes, or from the moment the server can start again. That includes the time a new server process takes to start (CP-71, CP-73, CP-92). (10) A question for the Architect: several scenarios script a reading that takes 1.5 to 2.5 seconds to answer. They assume that the deadline CP-91 leaves to the design is longer than 2.5 seconds, because a shorter one would count the server lost while it is still answering. (11) For CP-72, "one server per core path" is shown as exactly one start while the server is never lost. (12) The scenarios reach the journey server only through a scripted server committed beside them. Its start line is the core's own `tools/locked_python.sh`, and it declares the real server's output schemas, so no scenario reads or runs the machine's own KensaiApp.
