Feature: ka-desk opens a project the owner names, on read_journey's answer alone

  Under an instance with a usable core, the project list offers a "Project name" field and "Open
  the project". The control is offered only while the field holds a character other than a space,
  and Enter does what it does. The project opens on read_journey's answer for the name as typed,
  and on nothing else. A refusal shows under the instance in the server's own words, with the name
  kept and focus in the field. A refused name, or an answer that cannot be used, opens nothing and
  changes nothing in the setting.

  In these scenarios the instance's KensaiApp core holds a scripted journey server, and the test
  build's fake folder chooser answers for the owner.

  Background:
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And a host instance "host" whose core/ folder holds a scripted journey server
    And the scripted journey server knows the project "tracker18"

  Scenario: The list offers an empty "Project name" field with focus in it, and "Open the project" only once it holds a name
    When ka-desk is opened
    And the owner presses "Choose an instance folder…" and chooses the folder "host"
    Then the body is the project list, showing "host" by its folder's name and full path
    And the project list shows an empty "Project name" field, with focus in it
    And "Open the project" is not offered
    When the owner types "   " into the "Project name" field
    Then "Open the project" is not offered
    When the owner presses Enter in the "Project name" field
    Then the scripted journey server was asked to read no project
    When the owner types "tracker18" into the "Project name" field
    Then "Open the project" is offered

  Scenario: Enter opens the named project on read_journey's answer, and the setting keeps it
    Given the scripted journey server takes 1.5 seconds to answer read_journey for "tracker18"
    When ka-desk is opened
    And the owner presses "Choose an instance folder…" and chooses the folder "host"
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then while "tracker18" is being read, the project list names it
    And the project view is the body, on the project "tracker18" of "host"
    And focus is inside the project view, not on the page itself
    And the settings file's last-open selection is "tracker18" of "host"

  Scenario: A refusal shows in the server's own words, keeps the name, and changes nothing in the setting
    Given the scripted journey server refuses read_journey for "trakcer18" with "No journey folder for project 'trakcer18' under this instance. Check the name against the folders in system/projects/."
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "trakcer18" into the "Project name" field and presses Enter
    Then the refusal "No journey folder for project 'trakcer18' under this instance. Check the name against the folders in system/projects/." shows under the instance as text, and is announced
    And the "Project name" field holds "trakcer18", with focus in it
    And "host" is not marked "Missing"
    And the screen nowhere says "no journey yet"
    And the settings file is byte for byte as it was
    And the log names the project "trakcer18", and no log line holds the words "No journey folder for project 'trakcer18' under this instance."

  Scenario: While read_journey refuses a name, what the other two readings answer for it shows nowhere
    Given the scripted journey server refuses read_journey for "ghost" with "No journey folder for project 'ghost' under this instance."
    And the scripted journey server reads the change "2026-12-09_ghost-change" as running for "ghost", waiting on
      | step  | run   |
      | specs | specs |
    And the scripted journey server reads the walk as running for "ghost"
    When ka-desk is opened
    And the owner presses "Choose an instance folder…" and chooses the folder "host"
    And the owner types "ghost" into the "Project name" field and presses Enter
    Then the refusal "No journey folder for project 'ghost' under this instance." shows under the instance as text, and is announced
    And after 4 seconds, the screen still nowhere shows "2026-12-09_ghost-change" or "Walk running"

  Scenario: When a second name is opened while the first is read, only the second opens
    Given the scripted journey server knows the project "alpha"
    And the scripted journey server knows the project "beta"
    And the scripted journey server takes 1.5 seconds to answer read_journey for "alpha"
    When ka-desk is opened
    And the owner presses "Choose an instance folder…" and chooses the folder "host"
    And the owner types "alpha" into the "Project name" field and presses Enter
    And the owner types "beta" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "beta" of "host"
    And after 3 seconds, the project view is still on "beta", and "alpha" shows nowhere

  Scenario: Removing the instance while its project is being read opens nothing
    Given the scripted journey server takes 2.5 seconds to answer read_journey for "tracker18"
    When ka-desk is opened
    And the owner presses "Choose an instance folder…" and chooses the folder "host"
    And the owner types "tracker18" into the "Project name" field and presses Enter
    And the owner presses "Remove from the list"
    Then a confirmation opens in place, with focus on the choice that keeps the instance
    When the owner confirms the removal
    Then the body is the first-use screen
    And after 4 seconds, the body is still the first-use screen

  Scenario: An instance whose folder is gone shows no "Project name" field
    Given ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    Then the project list shows an empty "Project name" field, with focus in it
    When ka-desk is quit
    And the folder "host" is deleted
    And ka-desk is opened
    Then "host" is marked "Missing" in words, and offers "Remove from the list"
    And the project list shows no "Project name" field

  Scenario: While the journey server cannot be reached, "Open the project" is withdrawn and the name kept
    Given ka-desk has been opened, has listed the folder "host" and has been quit
    And the scripted journey server cannot be started
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field
    Then "Open the project" is not offered
    And the "Project name" field holds "tracker18"
    And "Remove from the list" is offered
    And the scripted journey server was asked to read no project

  Scenario: While the journey server does not offer read_journey, "Open the project" is withdrawn and the name kept
    Given the scripted journey server lists only read_change_step and read_walk_states
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field
    Then "Open the project" is not offered
    And the "Project name" field holds "tracker18"
    And "Remove from the list" is offered

  Scenario Outline: An answer to the opening that cannot be used opens nothing, keeps the name, and is logged
    Given the scripted journey server answers read_journey for "tracker18" with <answer>
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then no project opens, and the "Project name" field holds "tracker18", with focus in it
    And the settings file is byte for byte as it was
    And the log names the project "tracker18"

    Examples:
      | answer                                  |
      | a line that is not JSON                 |
      | an answer that lacks open_stations      |
      | an answer whose seed_picked is a string |

  Scenario: Escape changes nothing while the project list is the body
    Given ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    Then the body is the project list, showing "host" by its folder's name and full path
    When the owner presses Escape
    Then the body is the project list, showing "host" by its folder's name and full path
