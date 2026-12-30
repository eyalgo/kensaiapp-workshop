Feature: The scene draws the approved gate with its name plate, the approved post, and the running stone light with its ball

  Each open station's gate stands on the water as the approved gate: two ink legs, a blue top beam
  with an ink outline, and two yellow lanterns with ink outlines hanging below it. Between its legs,
  below its lanterns, it carries one opaque plate with the station's whole name, the only words the
  scene shows besides each stone's own. Each station still ahead is the approved post: a thin ink
  post with a light square cap.
  A stone the view marks running lies flat on the water, light with an ink outline, and its blue
  ball stands on it; the shapes that carry a step's state hold 3 to 1 against what lies next to them.

  In these scenarios the instance's KensaiApp core holds a scripted journey server. A wide window
  is 1440 by 900 CSS pixels.

  Background:
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And a host instance "host" whose core/ folder holds a scripted journey server
    And the scripted journey server knows the project "tracker18"

  Scenario: A running stone lies flat on the water, light with an unbroken ink outline, never dark
    Given the scripted journey server reads the change "2026-12-09_first" as running for "tracker18", waiting on
      | step   | run    |
      | plan   | plan   |
      | review | review |
    And the project "tracker18" has the open station "Walk it", with no reached-when
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened with reduced motion in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the scene draws these stones, from near to far
      | name   |
      | plan   |
      | review |
    And every stone lies flat on the water plane, light-filled with an unbroken ink outline, and none is filled ink

  Scenario: The ball on a running stone is blue with a 3px ink outline
    Given the scripted journey server reads the change "2026-12-09_first" as running for "tracker18", waiting on
      | step | run  |
      | plan | plan |
    And the project "tracker18" has the open station "Walk it", with no reached-when
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened with reduced motion in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the scene draws these stones, from near to far
      | name |
      | plan |
    And every ball is blue with a 3px ink outline, and stands on its stone

  Scenario: The open station's gate has ink legs, a blue beam and yellow lanterns hanging one toward each leg
    Given the project "tracker18" has the open station "Walk it", with no reached-when
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened with reduced motion in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the scene draws these gates, from near to far
      | name    |
      | Walk it |
    And the gate "Walk it" is drawn with two ink legs, a blue top beam with an ink outline spanning both, and two yellow lanterns with ink outlines hanging below the beam, one toward each leg

  Scenario: The gate carries one opaque plate with the station's name, between its legs below its lanterns, still while they swing and opaque while the scene turns
    Given the project "tracker18" has the open station "Walk it", with no reached-when
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Where the project stands" shows "Walk it"
    And the gate "Walk it" carries one plate, which reads exactly "Walk it"
    And the plate of the gate "Walk it" is an opaque paper plate with ink text, a 2px ink outline, a hard 4px ink shadow, the label corner and the Space Grotesk stack
    And the plate of the gate "Walk it" stands centred between the gate's legs, below its lanterns, facing the viewer
    And no word of the scene lies outside a plate
    When the scene is watched for 3 seconds, with the pointer still
    Then every lantern swung while it was watched
    And the plate of the gate "Walk it" stood still while the scene was watched
    When the screen is noted as it stands
    And the owner moves the pointer to the window's right edge, half way down
    Then the scene is turned toward the pointer, by no more than 7 degrees on either axis
    And the plate of the gate "Walk it" is fully opaque

  Scenario: A 255-character station name is drawn whole on its plate, wrapped, at the same size as a short one, and no plate meets a part or the header wherever the pointer turns the scene
    Given the project "tracker18" has the open station "Walk it", with no reached-when
    And the project "tracker18" has an open station whose name is 255 characters long, with no reached-when
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the gate "Walk it" carries one plate, which reads exactly "Walk it"
    And every plate reads its gate's whole name, at one text size, with no character cut off, hidden or replaced by an ellipsis
    And the plate of the long name wraps onto more than one line
    When the owner moves the pointer to each edge and each corner of the window in turn
    Then every plate lies wholly clear of every part of the project view and of the header, at every place the pointer was

  Scenario: In a window 1280 by 800, the gate's plate meets no part and not the header wherever the pointer turns the scene
    Given the project "tracker18" has the open station "Walk it", with no reached-when
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1280 by 800 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the gate "Walk it" carries one plate, which reads exactly "Walk it"
    When the owner moves the pointer to each edge and each corner of the window in turn
    Then every plate lies wholly clear of every part of the project view and of the header, at every place the pointer was

  Scenario: A station still ahead is a thin ink post with a light square cap, at the reference's size
    Given the project "tracker18" has the open station "Walk it", with no reached-when
    And the project "tracker18" has a picked seed "look-and-read" whose stations are
      | station      | ticked |
      | Walk it      | no     |
      | Harbour gate | no     |
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened with reduced motion in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the scene draws these posts, from near to far
      | name         |
      | Harbour gate |
    And the post "Harbour gate" is a thin ink post with a light square cap with an ink outline, wider than the post, at the reference's size within 10%, standing upright on the water

  Scenario: The running stone and its ball hold 3 to 1 against what lies next to them, and the running stone stands apart from a dark one
    Given the scripted journey server reads the change "2026-12-09_first" as running for "tracker18", waiting on
      | step   | run    |
      | plan   | plan   |
      | review | review |
    And the project "tracker18" has the open station "Walk it", with no reached-when
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened with reduced motion in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the scene draws these stones, from near to far
      | name   |
      | plan   |
      | review |
    And every ball and every running stone hold at least 3 to 1 against what lies next to them, and a running stone's fill stands at least 3 to 1 from ink

  Scenario: With both font hosts refused, the gate's plate shows its whole name in a typeface on the computer
    Given the project "tracker18" has the open station "Walk it", with no reached-when
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened with both font hosts refusing every request
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the gate "Walk it" carries one plate, which reads exactly "Walk it"
    And the plate of the gate "Walk it" is drawn in a typeface on the computer
