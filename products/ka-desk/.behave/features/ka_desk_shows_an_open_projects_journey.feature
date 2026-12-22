Feature: ka-desk's project view shows what the three readings give, and says what they do not

  The project view shows what waits on you, what is running now, where the project stands, what
  comes next and what was walked, drawn from read_journey, read_change_step and read_walk_states
  and nothing else. What the readings do not give is said to be unavailable, never shown as empty
  or as a guess. The header and the window's title read "Walk running" or "State cannot be shown
  yet", and never "Resting". Every path has "Copy path" beside it. Everything the server gives is
  drawn as text only.

  In these scenarios the instance's KensaiApp core holds a scripted journey server.

  Background:
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And a host instance "host" whose core/ folder holds a scripted journey server
    And the scripted journey server knows the project "tracker18"

  Scenario: Where the project stands shows the open station and the picked seed with its stations
    Given the project "tracker18" has the open station "Harbour gate", reached when "The gate opens on a named project"
    And the project "tracker18" has a picked seed "look-and-read" whose stations are
      | station         | ticked |
      | Lay the stones  | yes    |
      | Raise the posts | yes    |
      | Harbour gate    | no     |
      | Light the lamps | no     |
      | Walk the trail  | no     |
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the project view shows the open station "Harbour gate", reached when "The gate opens on a named project", with its path and "Copy path"
    And the project view names the seed "look-and-read" with its path and "Copy path", and lists its stations in order
      | station         |
      | Lay the stones  |
      | Raise the posts |
      | Harbour gate    |
      | Light the lamps |
      | Walk the trail  |
    And the seed's station "Harbour gate" is marked "open" in words, and no other of its stations is
    And the project view counts 2 of the seed's 5 stations as ticked
    And no waiting colour is used on the screen
    When the owner copies the path of the seed
    Then "Copy path" reads "Copied"

  Scenario: With nothing open, picked, running or walked, each part says so, and nothing is guessed
    Given ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the project view shows "Nothing waits on you that ka-desk can show"
    And the project view shows "No station is open" and "No seed is picked"
    And the project view shows "Nothing is running"
    And the project view shows 0 as the trail's count of stations
    And the header reads "State cannot be shown yet"
    And the window's title names "tracker18" and "State cannot be shown yet"
    And the screen nowhere shows "Resting"
    And the screen nowhere shows "Nothing has been walked yet"
    And no waiting colour is used on the screen

  Scenario: The trail shows the number of entries read_journey gives
    Given the project "tracker18" has 79 entries in its trail
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the project view shows 79 as the trail's count of stations
    And the screen nowhere shows "Nothing has been walked yet"

  Scenario: What is running now names the change and each step it waits on with its run, and no role
    Given the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step  | run     |
      | audit | audit-a |
      | audit | audit-b |
    And the scripted journey server reads the walk as running for "tracker18"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the project view shows "2026-12-09_x"
    And the project view shows "audit-a" and "audit-b"
    And the header reads "Walk running"
    And the window's title names "tracker18" and "Walk running"
    And the screen names no role
    And the screen nowhere shows "Nothing is running"

  Scenario: A change walk's state the server could not read is said to be unavailable, with its state file's path
    Given the scripted journey server reads the change walk's state for "tracker18" as "unreadable"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the project view shows the path of the change walk's state file, with "Copy path"
    And the screen nowhere shows "Nothing is running"

  Scenario: Before the running part's readings answer, it never says "Nothing is running"
    Given the scripted journey server takes 1.5 seconds to answer read_change_step for "tracker18"
    And the scripted journey server takes 1.5 seconds to answer read_walk_states for "tracker18"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the project view does not yet show "Nothing is running"
    And the header reads "State cannot be shown yet"
    And the project view shows "Nothing is running"

  Scenario: A station's name is drawn as text, and adds no element to the page
    Given the project "tracker18" has the open station "<img src=x onerror=alert(1)>", with no reached-when
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the screen shows the characters "<img src=x onerror=alert(1)>" and they add no element to the page
