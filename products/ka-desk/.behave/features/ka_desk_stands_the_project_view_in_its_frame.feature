Feature: ka-desk stands the project view's parts in two straight columns, and keeps them readable, reachable and still

  In a wide window the left column holds what waits and the seeds not yet picked, the right column
  holds where the project stands, and the trail band lies at the bottom centre.
  Both columns stand at the window's outer edges with the landscape between them. The parts are
  read and tabbed in the order they always were. Below 960 CSS pixels wide and at 200% text the
  parts stand in one column, each facing straight out of the window, and nothing scrolls sideways.
  Nothing is drawn over a line or a focused control, and no part moves with the pointer. With
  reduced motion on, nothing moves at all.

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

  Scenario: In a wide window, the parts stand in two columns at the window's outer edges with the trail band at the bottom centre, at 1440 and at 960 pixels wide
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the project view shows the path of the change walk's state file, with "Copy path"
    And the project view shows the open station "Walk it"
    And the project view shows 79 as the trail's count of stations
    And these parts stand left of the window's centre, one above the next in this order
      | part                 |
      | What waits on you    |
      | Seeds not yet picked |
    And the left column's parts have their left edges level within 0.5 CSS pixel
    And "Where the project stands" stands right of the window's centre
    And "Where the project stands" stands at the window's right edge with the same margin as "What waits on you" at its left edge, within 1 CSS pixel
    And the gap between the two columns is wider than the left column's margin from the window's left edge
    And "Walked so far" lies between the two columns, centred in the window within 1 CSS pixel, with its top below the window's middle
    When the window is made 960 by 900 CSS pixels
    Then these parts stand left of the window's centre, one above the next in this order
      | part                 |
      | What waits on you    |
      | Seeds not yet picked |
    And the left column's parts have their left edges level within 0.5 CSS pixel
    And "Where the project stands" stands right of the window's centre
    And "Where the project stands" stands at the window's right edge with the same margin as "What waits on you" at its left edge, within 1 CSS pixel
    And the gap between the two columns is wider than the left column's margin from the window's left edge
    And "Walked so far" lies between the two columns, centred in the window within 1 CSS pixel, with its top below the window's middle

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
      | Where the project stands |
      | Seeds not yet picked     |
      | Walked so far            |
    And pressing Tab through the project view reaches the controls of these lines in this order, and no other control of a part
      | part                     | line                                              |
      | Where the project stands | Open station: Walk it                             |
      | Where the project stands | The change's state can't be shown from this file: |
      | Where the project stands | Picked seed: look-and-read                        |

  Scenario: In a wide window, what waits and where the project stands, with the open station and the change in flight, lie wholly inside it with 79 trail stations and 28 seeds on disk
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the project view shows the path of the change walk's state file, with "Copy path"
    And the project view shows the open station "Walk it"
    And the project view shows 79 as the trail's count of stations
    And these parts each lie wholly inside the window, and the screen has not been scrolled
      | part                     |
      | What waits on you        |
      | Where the project stands |
    And the line "Open station: Walk it" in "Where the project stands" lies wholly inside the window, and the screen has not been scrolled
    And the line "The change's state can't be shown from this file:" in "Where the project stands" lies wholly inside the window, and the screen has not been scrolled

  Scenario: In a wide window, nothing is drawn over a line or a focused control
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the project view shows the path of the change walk's state file, with "Copy path"
    And the project view shows the open station "Walk it"
    And the project view shows 79 as the trail's count of stations
    And no part's line or control has anything drawn over it
    And each control Tab reaches lies wholly inside the window, with nothing drawn over it

  Scenario: Just below 960 pixels wide, the parts stand straight in one column and nothing scrolls sideways
    When ka-desk is opened in a window 959 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the project view shows the path of the change walk's state file, with "Copy path"
    And the project view shows the open station "Walk it"
    And the project view shows 79 as the trail's count of stations
    And every part faces straight out of the window, leaning sideways and up or down by less than 0.001
    And the parts stand in one column, one above the next in this order
      | part                     |
      | What waits on you        |
      | Where the project stands |
      | Seeds not yet picked     |
      | Walked so far            |
    And the screen does not scroll horizontally

  Scenario: In a narrow window, the parts stand straight in one column and nothing scrolls sideways
    When ka-desk is opened in a window 320 CSS pixels wide
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the project view shows the path of the change walk's state file, with "Copy path"
    And the project view shows the open station "Walk it"
    And the project view shows 79 as the trail's count of stations
    And every part faces straight out of the window, leaning sideways and up or down by less than 0.001
    And the parts stand in one column, one above the next in this order
      | part                     |
      | What waits on you        |
      | Where the project stands |
      | Seeds not yet picked     |
      | Walked so far            |
    And the screen does not scroll horizontally
    And every line and control of the parts lies inside the window's width, uncut
    And each control Tab reaches lies wholly inside the window, with nothing drawn over it

  Scenario: At 200% text in a wide window, the parts stand straight in one column and nothing scrolls sideways
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the project view shows the path of the change walk's state file, with "Copy path"
    And the project view shows the open station "Walk it"
    And the project view shows 79 as the trail's count of stations
    When the owner sets the text size to 200%
    Then every part faces straight out of the window, leaning sideways and up or down by less than 0.001
    And the parts stand in one column, one above the next in this order
      | part                     |
      | What waits on you        |
      | Where the project stands |
      | Seeds not yet picked     |
      | Walked so far            |
    And the screen does not scroll horizontally
    And every line and control of the parts lies inside the window's width, uncut
    And each control Tab reaches lies wholly inside the window, with nothing drawn over it

  Scenario: At 200% text in a narrow window, the parts stand straight in one column and nothing scrolls sideways
    When ka-desk is opened in a window 320 CSS pixels wide
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the project view shows the path of the change walk's state file, with "Copy path"
    And the project view shows the open station "Walk it"
    And the project view shows 79 as the trail's count of stations
    When the owner sets the text size to 200%
    Then every part faces straight out of the window, leaning sideways and up or down by less than 0.001
    And the parts stand in one column, one above the next in this order
      | part                     |
      | What waits on you        |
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
