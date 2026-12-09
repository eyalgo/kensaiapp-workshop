Feature: ka-desk shows nothing of a journey reading the server stops offering, and shows it again once offered

  While a project is open and its journey server is connected but no longer offers read_journey,
  "Where the project stands" and "Walked so far" show nothing drawn from an earlier read_journey
  answer. Each says instead that what it would show cannot be shown yet, never that it is empty,
  and carries no "old" mark, because nothing of the earlier reading stays on screen. When the server
  offers read_journey again, both parts show its answer within 2 seconds, with no press and no
  restart. Each of the two changes is marked in words beside the part. Focus on a control the
  withdrawal removes moves to what takes its place in that part.

  In these scenarios the instance's KensaiApp core holds a scripted journey server.

  Background:
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And a host instance "host" whose core/ folder holds a scripted journey server
    And the scripted journey server knows the project "tracker18"
    And the project "tracker18" has the open station "Harbour gate", reached when "The gate opens on a named project"
    And the project "tracker18" has a picked seed "look-and-read" whose stations are
      | station         | ticked |
      | Lay the stones  | yes    |
      | Harbour gate    | no     |
      | Light the lamps | no     |
    And the project "tracker18" has 79 entries in its trail
    And ka-desk has been opened, has listed the folder "host" and has been quit

  Scenario: Where the project stands drops the open station and the seed, and says they cannot be shown yet
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Where the project stands" shows "Harbour gate"
    When the scripted journey server stops listing read_journey
    Then "Where the project stands" no longer shows the open station "Harbour gate", its reached-when "The gate opens on a named project", the seed "look-and-read", the seed's stations, a path or "Copy path"
    And "Where the project stands" says in one line that the open stations and the seed cannot be shown yet
    And "Where the project stands" nowhere shows "No station is open"
    And "Where the project stands" nowhere shows "No seed is picked"
    And "Where the project stands" nowhere shows "ticked"
    And nothing in "Where the project stands" is marked "old"
    And "Where the project stands" still says in one line that the finish line cannot be shown yet

  Scenario: Walked so far drops its count of stations, and says the number cannot be shown yet
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Walked so far" shows 79 as its count of stations
    When the scripted journey server stops listing read_journey
    Then "Walked so far" no longer shows 79 as its count of stations
    And "Walked so far" says in one line that the number of stations walked cannot be shown yet
    And "Walked so far" shows no count of 0 stations
    And "Walked so far" nowhere shows "Nothing has been walked yet"
    And nothing in "Walked so far" is marked "old"
    And "Walked so far" still says in its own lines that the seeds and the changes walked cannot be shown yet

  Scenario: Once read_journey is offered again, both parts show its answer within 2 seconds, with no press
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    When the scripted journey server stops listing read_journey
    Then "Where the project stands" says in one line that the open stations and the seed cannot be shown yet
    And "Walked so far" says in one line that the number of stations walked cannot be shown yet
    When the project "tracker18" now has 80 entries in its trail on the scripted journey server
    And the project "tracker18" gains the open station "Lantern bridge" on the scripted journey server
    And the scripted journey server lists read_journey again
    Then within 2 seconds, "Where the project stands" shows the open stations "Harbour gate" and "Lantern bridge", each with its path and "Copy path"
    And within 2 seconds, "Walked so far" shows 80 as its count of stations
    And "Where the project stands" shows the seed "look-and-read" with its path and "Copy path"
    And "Where the project stands" no longer says that the open stations and the seed cannot be shown yet
    And "Walked so far" no longer says that the number of stations walked cannot be shown yet
    And the page was not reloaded

  Scenario: Each part marks in words that it changed when read_journey goes, and names what is back when it returns
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And no words in "Where the project stands" or "Walked so far" read "just now"
    When the scripted journey server stops listing read_journey
    Then words in "Where the project stands" read "just now"
    And words in "Walked so far" read "just now"
    When the scripted journey server lists read_journey again
    Then "Where the project stands" shows "Harbour gate"
    And the words in "Where the project stands" that read "just now" name its stations and its seed, and do not say that anything could not be shown
    And the words in "Walked so far" that read "just now" name its stations, and do not say that anything could not be shown

  Scenario: Focus on a "Copy path" the withdrawal removes moves to what takes its place in the part, and nothing scrolls
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    When the owner puts focus on the "Copy path" beside the open station "Harbour gate"
    And the scripted journey server stops listing read_journey
    Then "Where the project stands" no longer shows the path of the open station "Harbour gate"
    And focus is inside "Where the project stands", on an element still on the page, and not on the page itself
    And the screen has not scrolled
