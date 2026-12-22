Feature: ka-desk keeps an open project's journey live, and true when its server is lost

  ka-desk asks the server again on a fixed interval, so a change to the journey shows within 2
  seconds, with no reload, and with focus left where it was. When the server is lost, every part
  keeps its last reading marked "old" in words, the header and the window's title keep their words
  marked "old", and the window stays usable. When a new server process answers, the words "Reading
  again" show and the "old" marks clear, with no press and no restart.

  Background:
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And a host instance "host" whose core/ folder holds a scripted journey server
    And the scripted journey server knows the project "tracker18"
    And the project "tracker18" has the open station "Harbour gate", reached when "The gate opens on a named project"

  Scenario Outline: A change to the journey shows within 2 seconds, with no reload and no focus moved
    Given the project "tracker18" has <entries> entries in its trail
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the project view shows the open station "Harbour gate"
    When the owner puts focus on the first "Copy path"
    And the project "tracker18" gains the open station "Lantern bridge" on the scripted journey server
    Then within 2 seconds, the project view shows the open station "Lantern bridge"
    And the page was not reloaded, and focus has not moved

    Examples:
      | entries |
      | 12      |
      | 79      |

  Scenario: A lost server leaves every part marked old, the window usable, and the reading comes back on its own
    Given the scripted journey server reads the walk as running for "tracker18"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the header reads "Walk running"
    When the scripted journey server's process exits, and it cannot be started again
    Then the header reads "Walk running", marked "old" in words
    And the project view shows the open station "Harbour gate", marked "old" in words
    And the window's title names "tracker18" and "Walk running", marked "old" in words
    When the owner presses "Copy path"
    Then "Copy path" reads "Copied"
    When the owner opens the project list from the header's project
    Then the project list opens over the project view
    And "Open the project" is not offered
    When the owner presses Escape
    Then the project list closes, and focus is back on the header's project
    When the scripted journey server can be started again
    Then "Reading again" shows, and no "old" mark is left
    And the header reads "Walk running"

  Scenario: A server that never answers counts as lost, and the window stays usable while it waits
    Given the scripted journey server reads the walk as running for "tracker18"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the header reads "Walk running"
    When the scripted journey server stops answering
    And the owner opens the project list from the header's project
    Then the project list opens over the project view
    When the owner presses Escape
    Then the project list closes, and focus is back on the header's project
    And the header reads "Walk running", marked "old" in words
    And the project view shows the open station "Harbour gate", marked "old" in words
