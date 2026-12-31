Feature: ka-desk moves the stone of a running step that changes, once, in the view that tells of its change

  When the step a running change is on changes, its stone in the scene moves once while motion
  runs, in the same view in which the word beside the change's name, or the mark on the change's
  name, first shows. A stone moves when the step at its position gives way to another, when its
  step is added, when the change in flight is replaced, or when a run name under its step changes,
  and after a lost server when its step changed while the server was lost. The movement ends
  within the 240ms the design gives a live state change, and the stone then stands at the place it
  is given. Only that stone moves: its ball stays on it and keeps hopping, the scene's other
  objects keep their places and their own recurring motion, and no colour or opacity changes. A
  view that only draws a standing mark again moves no stone.

  In these scenarios the instance's KensaiApp core holds a scripted journey server.

  Background:
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And a host instance "host" whose core/ folder holds a scripted journey server
    And the scripted journey server knows the project "tracker18"

  Scenario: A step that gives way to another moves its stone once, and nothing else in the scene takes part
    Given the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step  | run   |
      | plan  | plan  |
      | build | build |
    And the project "tracker18" has the open station "Lantern bridge", with no reached-when
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Where the project stands" shows "Change in flight: 2026-12-09_x"
    When the parts have had 2 seconds to come to rest
    And the scene's stones, gates and posts are watched in every frame
    And the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step   | run    |
      | review | review |
      | build  | build  |
    Then the stone of "review" moved once, starting in the view in which the line "plan done, review running" in "Where the project stands" first carried a mark, and came to rest within 0.4 seconds of that view, at the third place, farther than the stone of "build"
    And every stone, gate and post but the stone of "review" stood still in every frame
    And the ball on the stone of "review" stood on it in every frame
    And no colour and no opacity of the stone of "review" changed in any frame
    And every ball hopped while it was watched
    And every lantern swung while it was watched

  Scenario: A step that is added moves its new stone as it first appears, and the stone before it stays still
    Given the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step | run  |
      | plan | plan |
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Where the project stands" shows "Change in flight: 2026-12-09_x"
    When the parts have had 2 seconds to come to rest
    And the scene's stones, gates and posts are watched in every frame
    And the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step   | run    |
      | plan   | plan   |
      | review | review |
    Then the stone of "review" moved once, starting in the view in which the line "review running" in "Where the project stands" first carried a mark, and came to rest within 0.4 seconds of that view
    And every stone, gate and post but the stone of "review" stood still in every frame

  Scenario: A change in flight that is replaced moves every stone of the new change once
    Given the scripted journey server reads the change "2026-12-09_a" as running for "tracker18", waiting on
      | step  | run   |
      | plan  | plan  |
      | build | build |
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Where the project stands" shows "Change in flight: 2026-12-09_a"
    When the parts have had 2 seconds to come to rest
    And the scene's stones, gates and posts are watched in every frame
    And the scripted journey server now reads the change "2026-12-09_b" as running for "tracker18", waiting on
      | step  | run   |
      | plan  | plan  |
      | build | build |
    Then the stone of "plan" moved once, starting in the view in which the line "Change in flight: 2026-12-09_b" in "Where the project stands" first carried a mark, and came to rest within 0.4 seconds of that view, where the stone of "plan" stood before it
    And the stone of "build" moved once, starting in the view in which the line "Change in flight: 2026-12-09_b" in "Where the project stands" first carried a mark, and came to rest within 0.4 seconds of that view, where the stone of "build" stood before it

  Scenario: A run name that changes under a step moves that step's stone
    Given the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step | run   |
      | plan | run-1 |
      | plan | run-2 |
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And a screen reader is given "Identified as run-2" among the change's lines
    When the parts have had 2 seconds to come to rest
    And the scene's stones, gates and posts are watched in every frame
    And the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step | run   |
      | plan | run-1 |
      | plan | run-3 |
    Then the second stone of "plan" moved once, starting in the view in which the line "plan running" in "Where the project stands" first carried a mark, and came to rest within 0.4 seconds of that view

  Scenario: A step that changed while the server was lost moves its stone in the first view after the server answers again
    Given the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step | run  |
      | plan | plan |
    And the scripted journey server reads the walk as running for "tracker18"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Where the project stands" shows "Change in flight: 2026-12-09_x"
    When the parts have had 2 seconds to come to rest
    And the scene's stones, gates and posts are watched in every frame
    And the scripted journey server's process exits, and it cannot be started again
    Then the header reads "Walk running", marked "old" in words
    When the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step   | run    |
      | review | review |
    And the scripted journey server can be started again
    Then the stone of "review" moved once, starting in the view in which the line "plan done, review running" in "Where the project stands" first carried a mark, and came to rest within 0.4 seconds of that view, at the next place farther than the stone of "plan"

  Scenario: A standing mark drawn again moves no stone, through the same project opened again and a lost server answering again
    Given the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step | run  |
      | plan | plan |
    And the scripted journey server reads the walk as running for "tracker18"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Where the project stands" shows "Change in flight: 2026-12-09_x"
    When the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step   | run    |
      | plan   | plan   |
      | review | review |
    Then the change's drawn lines draw the one word "review running · just now"
    When the parts have had 2 seconds to come to rest
    And the scene's stones, gates and posts are watched in every frame
    And the owner opens the project "tracker18" again from the header's project with the keyboard alone
    Then the project view is the body, on the project "tracker18" of "host"
    And the change's drawn lines draw the one word "review running · just now"
    And no stone, gate or post moved while it was watched
    When the scene's stones, gates and posts are watched in every frame
    And the scripted journey server's process exits, and it cannot be started again
    Then the header reads "Walk running", marked "old" in words
    When the scripted journey server can be started again
    Then "Reading again" shows, and no "old" mark is left
    And the change's drawn lines still draw a word of a step's change, at any age
    And no stone, gate or post moved while it was watched
