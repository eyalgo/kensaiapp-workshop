Feature: ka-desk marks each change of state on the project view where it happened, with a word and how long ago

  When a newer answer from one of the three readings changes what a part of the project view
  draws, the line that changed carries a mark inside it, beside its words: a word saying it is new
  or changed, then " · ", then how long ago. A line nested under a new line is covered by its
  parent's mark. When something leaves a part, the part draws one line saying so, naming nothing
  the readings no longer give. When the header's state words change, the header carries the mark
  and the window's title keeps its words. Opening a project and a lost server create no new mark,
  and a reading that stops being offered marks no line of a part; the walks reading stopping marks
  the header with its withdrawal mark alone. A mark stays while the same project stays open, and goes when the
  owner switches project or ka-desk is opened again. Nothing moves focus, clears a field or is
  announced, and a mark lands within 2 seconds of the answer changing.

  In these scenarios the instance's KensaiApp core holds a scripted journey server.

  Background:
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And a host instance "host" whose core/ folder holds a scripted journey server
    And the scripted journey server knows the project "tracker18"

  Scenario: Opening a project marks nothing, and a new change in flight is marked on its own line alone
    Given the scripted journey server reads the change "2026-12-09_first" as running for "tracker18", waiting on
      | step | run  |
      | plan | plan |
    And the scripted journey server reads the walk as running for "tracker18"
    And the project "tracker18" has the open station "Walk it", with no reached-when
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Running now" shows "Change in flight: 2026-12-09_first"
    And "Where the project stands" shows "Open station: Walk it"
    And for 3 seconds, nothing in the header and no line of the project view carries a mark
    When the scripted journey server now reads the change "2026-12-09_second" as running for "tracker18", waiting on
      | step | run  |
      | plan | plan |
    Then the line "Change in flight: 2026-12-09_second" in "Running now" carries a mark ending "· just now"
    And the line "Step: plan" in "Running now" carries no mark
    And the line "Open station: Walk it" in "Where the project stands" carries no mark
    And the header carries no mark

  Scenario: A new step under the same change is marked on the step's line, and a step that replaces it gets a new mark
    Given the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step | run  |
      | plan | plan |
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Running now" shows "Step: plan"
    When the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step   | run    |
      | plan   | plan   |
      | review | review |
    Then the line "Step: review" in "Running now" carries a mark ending "· just now"
    And the line "Change in flight: 2026-12-09_x" in "Running now" carries no mark
    And the line "Step: plan" in "Running now" carries no mark
    When the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step  | run   |
      | plan  | plan  |
      | close | close |
    Then the line "Step: close" in "Running now" carries a mark ending "· just now"
    And the line "Step: review" in "Running now" says "done"

  Scenario: A station that opens is marked, and the station already open is not
    Given the project "tracker18" has the open station "Harbour gate", reached when "The gate opens on a named project"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Where the project stands" shows "Open station: Harbour gate"
    When the project "tracker18" gains the open station "Lantern bridge" on the scripted journey server
    Then the line "Open station: Lantern bridge" in "Where the project stands" carries a mark ending "· just now"
    And the line "Open station: Harbour gate" in "Where the project stands" carries no mark

  Scenario: A seed station ticked and the seed's count each carry their own mark, and the seed's own line carries none
    Given the project "tracker18" has the open station "Walk it", with no reached-when
    And the project "tracker18" has a picked seed "look-and-read" whose stations are
      | station   | ticked |
      | Route cut | yes    |
      | Walk it   | no     |
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Where the project stands" shows "Walk it · open · not ticked"
    When the seed's station "Walk it" is ticked on the scripted journey server for "tracker18"
    Then the line "Walk it · open · ticked" in "Where the project stands" carries a mark ending "· just now"
    And the line "2 of 2 stations ticked" in "Where the project stands" carries a mark ending "· just now"
    And the line "look-and-read" in "Where the project stands" carries no mark
    And the line "Route cut · ticked" in "Where the project stands" carries no mark
    And the line "Open station: Walk it" in "Where the project stands" carries no mark

  Scenario: When the open station leaves, the line that takes its place is marked, and one more line says something left without naming it
    Given the project "tracker18" has the open station "Walk it", with no reached-when
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Where the project stands" shows "Open station: Walk it"
    When the open station "Walk it" leaves the scripted journey server's answer for "tracker18"
    Then the line "No station is open." in "Where the project stands" carries a mark ending "· just now"
    And "Where the project stands" draws one more line carrying a mark ending "· just now", besides "No station is open.", which does not name "Walk it" and comes before the line about the finish line

  Scenario: A longer trail marks the count of stations walked
    Given the project "tracker18" has 79 entries in its trail
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Walked so far" shows 79 as its count of stations
    When the project "tracker18" now has 80 entries in its trail on the scripted journey server
    Then the line "80 stations" in "Walked so far" carries a mark ending "· just now"

  Scenario: When the header's state words change, the header carries the mark and the window's title keeps its words
    Given the scripted journey server reads the walk as running for "tracker18"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the header reads "Walk running"
    When the scripted journey server now reads no walk as running for "tracker18"
    Then the header reads "State cannot be shown yet"
    And the header carries a mark beside its state words "State cannot be shown yet", ending "· just now"
    And the window's title reads exactly "tracker18 — State cannot be shown yet"

  Scenario: A reading of the walks that stops being offered marks the header with its withdrawal mark alone, and Running now draws its withdrawal line alone
    Given the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step | run  |
      | plan | plan |
    And the scripted journey server reads the walk as running for "tracker18"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the header reads "Walk running"
    When the scripted journey server stops listing read_walk_states
    Then the header reads "State cannot be shown yet"
    And right after the line "Which walks are running can't be shown yet.", "Running now" draws a line carrying a mark ending "· just now", noted as "the walks withdrawal line"
    And the header carries a mark beside its state words "State cannot be shown yet", ending "· just now", noted as "the header's withdrawal mark"
    And for 3 seconds, no line of the project view carries a mark, but the line noted as "the walks withdrawal line" in "Running now", and the header carries only the mark noted as "the header's withdrawal mark"

  Scenario: When the journey reading is given again, its line says so without saying a station is open or a seed is picked
    Given ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Where the project stands" shows "No station is open."
    And "Where the project stands" shows "No seed is picked."
    When the scripted journey server stops listing read_journey
    Then words in "Where the project stands" read "just now"
    When the scripted journey server lists read_journey again
    Then "Where the project stands" shows "No station is open."
    And the one line in "Where the project stands" that carries a mark holds the words "station" and "seed", no word that begins with "open" or "pick", and does not say anything cannot be shown
    And the line "No station is open." in "Where the project stands" carries no mark
    And the line "No seed is picked." in "Where the project stands" carries no mark

  Scenario: Switching to another project and back shows no mark on either
    Given the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step | run  |
      | plan | plan |
    And the scripted journey server knows the project "ledger"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Running now" shows "Step: plan"
    When the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step   | run    |
      | plan   | plan   |
      | review | review |
    Then the line "Step: review" in "Running now" carries a mark ending "· just now"
    When the owner opens the project list from the header's project
    And the owner types "ledger" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "ledger" of "host"
    And for 3 seconds, nothing in the header and no line of the project view carries a mark
    When the owner opens the project list from the header's project
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Running now" shows "Step: review"
    And for 3 seconds, nothing in the header and no line of the project view carries a mark

  Scenario: ka-desk opened again keeps no mark
    Given the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step | run  |
      | plan | plan |
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Running now" shows "Step: plan"
    When the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step   | run    |
      | plan   | plan   |
      | review | review |
    Then the line "Step: review" in "Running now" carries a mark ending "· just now"
    When ka-desk is quit and opened again
    Then the project view is the body, on the project "tracker18" of "host"
    And "Running now" shows "Step: review"
    And for 3 seconds, nothing in the header and no line of the project view carries a mark

  Scenario: Server loss hides marks and recovery restores a standing mark at its first-shown age
    Given the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step | run  |
      | plan | plan |
    And the scripted journey server reads the walk as running for "tracker18"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Running now" shows "Step: plan"
    When the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step   | run    |
      | plan   | plan   |
      | review | review |
    Then the line "Step: review" in "Running now" carries a mark ending "· just now"
    When the mark on the line "Step: review" in "Running now" is watched until its age reads "1 min ago"
    Then the mark's age went from "just now" to "1 min ago" while it was watched, and the mark did not move
    When the scripted journey server's process exits, and it cannot be started again
    Then the header reads "Walk running", marked "old" in words
    And nothing in the header and no line of the project view carries a mark
    When the scripted journey server can be started again
    Then "Reading again" shows, and no "old" mark is left
    And the line "Step: review" in "Running now" still carries its mark ending "· 1 min ago" now
    And the line "Step: review" in "Running now" is the only thing on the project view that carries a mark
    And no line of the project view carries a mark ending "· just now"

  Scenario: A step that changed while the server was lost is marked once it answers again
    Given the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step | run  |
      | plan | plan |
    And the scripted journey server reads the walk as running for "tracker18"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Running now" shows "Step: plan"
    When the scripted journey server's process exits, and it cannot be started again
    Then the header reads "Walk running", marked "old" in words
    When the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step  | run   |
      | plan  | plan  |
      | close | close |
    And the scripted journey server can be started again
    Then "Reading again" shows, and no "old" mark is left
    And the line "Step: close" in "Running now" carries a mark ending "· just now"

  Scenario: A mark that lands while the owner types in the project list keeps the text, the focus and the scroll, and is not announced
    Given the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step | run  |
      | plan | plan |
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Running now" shows "Step: plan"
    When the owner opens the project list from the header's project
    And the owner types "a half-typed name" into the "Project name" field
    And the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step   | run    |
      | plan   | plan   |
      | review | review |
    Then the line "Step: review" in "Running now" carries a mark ending "· just now"
    And the "Project name" field holds "a half-typed name", with focus in it
    And the page was not reloaded
    And the screen has not scrolled
    And nothing that reads "just now" is announced

  Scenario: Focus on the "Copy path" of an open station that leaves goes to the line that takes its place
    Given the project "tracker18" has the open station "Walk it", with no reached-when
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    When the owner puts focus on the "Copy path" beside the open station "Walk it"
    And the open station "Walk it" leaves the scripted journey server's answer for "tracker18"
    Then "Where the project stands" shows "No station is open."
    And focus is inside "Where the project stands", on an element still on the page, and not on the page itself
    And the screen has not scrolled

  Scenario Outline: At either size, a changed change in flight shows with its mark within 2 seconds, with the half-typed text and its focus kept and no reload
    Given the project "tracker18" has <entries> entries in its trail
    And the project "tracker18" has <seeds> seeds not yet picked on its disk
    And the scripted journey server reads the change "2026-12-09_first" as running for "tracker18", waiting on
      | step | run  |
      | plan | plan |
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Running now" shows "Change in flight: 2026-12-09_first"
    When the owner opens the project list from the header's project
    And the owner types "a half-typed name" into the "Project name" field
    And the scripted journey server now reads the change "2026-12-09_second" as running for "tracker18", waiting on
      | step | run  |
      | plan | plan |
    Then within 2 seconds, the line "Change in flight: 2026-12-09_second" in "Running now" shows, carrying a mark ending "· just now"
    And the "Project name" field holds "a half-typed name", with focus in it
    And the page was not reloaded

    Examples:
      | entries | seeds |
      | 14      | 0     |
      | 79      | 28    |
