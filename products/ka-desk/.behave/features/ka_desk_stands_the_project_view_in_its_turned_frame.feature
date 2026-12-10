Feature: ka-desk stands the project view's parts in two turned columns, and keeps them readable, reachable and still

  In a wide window the left column holds what waits, what is running and the seeds not yet picked,
  the right column holds where the project stands, and the trail band lies at the bottom centre.
  Both columns turn toward the centre, and the trail band does not turn. The parts are read and
  tabbed in the order they always were. In a narrow window and at 200% text no column is turned,
  the parts stand in one column, and nothing scrolls sideways. Nothing is drawn over a line or a
  focused control, and no part moves with the pointer. With reduced motion on, nothing moves at all.

  In these scenarios the instance's KensaiApp core holds a scripted journey server. A wide window
  is 1440 by 900 CSS pixels, and a narrow one is 320 CSS pixels wide.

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

  Scenario: In a wide window, the parts stand in two columns with the trail band at the bottom centre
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
    And "Where the project stands" stands right of the window's centre
    And "Walked so far" lies between the two columns, centred in the window within 1 CSS pixel, with its top below the window's middle

  Scenario: In a wide window, both columns turn toward the centre and the trail band does not turn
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
    And these parts are turned about a vertical axis to face left, toward the window's centre
      | part                     |
      | Where the project stands |
    And "Walked so far" is not turned
    And no part's text is mirrored

  Scenario: The parts are read and tabbed in the order they always were
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the project view shows the path of the change walk's state file, with "Copy path"
    And the project view shows the open station "Walk it"
    And the project view shows 79 as the trail's count of stations
    And the parts' headings come in this order on the page
      | part                     |
      | What waits on you        |
      | Running now              |
      | Where the project stands |
      | Seeds not yet picked     |
      | Walked so far            |
    And pressing Tab through the project view reaches the parts' controls in that order

  Scenario: In a wide window, the first three parts lie wholly inside it with 79 trail stations and 28 seeds on disk
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the project view shows the path of the change walk's state file, with "Copy path"
    And the project view shows the open station "Walk it"
    And the project view shows 79 as the trail's count of stations
    And these parts each lie wholly inside the window, and the screen has not been scrolled
      | part                     |
      | What waits on you        |
      | Running now              |
      | Where the project stands |

  Scenario: In a wide window, nothing is drawn over a line or a focused control
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the project view shows the path of the change walk's state file, with "Copy path"
    And the project view shows the open station "Walk it"
    And the project view shows 79 as the trail's count of stations
    And no part's line or control has anything drawn over it
    And each control Tab reaches lies wholly inside the window, with nothing drawn over it

  Scenario: In a narrow window, the parts stand flat in one column and nothing scrolls sideways
    When ka-desk is opened in a window 320 CSS pixels wide
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the project view shows the path of the change walk's state file, with "Copy path"
    And the project view shows the open station "Walk it"
    And the project view shows 79 as the trail's count of stations
    And no part is drawn with a 3D turn
    And the parts stand in one column, one above the next in this order
      | part                     |
      | What waits on you        |
      | Running now              |
      | Where the project stands |
      | Seeds not yet picked     |
      | Walked so far            |
    And the screen does not scroll horizontally
    And every line and control of the parts lies inside the window's width, uncut
    And each control Tab reaches lies wholly inside the window, with nothing drawn over it

  Scenario: At 200% text in a wide window, the parts stand flat in one column and nothing scrolls sideways
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the project view shows the path of the change walk's state file, with "Copy path"
    And the project view shows the open station "Walk it"
    And the project view shows 79 as the trail's count of stations
    When the owner sets the text size to 200%
    Then no part is drawn with a 3D turn
    And the parts stand in one column, one above the next in this order
      | part                     |
      | What waits on you        |
      | Running now              |
      | Where the project stands |
      | Seeds not yet picked     |
      | Walked so far            |
    And the screen does not scroll horizontally
    And every line and control of the parts lies inside the window's width, uncut
    And each control Tab reaches lies wholly inside the window, with nothing drawn over it

  Scenario: At 200% text in a narrow window, the parts stand flat in one column and nothing scrolls sideways
    When ka-desk is opened in a window 320 CSS pixels wide
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the project view shows the path of the change walk's state file, with "Copy path"
    And the project view shows the open station "Walk it"
    And the project view shows 79 as the trail's count of stations
    When the owner sets the text size to 200%
    Then no part is drawn with a 3D turn
    And the parts stand in one column, one above the next in this order
      | part                     |
      | What waits on you        |
      | Running now              |
      | Where the project stands |
      | Seeds not yet picked     |
      | Walked so far            |
    And the screen does not scroll horizontally
    And every line and control of the parts lies inside the window's width, uncut
    And each control Tab reaches lies wholly inside the window, with nothing drawn over it

  Scenario: No part of the project view follows the pointer
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the project view shows the path of the change walk's state file, with "Copy path"
    And the project view shows the open station "Walk it"
    And the project view shows 79 as the trail's count of stations
    When the parts have had 2 seconds to come to rest
    And the owner moves the pointer across the whole window
    Then no part has moved since the pointer started moving

  Scenario: With reduced motion on, nothing moves on the project view either
    When ka-desk is opened with reduced motion in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the project view shows the path of the change walk's state file, with "Copy path"
    And the project view shows the open station "Walk it"
    And the project view shows 79 as the trail's count of stations
    When the owner moves the pointer across the whole window
    Then no element has a CSS animation or a CSS transition
    And no animation is running
    And no part has moved since the pointer started moving
