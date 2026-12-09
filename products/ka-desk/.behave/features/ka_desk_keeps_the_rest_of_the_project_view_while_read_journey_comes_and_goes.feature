Feature: ka-desk keeps the rest of the project view as it is while read_journey comes and goes

  Withdrawing read_journey closes nothing: the project stays open, the header and the window's
  title still follow read_walk_states, "Running now" still shows the change in flight, and the
  project list withdraws "Open the project". A lost server still leaves the parts drawn from
  read_journey showing its last reading, marked "old", whether or not read_journey was offered just
  before. An answer that fails its check still leaves the previous value, marked "old". A server
  that is lost and found again is not a withdrawal and a return, so no part is marked as changed
  for it. And in every one of these states, nothing on the screen asks for a move or sends an
  answer, ka-desk writes nothing in the instance, and no project is found from the instance's
  folders.

  In these scenarios the instance's KensaiApp core holds a scripted journey server.

  Background:
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And a host instance "host" whose core/ folder holds a scripted journey server
    And the scripted journey server knows the project "tracker18"
    And the project "tracker18" has the open station "Harbour gate", reached when "The gate opens on a named project"
    And the project "tracker18" has 79 entries in its trail

  Scenario: Withdrawing read_journey closes nothing, and the header, Running now and the project list follow their own readings
    Given the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step  | run   |
      | specs | specs |
    And the scripted journey server reads the walk as running for "tracker18"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    When the owner opens the project list from the header's project
    And the owner types "tracker18" into the "Project name" field
    Then the project list offers "Open the project"
    When the owner presses Escape
    Then the project list closes, and focus is back on the header's project
    When the scripted journey server stops listing read_journey
    And the owner opens the project list from the header's project
    And the owner types "tracker18" into the "Project name" field
    Then the project list does not offer "Open the project", and goes on not offering it
    When the owner presses Escape
    Then the project list closes, and focus is back on the header's project
    And the project view is the body, on the project "tracker18" of "host"
    And the header reads "Walk running"
    And the window's title names "tracker18" and "Walk running"
    And the project view shows "2026-12-09_x"

  Scenario: A server lost after it withdrew read_journey leaves both parts showing the last reading, marked old
    Given ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    When the scripted journey server stops listing read_journey
    And the owner opens the project list from the header's project
    And the owner types "tracker18" into the "Project name" field
    Then the project list does not offer "Open the project", and goes on not offering it
    When the owner presses Escape
    And the scripted journey server's process exits, and it cannot be started again
    Then "Where the project stands" shows "Harbour gate", marked "old" in words
    And "Walked so far" shows 79 as its count of stations, marked "old" in words

  Scenario: An answer to read_journey that fails its check keeps the previous value, marked old
    Given ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Where the project stands" shows "Harbour gate"
    When the scripted journey server now answers read_journey for "tracker18" with an answer that lacks open_stations
    Then "Where the project stands" shows "Harbour gate", marked "old" in words
    And "Walked so far" shows 79 as its count of stations, marked "old" in words

  Scenario: A server lost and found again marks neither part as changed
    Given ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    When the scripted journey server's process exits, and it cannot be started again
    Then "Where the project stands" shows "Harbour gate", marked "old" in words
    When the scripted journey server can be started again
    Then "Reading again" shows, and no "old" mark is left
    And for 3 seconds, no words in "Where the project stands" or "Walked so far" read "just now"

  Scenario: While read_journey goes and comes back, nothing asks for a move, nothing is written in the instance, and no project is found from its folders
    Given the instance "host" holds a project folder "folder-only-ledger" with a journey folder
    And ka-desk has been opened, has listed the folder "host" and has been quit
    And the folder "host" is noted as it is
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the screen offers no move control and no answer field
    When the scripted journey server stops listing read_journey
    And the owner opens the project list from the header's project
    And the owner types "tracker18" into the "Project name" field
    Then the project list does not offer "Open the project", and goes on not offering it
    And the screen nowhere shows "folder-only-ledger"
    When the owner presses Escape
    Then the project list closes, and focus is back on the header's project
    And the screen offers no move control and no answer field
    When the scripted journey server lists read_journey again
    And the owner opens the project list from the header's project
    And the owner types "tracker18" into the "Project name" field
    Then the project list offers "Open the project"
    And the screen nowhere shows "folder-only-ledger"
    When the owner presses Escape
    Then the project list closes, and focus is back on the header's project
    And the screen offers no move control and no answer field
    And the folder "host" is byte for byte as it was
