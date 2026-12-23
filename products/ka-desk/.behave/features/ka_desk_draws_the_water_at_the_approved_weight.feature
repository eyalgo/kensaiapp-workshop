Feature: The water lines are drawn at the approved weight, and the sea reaches the window's lower and right edges

  The water lines are 2px strokes, one every 46px on the water plane before its tilt, travelling
  forward 46px every 9 seconds without end. Below the horizon every point of the scene is water, or
  something drawn on it, out to the window's bottom and right edges, at every window size and at
  every scroll position of the page.

  In these scenarios the instance's KensaiApp core holds a scripted journey server. A wide window
  is 1440 by 900 CSS pixels.

  Background:
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And a host instance "host" whose core/ folder holds a scripted journey server
    And the scripted journey server knows the project "tracker18"
    And the project "tracker18" has the open station "Walk it", with no reached-when
    And ka-desk has been opened, has listed the folder "host" and has been quit

  Scenario: The water lines are 2px strokes, 46px apart, travelling 46px every 9 seconds
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the scene draws these gates, from near to far
      | name    |
      | Walk it |
    And on the water plane drawn untilted, the water lines are 2px strokes, one every 46px
    And the water lines travel forward 46px every 9 seconds, linearly and without end

  Scenario: The sea reaches the window's bottom and right edges in both wide windows, at the page's top and scrolled to its end
    Given the scripted journey server reads the change "2026-12-09_first" as running for "tracker18", waiting on
      | step   | run    |
      | plan   | plan   |
      | review | review |
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the scene draws these gates, from near to far
      | name    |
      | Walk it |
    And below the horizon, the window's bottom edge and its right edge show water or what stands on it, at every point
    When the page is scrolled to its end
    Then below the horizon, the window's bottom edge and its right edge show water or what stands on it, at every point
    When ka-desk is quit
    And ka-desk is opened in a window 1280 by 800 CSS pixels
    Then the project view is the body, on the project "tracker18" of "host"
    And the scene draws these gates, from near to far
      | name    |
      | Walk it |
    When the page is scrolled to its top
    Then below the horizon, the window's bottom edge and its right edge show water or what stands on it, at every point
    When the page is scrolled to its end
    Then below the horizon, the window's bottom edge and its right edge show water or what stands on it, at every point
