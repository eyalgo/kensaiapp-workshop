Feature: ka-desk moves a change mark only while motion runs, and keeps it still while its age moves on

  While motion runs, a mark that appears rises once, as the Live state change row of the design
  sets, and then stands still: only the mark moves, and the words of the line it is beside stay
  where they are. Its words are on screen from the first frame. With "Pause motion" on, or with
  macOS asking for reduced motion, the mark appears at once at its resting place with its words,
  and nothing moves or fades. A mark's age moves on as time passes, and that moves nothing. The
  same project opened again keeps the mark, with its age counted from when it first showed.

  In these scenarios the instance's KensaiApp core holds a scripted journey server.

  Background:
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And a host instance "host" whose core/ folder holds a scripted journey server
    And the scripted journey server knows the project "tracker18"
    And the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step | run  |
      | plan | plan |

  Scenario: While motion runs, the mark rises once with its words shown from the first frame, and the line's words stay still
    Given ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Where the project stands" shows "Change in flight: 2026-12-09_x"
    When the parts have had 2 seconds to come to rest
    And the mark on the line "Change in flight: 2026-12-09_x" in "Where the project stands" is watched for
    And the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step   | run    |
      | plan   | plan   |
      | review | review |
    Then the mark showed with its word and its age in its first frame, fully opaque in every frame
    And the mark rose to its resting place within 0.4 seconds of showing, and then stood still
    And the line's own words stood still in every frame they were drawn

  Scenario: With "Pause motion" on, a station that opens shows its mark at once, at rest, and nothing moves
    Given ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    When the owner presses the "Pause motion" control
    Then the "Pause motion" control reads as pressed, with "Motion paused" beside it
    When the parts have had 2 seconds to come to rest
    And the mark on the line "Open station: Lantern bridge" in "Where the project stands" is watched for
    And the project "tracker18" gains the open station "Lantern bridge" on the scripted journey server
    Then the mark showed with its word and its age in its first frame, fully opaque in every frame
    And the mark stood at its resting place in every frame it was drawn
    And the line's own words stood still in every frame they were drawn
    And no animation is running

  Scenario: With reduced motion on, a station that opens shows its mark at once, at rest, and nothing moves
    Given ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened with reduced motion
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    When the parts have had 2 seconds to come to rest
    And the mark on the line "Open station: Lantern bridge" in "Where the project stands" is watched for
    And the project "tracker18" gains the open station "Lantern bridge" on the scripted journey server
    Then the mark showed with its word and its age in its first frame, fully opaque in every frame
    And the mark stood at its resting place in every frame it was drawn
    And the line's own words stood still in every frame they were drawn
    And no animation is running

  Scenario: A mark's age moves on without moving it, and the same project opened again keeps it with its age
    Given ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Where the project stands" shows "Change in flight: 2026-12-09_x"
    When the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step   | run    |
      | plan   | plan   |
      | review | review |
    Then the change's drawn lines draw the one word "review running · just now"
    When the parts have had 2 seconds to come to rest
    And the mark on the line "Change in flight: 2026-12-09_x" in "Where the project stands" is watched until its age reads "1 min ago"
    Then the mark's age went from "just now" to "1 min ago" while it was watched, and the mark did not move
    When the owner opens the project list from the header's project
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the change's drawn lines draw the one word "review running · 1 min ago"
    And no line of the project view carries a mark ending "· just now"
