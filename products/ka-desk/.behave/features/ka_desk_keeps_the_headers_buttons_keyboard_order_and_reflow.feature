Feature: ka-desk keeps the header's buttons, their keyboard order and the header's reflow as they are

  The instance, the project and "Pause motion" are ordinary buttons: paper, ink words, an ink
  outline, 9px corners, at least 44 by 44 CSS pixels and a hard 3px ink shadow. Hovered, a button
  takes the finish colour; held pressed, it moves 2px down and right and its shadow drops to 1px;
  pressing the project opens the project list. Tab reaches the instance, then the project, then
  "Pause motion", the header's last control. In a narrow window and at 200% text, nothing scrolls
  sideways and every word and control of the header lies inside the window's width, uncut.

  In these scenarios the instance's KensaiApp core holds a scripted journey server. A wide window
  is 1440 by 900 CSS pixels, and a narrow one 320 by 700.

  Background:
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And a host instance "host" whose core/ folder holds a scripted journey server
    And the scripted journey server knows the project "tracker18"
    And the project "tracker18" has the open station "Walk it", with no reached-when
    And ka-desk has been opened, has listed the folder "host" and has been quit

  Scenario: The instance, the project and "Pause motion" stay ordinary buttons, and pressing the project opens the project list
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the instance button "host", the project button "tracker18" and the "Pause motion" control are each a paper button with ink words, the ink outline, 9px corners, at least 44 by 44 CSS pixels and a hard 3px ink shadow
    When the pointer rests on the project button "tracker18"
    Then the project button "tracker18" takes the finish ground with ink words
    When the owner holds the project button "tracker18" pressed
    Then the project button "tracker18" moves 2px down and right and its shadow drops to 1px
    When the owner releases it
    Then the project list opens over the project view

  Scenario: Tab reaches the instance, then the project, then "Pause motion", the header's last control
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the project view shows the open station "Walk it"
    And pressing Tab through the whole page reaches the header's controls in this order, the last of them the header's last control
      | control      |
      | host         |
      | tracker18    |
      | Pause motion |

  Scenario: In a narrow window and at 200% text, nothing scrolls sideways and every word and control of the header lies inside the window, uncut
    When ka-desk is opened in a window 320 by 700 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the screen does not scroll horizontally
    And every word and control of the header lies inside the window's width, uncut
    When the owner sets the text size to 200%
    Then the screen does not scroll horizontally
    And every word and control of the header lies inside the window's width, uncut
