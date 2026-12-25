Feature: ka-desk keeps the scene over every edge of the window, however far it turns toward the pointer

  The scene turns toward the pointer, up to 7 degrees on either axis. At rest and at every turn it
  can take, the scene covers the whole window: at every point of the window's four edges what shows
  is the scene, its sky, sun, rays, horizon or water, and never the page's own ground behind it.
  The fullest turns are the ones toward the window's four corners, with both axes at their limit.

  In these scenarios the instance's KensaiApp core holds a scripted journey server. A wide window
  is 1440 by 900 CSS pixels, and a narrow one 320 by 700.

  Background:
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And a host instance "host" whose core/ folder holds a scripted journey server
    And the scripted journey server knows the project "tracker18"
    And the scripted journey server reads the change "2026-12-09_first" as running for "tracker18", waiting on
      | step   | run    |
      | plan   | plan   |
      | review | review |
    And the project "tracker18" has the open station "Walk it", with no reached-when
    And ka-desk has been opened, has listed the folder "host" and has been quit

  Scenario: In a wide window, the scene covers every edge of the window at rest and turned as far as it goes toward each corner
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the project view shows "2026-12-09_first"
    When the parts have had 2 seconds to come to rest
    And the owner rests the pointer at the window's centre, and the scene has had 1 second to settle unturned
    Then the scene covers every point of the window's four edges, and the page's own ground shows at none
    When the owner moves the pointer to the window's bottom-left corner, and the turn has had 1 second to settle
    Then the scene covers every point of the window's four edges, and the page's own ground shows at none
    When the owner moves the pointer to the window's top-left corner, and the turn has had 1 second to settle
    Then the scene covers every point of the window's four edges, and the page's own ground shows at none
    When the owner moves the pointer to the window's top-right corner, and the turn has had 1 second to settle
    Then the scene covers every point of the window's four edges, and the page's own ground shows at none
    When the owner moves the pointer to the window's bottom-right corner, and the turn has had 1 second to settle
    Then the scene covers every point of the window's four edges, and the page's own ground shows at none

  Scenario: In a narrow window, the scene covers every edge of the window at rest and turned as far as it goes toward each corner
    When ka-desk is opened in a window 320 by 700 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the project view shows "2026-12-09_first"
    When the parts have had 2 seconds to come to rest
    And the owner rests the pointer at the window's centre, and the scene has had 1 second to settle unturned
    Then the scene covers every point of the window's four edges, and the page's own ground shows at none
    When the owner moves the pointer to the window's bottom-left corner, and the turn has had 1 second to settle
    Then the scene covers every point of the window's four edges, and the page's own ground shows at none
    When the owner moves the pointer to the window's top-left corner, and the turn has had 1 second to settle
    Then the scene covers every point of the window's four edges, and the page's own ground shows at none
    When the owner moves the pointer to the window's top-right corner, and the turn has had 1 second to settle
    Then the scene covers every point of the window's four edges, and the page's own ground shows at none
    When the owner moves the pointer to the window's bottom-right corner, and the turn has had 1 second to settle
    Then the scene covers every point of the window's four edges, and the page's own ground shows at none
