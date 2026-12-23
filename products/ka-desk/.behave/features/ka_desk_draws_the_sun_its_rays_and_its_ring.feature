Feature: While the scene draws an object, a sun stands on the horizon behind it, with its turning rays and its dashed ring

  While the scene behind the project view draws a stone, a gate or a post, a yellow sun with an ink
  outline stands centred on the horizon, so that the water covers its lower half. Hard-edged rays
  radiate from it to the scene's edges above the horizon, and a dashed ink ring circles it. The
  rays lie behind the ring, the ring behind the sun, and every object of the scene stands in front
  of all three. The sun carries no word, and nothing in the scene names a finish line. While motion
  runs the sun swells and the rays and the ring turn; the "Pause motion" control and macOS's
  reduced-motion setting each stop all three at their resting pose.

  In these scenarios the instance's KensaiApp core holds a scripted journey server. A wide window
  is 1440 by 900 CSS pixels.

  Background:
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And a host instance "host" whose core/ folder holds a scripted journey server
    And the scripted journey server knows the project "tracker18"
    And the project "tracker18" has the open station "Walk it", with no reached-when
    And ka-desk has been opened, has listed the folder "host" and has been quit

  Scenario: With one open station, the sun stands centred on the horizon, yellow with an ink outline, its lower half under the water, carrying no word
    When ka-desk is opened with reduced motion in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the scene draws these gates, from near to far
      | name    |
      | Walk it |
    And the scene draws a sun, centred left to right, its centre on the horizon line, with only its upper half showing above the water
    And the sun is filled yellow with an ink outline, and carries no word
    And the scene shows no word of a finish line

  Scenario: The sun's rays reach the scene's edges above the horizon, hard-edged and alternating with sky, and show nowhere below it
    When ka-desk is opened with reduced motion in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the scene draws these gates, from near to far
      | name    |
      | Walk it |
    And the scene draws rays from the sun that reach the scene's left, right and top edges above the horizon, and show nowhere below it
    And the rays are hard-edged, their one colour alternating with empty sky

  Scenario: A dashed ink ring circles the sun, and every object stands in front of the sun, the ring and the rays
    Given the scripted journey server reads the change "2026-12-09_first" as running for "tracker18", waiting on
      | step   | run    |
      | plan   | plan   |
      | review | review |
    And the project "tracker18" has a picked seed "look-and-read" whose stations are
      | station      | ticked |
      | Walk it      | no     |
      | Harbour gate | no     |
    When ka-desk is opened with reduced motion in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the scene draws these posts, from near to far
      | name         |
      | Harbour gate |
    And the scene draws a dashed ink ring around the sun, centred on it and larger than it
    And the rays lie behind the ring, the ring behind the sun, and every stone, gate, post, ball, lantern and plate in front of all three

  Scenario: "Pause motion" and macOS's reduced-motion setting each stop the sun, its rays and its ring at their resting pose, and they start again with motion
    Given the scripted journey server reads the change "2026-12-09_first" as running for "tracker18", waiting on
      | step   | run    |
      | plan   | plan   |
      | review | review |
    When ka-desk is opened with reduced motion in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the scene draws a sun, its rays and its ring
    When the sun, its rays and its ring are noted as they stand
    And ka-desk is quit
    And macOS stops asking for reduced motion
    And ka-desk is opened in a window 1440 by 900 CSS pixels
    Then the project view is the body, on the project "tracker18" of "host"
    And within 3 seconds, with no input, the sun swells and the rays and the ring turn
    When the owner presses the "Pause motion" control
    Then at once, the sun, its rays and its ring stand exactly as they were noted
    And no animation is running
    When the owner presses the "Pause motion" control
    Then within 3 seconds, with no input, the sun swells and the rays and the ring turn
    When macOS starts asking for reduced motion
    Then within 2 seconds, with no input, the sun, its rays and its ring stand exactly as they were noted
    And no animation is running
