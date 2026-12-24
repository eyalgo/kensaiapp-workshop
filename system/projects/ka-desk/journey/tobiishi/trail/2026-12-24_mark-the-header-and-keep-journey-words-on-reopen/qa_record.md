# QA record — 2026-12-24_mark-the-header-and-keep-journey-words-on-reopen

Change: 2026-12-24_mark-the-header-and-keep-journey-words-on-reopen

Way in: browser

Base commit: 5d4d6a19b59b14e3013317d489b6c3099225731f

Red commit: a7244ec2bc8e40afd20380fa45cc65c22a8a60b1

Scenario: features/ka_desk_keeps_a_header_mark_while_its_reading_is_withdrawn.feature:15 — new or changed — CP-593 — failed

Scenario: features/ka_desk_keeps_the_journey_readings_lines_through_the_same_project_opened_again.feature:19 — new or changed — CP-596 — failed

Scenario: features/ka_desk_marks_each_change_of_state_where_it_happened.feature:21 — kept — CP-592 — passed

Scenario: features/ka_desk_marks_each_change_of_state_where_it_happened.feature:115 — kept — CP-601 — passed

Scenario: features/ka_desk_marks_each_change_of_state_where_it_happened.feature:127 — new or changed — CP-592 — failed

Scenario: features/ka_desk_marks_each_change_of_state_where_it_happened.feature:143 — kept — CP-601 — passed

Scenario: features/ka_desk_marks_each_change_of_state_where_it_happened.feature:158 — kept — CP-601 — passed

Scenario: features/ka_desk_marks_the_header_when_the_walks_reading_goes_or_comes_back.feature:26 — new or changed — CP-592 — failed

Scenario: features/ka_desk_marks_the_header_when_the_walks_reading_goes_or_comes_back.feature:74 — new or changed — CP-592 — failed

Scenario: features/ka_desk_marks_the_header_when_the_walks_reading_goes_or_comes_back.feature:95 — new or changed — CP-592 — failed

Scenario: features/ka_desk_marks_the_header_when_the_walks_reading_goes_or_comes_back.feature:110 — kept — CP-592 — passed

Scenario: features/ka_desk_marks_the_header_when_the_walks_reading_goes_or_comes_back.feature:122 — new or changed — CP-592 — failed

Scenario: features/ka_desk_marks_the_header_when_the_walks_reading_goes_or_comes_back.feature:137 — new or changed — CP-595 — failed

Scenario: features/ka_desk_marks_the_header_when_the_walks_reading_goes_or_comes_back.feature:171 — new or changed — CP-599 — failed

Scenario: features/ka_desk_marks_the_header_when_the_walks_reading_goes_or_comes_back.feature:186 — new or changed — CP-599 — failed

Scenario: features/ka_desk_marks_the_header_when_the_walks_reading_goes_or_comes_back.feature:203 — new or changed — CP-599 — failed

Scenario: features/ka_desk_marks_the_header_when_the_walks_reading_goes_or_comes_back.feature:219 — new or changed — CP-600 — failed

Scenario: features/ka_desk_marks_the_header_when_the_walks_reading_goes_or_comes_back.feature:237 — kept — CP-601 — passed

Scenario: features/ka_desk_says_when_a_running_now_reading_stops_being_given_or_is_given_again.feature:113 — kept — CP-601 — passed

Scenario: features/ka_desk_says_when_a_running_now_reading_stops_being_given_or_is_given_again.feature:229 — kept — CP-601 — passed

Review notes: (1) Gap 10's two committed scenarios are changed in this red, because the developer may not change the scenario folder; the first is also extended so the next answer gives the header's answer-to-answer mark again, so that one scenario shows CP-593 whole rather than two scenarios showing it in halves. (2) The two new marks' words are the content seat's, so no step names them: a header mark is found by its shape (words, then the dot, then an age), its words are noted, the return mark is told from the withdrawal mark by differing words, and CP-505's mark in CP-592's first-listed case is shown by its words matching the answer-to-answer mark in the same scenario rather than by naming "Updated". (3) CP-597 has no scenario: the views it names exist only while the server's own follow-up reading of read_journey has not landed, so a browser scenario would race that reading; it is left to CP-603's unit case. A question for the Product Owner: CP-597 says each part says the journey is being read during an opening, but today's build says "Reading the journey" in Running now alone, and Where the project stands draws nothing while unread; is "each part" meant literally? (4) CP-596's "project view giving way to another screen and coming back" has no scenario: while a project is open, the only other surface reachable is the project list, which opens over the view and does not replace it; left to CP-603. (5) CP-611's "Not read yet" beside a kept mark is not shown: a reopened project's view appears only with the opening's answer, so the scenario checks "State cannot be shown yet" with the mark and no "Resting" instead. (6) CP-595's and CP-596's age through a lost server is checked as a minute or more, not an exact sum, because how long the server takes to be found again varies. (7) Kept scenarios added: a walks reading first listed with unchanged words gives no mark (CP-592), and the change-step and journey readings going and coming back give the header no mark (CP-601; the spec's own claims say no committed test asserts the change-step case). (8) CP-598's "names nothing the journey gives" is checked against the change, step, run and project names the scenario's server gives; the scripted walk's kind "walk" is not listed, since the spec lets the word "walks" stand. (9) Kept behaviours already held are named, not written again: the project's first reading gives no mark, the answer-to-answer header mark and the window title, the journey reading's return line words, no mark across a switch, Running now's lines kept through the same project opened again, and a standing mark kept through the walks reading going and coming back.
