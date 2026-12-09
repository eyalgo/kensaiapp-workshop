Feature: ka-desk returns to the last project it opened, and switches from the header

  Opening a project sets the setting's last-open selection to that instance and name. When ka-desk
  opens again, it reads that project with no press, and opens it on read_journey's answer. When
  the server refuses it, the project list is the body, with the refusal under the instance and the
  field empty, and the selection stays in the setting. While the server cannot be reached, ka-desk
  keeps trying, and opens the project within 2 seconds of the server answering. On the project
  view, the header's project opens the project list over it, and Escape closes it.

  Background:
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And a host instance "host" whose core/ folder holds a scripted journey server
    And the scripted journey server knows the project "tracker18"

  Scenario: Reopening ka-desk opens the last project with no press
    Given ka-desk has opened the project "tracker18" of "host" and has been quit
    When ka-desk is opened
    Then the project view is the body, on the project "tracker18" of "host"
    And the settings file's last-open selection is "tracker18" of "host"

  Scenario: When the server refuses the last project on reopening, the list is the body with the refusal and an empty field
    Given ka-desk has opened the project "tracker18" of "host" and has been quit
    And the scripted journey server refuses read_journey for "tracker18" with "No journey folder for project 'tracker18' under this instance."
    When ka-desk is opened
    Then the body is the project list, showing "host" by its folder's name and full path
    And the refusal "No journey folder for project 'tracker18' under this instance." shows under the instance as text, and is announced
    And the "Project name" field is empty, with focus in it
    And the settings file's last-open selection is "tracker18" of "host"

  Scenario: While the server cannot be reached on reopening, ka-desk keeps trying, and opens the project within 2 seconds of it answering
    Given ka-desk has opened the project "tracker18" of "host" and has been quit
    And the scripted journey server cannot be started
    When ka-desk is opened
    Then the body is the project list, showing "host" by its folder's name and full path
    And after 3 seconds, the body is still the project list
    When the scripted journey server can be started again
    Then within 2 seconds, the project view is the body, on the project "tracker18" of "host"

  Scenario: The header's project opens the list over the project view, and Escape returns to it
    Given ka-desk has opened the project "tracker18" of "host" and has been quit
    When ka-desk is opened
    Then the project view is the body, on the project "tracker18" of "host"
    When the owner opens the project list from the header's project
    Then the project list opens below the header, over the project view, with focus on the line that names "tracker18" as open now
    And the window's title is as it was before the list opened
    When the owner presses Escape
    Then the project list closes, and focus is back on the header's project

  Scenario: Removing the instance whose project is open closes the project
    Given ka-desk has opened the project "tracker18" of "host" and has been quit
    When ka-desk is opened
    Then the project view is the body, on the project "tracker18" of "host"
    When the owner opens the project list from the header's project
    And the owner presses "Remove from the list"
    Then a confirmation opens in place, with focus on the choice that keeps the instance
    When the owner confirms the removal
    Then the body is the first-use screen
    And after 3 seconds, the body is still the first-use screen
