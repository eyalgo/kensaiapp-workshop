Feature: While motion runs, ka-desk's scene moves, its parts enter and a change line rises, and nothing holds the owner back

  While the "Pause motion" control is off and macOS does not ask for reduced motion, the scene
  behind the project view moves: the sun swells and its rays and its ring turn, the water lines
  travel, a ball hops on the stone of a step shown as running, lanterns swing at the open station's
  gate, and nothing drifts in the sky, which holds no cloud. The scene
  turns toward the pointer and back when the pointer leaves the window. Only the scene turns: the
  parts and the header stay where they are. When the project view opens, its parts enter in
  reading order, and the first key press finishes the entrance at once. A newer view runs no
  entrance. A change line's words show at once, and the line rises once, then stands still.
  Every control works at the press while anything moves.

  In these scenarios the instance's KensaiApp core holds a scripted journey server, and macOS does
  not ask for reduced motion. A wide window is 1440 by 900 CSS pixels.

  Background:
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And a host instance "host" whose core/ folder holds a scripted journey server
    And the scripted journey server knows the project "tracker18"

  Scenario: The sun swells and its rays and its ring turn about its centre, behind the parts, changing no colour and moving neither the horizon nor the plate
    Given the scripted journey server reads the change "2026-12-09_first" as running for "tracker18", waiting on
      | step   | run    |
      | plan   | plan   |
      | review | review |
    And the project "tracker18" has the open station "Walk it", with no reached-when
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the scene draws a sun, its rays and its ring
    And the scene draws no cloud
    And the scene draws nothing but water, sky, a horizon, a sun, its rays, its ring, stones, gates, posts, the gates' plates and marks of the stones and gates it draws
    And every part of the project view stands in front of the scene
    When the sun, its rays and its ring are watched for 6.5 seconds
    Then the sun swells from scale 1 to 1.035 and back, the rays turn once every 140 seconds and the ring once every 90 seconds, about the sun's centre
    And no colour and no opacity of the sun, its rays or its ring changed while they were watched
    And the horizon line and every plate stood still while they were watched

  Scenario: A ball hops on the stone of a running step, and lanterns swing at the open station's gate
    Given the scripted journey server reads the change "2026-12-09_first" as running for "tracker18", waiting on
      | step   | run    |
      | plan   | plan   |
      | review | review |
    And the project "tracker18" has the open station "Walk it", with no reached-when
    And the project "tracker18" has a picked seed "look-and-read" whose stations are
      | station      | ticked |
      | Route cut    | yes    |
      | Walk it      | no     |
      | Harbour gate | no     |
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the project view shows "2026-12-09_first"
    And the scene draws these gates, from near to far
      | name    |
      | Walk it |
    And the scene draws lanterns at the gate "Walk it", and at no other place
    And the scene draws a ball on the stone of "plan" or of "review", and on no other stone
    When the scene is watched for 4 seconds, with the pointer still
    Then every ball hopped while it was watched
    And every lantern swung while it was watched

  Scenario: With no journey reading, the sky holds no cloud, no sun and nothing that drifts, and the water lines travel, with no lantern and no ball
    Given the project "tracker18" has the open station "Walk it", with no reached-when
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the scene draws these gates, from near to far
      | name    |
      | Walk it |
    When the scripted journey server stops listing read_journey
    Then "Where the project stands" says in one line that the open stations and the seed cannot be shown yet
    And the scene draws water, a sky and a horizon, with nothing on them: no sun, no rays, no ring, no road, no cloud, no stone, no gate, no post and no plate
    And the scene draws no lantern and no ball
    And within 3 seconds, what the scene shows of the water below the horizon changes
    When the scene is watched for 4 seconds, with the pointer still
    Then nothing in the scene drifted sideways while it was watched
    And the scene draws no cloud

  Scenario: The scene turns toward the pointer, never past 7 degrees, and back when the pointer leaves, while the parts and the header stay where they are
    Given the scripted journey server reads the change "2026-12-09_first" as running for "tracker18", waiting on
      | step   | run    |
      | plan   | plan   |
      | review | review |
    And the project "tracker18" has the open station "Walk it", with no reached-when
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the project view shows "2026-12-09_first"
    When the screen is noted as it stands
    And the owner moves the pointer to the window's right edge, half way down
    Then the scene is turned toward the pointer, by no more than 7 degrees on either axis
    When the owner moves the pointer to the window's left edge, half way down
    Then the scene is turned the other way, by no more than 7 degrees on either axis
    And no part and no header control has moved since they were noted
    And nothing in the scene can take focus
    When the pointer leaves the window
    Then within 1 second the scene is back in its unturned pose

  Scenario: While the scene turns toward the pointer, "Copy path" copies at the press and every control Tab reaches stays wholly visible
    Given the scripted journey server reads the change "2026-12-09_first" as running for "tracker18", waiting on
      | step   | run    |
      | plan   | plan   |
      | review | review |
    And the project "tracker18" has the open station "Walk it", with no reached-when
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the project view shows "2026-12-09_first"
    When the screen is noted as it stands
    And the owner moves the pointer to the window's right edge, half way down
    Then the scene is turned toward the pointer, by no more than 7 degrees on either axis
    And a click at any point of every "Copy path" reaches that control
    When the owner clicks the middle of the "Copy path" beside the open station "Walk it"
    Then "Copy path" reads "Copied"
    And each control Tab reaches lies wholly inside the window, with nothing drawn over it

  Scenario: Opening the project view runs the parts' entrance in reading order, a pointer that only moves does not cut it short, and a newer view runs none
    Given the project "tracker18" has the open station "Walk it", with no reached-when
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the parts are watched from before the project opens
    And the owner types "tracker18" into the "Project name" field and presses Enter
    And the owner moves the pointer across the parts while they enter
    Then the project view is the body, on the project "tracker18" of "host"
    And each part entered partly transparent or away from its resting place, and every part stood at rest and fully opaque within 1.4 seconds of the project view's first frame
    And each part came to rest no earlier than the part before it in reading order
    And a part was still entering after the pointer last moved
    And focus is inside the project view, not on the page itself
    When the parts are watched again
    And the project "tracker18" gains the open station "Lantern bridge" on the scripted journey server
    Then within 2 seconds, the project view shows the open station "Lantern bridge"
    And no part left its resting place or was drawn partly transparent while the parts were watched

  Scenario: A key press during the entrance finishes it at once, and the key does what it does with motion stopped
    Given the project "tracker18" has the open station "Walk it", with no reached-when
    And the project "tracker18" has the open station "Lantern bridge", with no reached-when
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the parts are watched from before the project opens
    And the owner types "tracker18" into the "Project name" field and presses Enter
    And the owner presses Tab as soon as the project view's parts are shown
    Then the project view is the body, on the project "tracker18" of "host"
    And a part was still entering when Tab was pressed
    And from the first frame drawn after Tab was pressed, every part stood at its resting place, fully opaque
    And Tab moved focus from the control it was on to the next control in the page's Tab order, a control of the project view

  Scenario: When the server stops offering the journey reading, the change line's words show at once, and the line rises once and stands still
    Given the project "tracker18" has the open station "Walk it", with no reached-when
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Where the project stands" shows "Walk it"
    When the parts have had 2 seconds to come to rest
    And the line "No longer given by KensaiApp's journey server" in "Where the project stands" is watched for
    And the scripted journey server stops listing read_journey
    Then "Where the project stands" shows "No longer given by KensaiApp's journey server"
    And the line showed with all its words in its first frame, fully opaque in every frame
    And the line rose to its resting place within 0.4 seconds of showing, and then stood still
