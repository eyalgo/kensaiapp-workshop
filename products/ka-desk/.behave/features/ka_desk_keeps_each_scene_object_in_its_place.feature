Feature: Each object of the scene keeps its place when another appears or goes

  An object's place in the scene depends only on its kind and its position among the objects of
  that kind, so a stone, gate or post that appears or goes moves no other object. The stones lie
  nearest first, each farther than the one before, and the gate and the posts stand at the
  approved reference's places toward the horizon; every stone stands nearer than every gate and
  every gate nearer than every post, each object's foot on the water. The two nearest stones and
  their balls stay clear of the parts, the header and the trail band.

  In these scenarios the instance's KensaiApp core holds a scripted journey server. A wide window
  is 1440 by 900 CSS pixels.

  Background:
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And a host instance "host" whose core/ folder holds a scripted journey server
    And the scripted journey server knows the project "tracker18"

  Scenario: Stones that appear move neither the gate nor the post
    Given the scripted journey server reads the change walk's state for "tracker18" as "ended"
    And the project "tracker18" has the open station "Walk it", with no reached-when
    And the project "tracker18" has a picked seed "look-and-read" whose stations are
      | station      | ticked |
      | Walk it      | no     |
      | Harbour gate | no     |
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the scene draws these posts, from near to far
      | name         |
      | Harbour gate |
    And the scene draws no stone
    When the scene's stones, gates and posts are noted where they stand
    And the scripted journey server now reads the change "2026-12-09_first" as running for "tracker18", waiting on
      | step   | run    |
      | plan   | plan   |
      | review | review |
    Then the scene draws these stones, from near to far
      | name   |
      | plan   |
      | review |
    And every stone, gate and post noted that the scene still draws stands where it stood, within 1 CSS pixel

  Scenario: The farthest post going moves none of the others
    Given the project "tracker18" has the open station "Walk it", with no reached-when
    And the project "tracker18" has a picked seed "look-and-read" with 3 stations still ahead, named "Post 1" onward
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the scene draws these posts, from near to far
      | name   |
      | Post 1 |
      | Post 2 |
      | Post 3 |
    When the scene's stones, gates and posts are noted where they stand
    And the seed's station "Post 3" is ticked on the scripted journey server for "tracker18"
    Then the scene draws these posts, from near to far
      | name   |
      | Post 1 |
      | Post 2 |
    And every stone, gate and post noted that the scene still draws stands where it stood, within 1 CSS pixel

  Scenario: Forty posts past one gate each stand strictly farther than the one before, every foot on the water below the horizon
    Given the project "tracker18" has the open station "Walk it", with no reached-when
    And the project "tracker18" has a picked seed "look-and-read" with 40 stations still ahead, named "Post 1" onward
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the scene draws the 40 posts "Post 1" onward, each strictly farther than the one before it, its bottom edge strictly higher
    And every post the scene draws is farther than every gate it draws
    And every stone stands nearer than every gate, and every object's foot lies on the water below the horizon

  Scenario: With seventeen stones on the water, the gate and four posts stand at the reference's places
    Given the scripted journey server reads the change "2026-12-09_first" as running for "tracker18", waiting on 17 steps named "Step 1" onward
    And the project "tracker18" has the open station "Walk it", with no reached-when
    And the project "tracker18" has a picked seed "look-and-read" with 4 stations still ahead, named "Post 1" onward
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened with reduced motion in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the gate and the first 4 posts stand on the water plane within 3% of its width and depth of the reference's places, after one shift shared by all

  Scenario: The two nearest stones and the running ball, through its whole hop, stay clear of the parts, the header and the trail band in both wide windows
    Given the scripted journey server reads the change "2026-12-09_first" as running for "tracker18", waiting on
      | step   | run    |
      | plan   | plan   |
      | review | review |
    And the project "tracker18" has the open station "Walk it", with no reached-when
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the scene draws these stones, from near to far
      | name   |
      | plan   |
      | review |
    And the stones of "plan" and "review" and every ball on them, through its whole hop, lie wholly inside the window and clear of every part of the project view and of the header
    When ka-desk is quit
    And ka-desk is opened in a window 1280 by 800 CSS pixels
    Then the project view is the body, on the project "tracker18" of "host"
    And the scene draws these stones, from near to far
      | name   |
      | plan   |
      | review |
    And "Where the project stands" shows "Change in flight: 2026-12-09_first"
    And the stones of "plan" and "review" and every ball on them, through its whole hop, lie wholly inside the window and clear of every part of the project view and of the header, but "Where the project stands" may cover at most the top 16 CSS pixels of the stone "review"
