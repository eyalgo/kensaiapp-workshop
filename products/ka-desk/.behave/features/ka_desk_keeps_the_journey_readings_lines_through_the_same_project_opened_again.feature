Feature: ka-desk keeps the journey reading's lines through the same project opened again, and ends them when the owner switches project

  When the journey server stops listing read_journey, "Where the project stands" and "Walked so far"
  each draw a line saying the reading is no longer given, and when it comes back, a line saying what
  is shown again, each with how long ago. Those lines now stay when the owner opens the same project
  again: each is drawn again in its part, in the same words, with its age still counted from before
  the opening. They stand beside what the part says, never in its place. While the server is lost
  they are not drawn, and once it answers again they are drawn again with their age. They go when
  the owner switches project, and a later opening of the first project does not bring them back.

  In these scenarios the instance's KensaiApp core holds a scripted journey server.

  Background:
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And a host instance "host" whose core/ folder holds a scripted journey server
    And the scripted journey server knows the project "tracker18"
    And the scripted journey server knows the project "ledger"

  Scenario: The journey reading's return lines stay through the same project opened again with their age, through a lost server, and go when the owner switches project
    Given ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Where the project stands" shows "No station is open."
    When the scripted journey server stops listing read_journey
    Then "Where the project stands" shows "No longer given by KensaiApp's journey server"
    And "Walked so far" shows "No longer given by KensaiApp's journey server"
    When the scripted journey server lists read_journey again
    Then the line "Station and seed details shown again" in "Where the project stands" carries a mark ending "· just now"
    And the line "Stations walked so far shown again" in "Walked so far" carries a mark ending "· just now"
    And the line "Station and seed details shown again" in "Where the project stands" carries a mark ending "· 1 min ago"
    When the owner opens the project list from the header's project
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And within 10 seconds, the line "Station and seed details shown again" in "Where the project stands" shows, carrying a mark ending "· 1 min ago"
    And within 10 seconds, the line "Stations walked so far shown again" in "Walked so far" shows, carrying a mark ending "· 1 min ago"
    And "Where the project stands" shows "No station is open."
    And "Where the project stands" still says in one line that the finish line cannot be shown yet
    When the scripted journey server's process exits, and it cannot be started again
    Then the header reads "State cannot be shown yet", marked "old" in words
    And "Where the project stands" nowhere shows "shown again"
    And "Walked so far" nowhere shows "shown again"
    When the scripted journey server can be started again
    Then "Reading again" shows, and no "old" mark is left
    And the line "Station and seed details shown again" in "Where the project stands" carries a mark whose age is a minute or more
    And the line "Stations walked so far shown again" in "Walked so far" carries a mark whose age is a minute or more
    When the owner opens the project list from the header's project
    And the owner types "ledger" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "ledger" of "host"
    And for 3 seconds, neither "Where the project stands" nor "Walked so far" shows "shown again"
    When the owner opens the project list from the header's project
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Where the project stands" shows "No station is open."
    And for 3 seconds, neither "Where the project stands" nor "Walked so far" shows "shown again"
