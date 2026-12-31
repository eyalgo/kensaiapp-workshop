Feature: ka-desk keeps every stone still while motion is stopped, and a stone that leaves goes at once

  With "Pause motion" on, or with macOS asking for reduced motion, no stone moves: the stone of a
  step that changes stands at its place from the view that gives the word, and the step's word is
  drawn beside the change's name in Where the project stands. A stone the newer view no longer
  draws leaves at once, with no movement, and the scene draws nothing the readings do not give: no
  stone for a step that left and none for a change that ended.

  In these scenarios the instance's KensaiApp core holds a scripted journey server.

  Background:
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And a host instance "host" whose core/ folder holds a scripted journey server
    And the scripted journey server knows the project "tracker18"

  Scenario: With "Pause motion" on, the stone of a step that changes stands at its place and the word beside the change's name names the step
    Given the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step | run  |
      | plan | plan |
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Where the project stands" shows "Change in flight: 2026-12-09_x"
    When the owner presses the "Pause motion" control
    Then the "Pause motion" control reads as pressed, with "Motion paused" beside it
    When the parts have had 2 seconds to come to rest
    And the scene's stones, gates and posts are watched in every frame
    And the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step   | run    |
      | review | review |
    Then the change's drawn lines draw the one word "plan done, review running · just now"
    And the stone of "review" stood at one place in every frame it was drawn, the next place farther than the stone of "plan"
    And the stone of "plan" stood in every frame where it stood before, and is now one blue stone with no ball on it
    And no animation is running

  Scenario: A step that leaves takes its stone at once, and a change that ends takes every stone at once
    Given the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step   | run    |
      | plan   | plan   |
      | review | review |
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And a screen reader is given "Step: review" among the change's lines
    When the parts have had 2 seconds to come to rest
    And the scene's stones, gates and posts are watched in every frame
    And the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step | run  |
      | plan | plan |
    Then the stone of "review" was drawn in no frame from the first in which "Where the project stands" no longer showed "Step: review"
    And "Where the project stands" nowhere shows "Step: review"
    And no stone, gate or post moved while it was watched
    When the scene's stones, gates and posts are watched in every frame
    And the scripted journey server now reads no change as running for "tracker18"
    Then the scene drew no stone in any frame from the first in which "Where the project stands" no longer showed "Change in flight"
