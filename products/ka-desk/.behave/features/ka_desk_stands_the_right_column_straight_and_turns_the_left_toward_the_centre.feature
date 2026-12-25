Feature: ka-desk stands the right column straight, and keeps the left column turned toward the centre

  In a wide window the left column's three parts turn about a vertical axis to face the window's
  centre, as they always have. The right column's part, where the project stands, has no turn at
  any window width: its face points straight out of the window, as the trail band's does, and it
  keeps its place at the window's right edge, with the same margin as the left column at the left
  edge. No part's text is mirrored.

  In these scenarios the instance's KensaiApp core holds a scripted journey server. A wide window
  is 1440 by 900 CSS pixels.

  Background:
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And a host instance "host" whose core/ folder holds a scripted journey server
    And the scripted journey server knows the project "tracker18"
    And the scripted journey server reads the change walk's state for "tracker18" as "unreadable"
    And the project "tracker18" has the open station "Walk it", with no reached-when
    And the project "tracker18" has a picked seed "look-and-read" whose stations are
      | station      | ticked |
      | Route cut    | yes    |
      | Walk it      | no     |
      | Harbour gate | no     |
    And the project "tracker18" has 79 entries in its trail
    And the project "tracker18" has 28 seeds not yet picked on its disk
    And ka-desk has been opened, has listed the folder "host" and has been quit

  Scenario: In a wide window, the left column turns toward the centre, the right column faces straight out, and the trail band does not turn
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the project view shows the path of the change walk's state file, with "Copy path"
    And the project view shows the open station "Walk it"
    And the project view shows 79 as the trail's count of stations
    And these parts are turned about a vertical axis to face right, toward the window's centre
      | part                 |
      | What waits on you    |
      | Running now          |
      | Seeds not yet picked |
    And "Where the project stands" faces straight out of the window, leaning sideways by no more than 0.001
    And "Where the project stands" stands at the window's right edge with the same margin as "What waits on you" at its left edge, within 1 CSS pixel
    And "Walked so far" is not turned
    And no part's text is mirrored
    When the window is made 960 by 900 CSS pixels
    Then "Where the project stands" faces straight out of the window, leaning sideways by no more than 0.001
    And no part's text is mirrored
