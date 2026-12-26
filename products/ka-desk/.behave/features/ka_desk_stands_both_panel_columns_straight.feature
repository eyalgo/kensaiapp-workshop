Feature: ka-desk stands both panel columns straight, facing out of the window at every window width

  In a wide window the left column holds what waits on you, what is running now and the seeds not
  yet picked, and the right column holds where the project stands. No part of either column turns,
  left or right, and none tilts up or down: each part's face points straight out of the window, as
  the trail band's does. A part faces straight out when its face leans sideways by less than 0.001
  and up or down by less than 0.001, measured once every transform the browser computes for it and
  for each element around it is applied. The right part keeps its place at the window's right
  edge, with the same margin as the left column at the left edge, and no part's text is mirrored.
  Only the scene behind the parts turns.

  In these scenarios the instance's KensaiApp core holds a scripted journey server. The two wide
  windows are 1440 by 900 and 960 by 900 CSS pixels.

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

  Scenario: In a wide window, each part of the left column faces straight out of the window, at 1440 and at 960 pixels wide
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the project view shows the path of the change walk's state file, with "Copy path"
    And the project view shows the open station "Walk it"
    And the project view shows 79 as the trail's count of stations
    And these parts stand left of the window's centre, one above the next in this order
      | part                 |
      | What waits on you    |
      | Running now          |
      | Seeds not yet picked |
    And these parts each face straight out of the window, leaning sideways and up or down by less than 0.001
      | part                 |
      | What waits on you    |
      | Running now          |
      | Seeds not yet picked |
    When the window is made 960 by 900 CSS pixels
    Then these parts stand left of the window's centre, one above the next in this order
      | part                 |
      | What waits on you    |
      | Running now          |
      | Seeds not yet picked |
    And "Where the project stands" stands right of the window's centre
    And these parts each face straight out of the window, leaning sideways and up or down by less than 0.001
      | part                 |
      | What waits on you    |
      | Running now          |
      | Seeds not yet picked |

  Scenario: In a wide window, the right part and the trail band face straight out, no part tilts up or down or is mirrored, and the margins match, at 1440 and at 960 pixels wide
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the project view shows the path of the change walk's state file, with "Copy path"
    And the project view shows the open station "Walk it"
    And the project view shows 79 as the trail's count of stations
    And these parts each face straight out of the window, leaning sideways and up or down by less than 0.001
      | part                     |
      | Where the project stands |
      | Walked so far            |
    And every part leans up or down by less than 0.001
    And no part's text is mirrored
    And "Where the project stands" stands at the window's right edge with the same margin as "What waits on you" at its left edge, within 1 CSS pixel
    When the window is made 960 by 900 CSS pixels
    Then these parts each face straight out of the window, leaning sideways and up or down by less than 0.001
      | part                     |
      | Where the project stands |
      | Walked so far            |
    And every part leans up or down by less than 0.001
    And no part's text is mirrored
    And "Where the project stands" stands at the window's right edge with the same margin as "What waits on you" at its left edge, within 1 CSS pixel
