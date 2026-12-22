Feature: The "Pause motion" control and macOS's reduced-motion setting each stop all motion, and every word stays

  Every screen's header ends with one "Pause motion" control, a toggle. While it is on, it reads as
  pressed, "Motion paused" stands beside it, and nothing on the screen moves on its own: everything
  stands at once at its resting geometry, the scene unturned, and every word stays as it was. Turning
  it off starts the scene again and replays no entrance. The pause is not kept between launches.
  macOS's reduced-motion setting stops all motion the same way while ka-desk runs, with "Motion
  reduced by macOS" beside the control, and while it is on, turning the control off starts nothing.
  The header covers none of the project's state, and nothing covers the focused control.

  In these scenarios macOS's reduced-motion setting is the test build's fake of it, and the
  instance's KensaiApp core holds a scripted journey server. A wide window is 1440 by 900 CSS pixels.

  Scenario: "Pause motion" ends the header and toggles on the first-use screen, the project list, the project view and over the project list's layer
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And a host instance "host" whose core/ folder holds a scripted journey server
    And the scripted journey server knows the project "tracker18"
    And the project "tracker18" has the open station "Walk it", with no reached-when
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    Then the body is the first-use screen
    And the header ends with the "Pause motion" control, which reads as not pressed, with no "Motion paused" beside it
    When the owner presses the "Pause motion" control
    Then the "Pause motion" control reads as pressed, with "Motion paused" beside it
    When the owner presses the "Pause motion" control
    Then the "Pause motion" control reads as not pressed, with no "Motion paused" beside it
    When the owner presses "Choose an instance folder…" and chooses the folder "host"
    Then the body is the project list, showing "host" by its folder's name and full path
    And the header ends with the "Pause motion" control, which reads as not pressed, with no "Motion paused" beside it
    When the owner reaches the "Pause motion" control with Tab alone and presses Space
    Then the "Pause motion" control reads as pressed, with "Motion paused" beside it
    When the owner reaches the "Pause motion" control with Tab alone and presses Enter
    Then the "Pause motion" control reads as not pressed, with no "Motion paused" beside it
    When the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the header ends with the "Pause motion" control, which reads as not pressed, with no "Motion paused" beside it
    When the owner opens the project list from the header's project
    Then the project list opens over the project view
    And the header ends with the "Pause motion" control, which reads as not pressed, with no "Motion paused" beside it
    When the owner presses the "Pause motion" control
    Then the "Pause motion" control reads as pressed, with "Motion paused" beside it
    And the project list opens over the project view

  Scenario: "Pause motion" ends the header and toggles on the missing-tools screen
    Given a Mac whose login shell's PATH holds every tool but "uv"
    When ka-desk is opened
    Then the body is the missing-tools screen
    And the header ends with the "Pause motion" control, which reads as not pressed, with no "Motion paused" beside it
    When the owner presses the "Pause motion" control
    Then the "Pause motion" control reads as pressed, with "Motion paused" beside it

  Scenario: "Pause motion" ends the header and toggles on the core-choosing screen
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And a folder "notes" that holds no KensaiApp
    When ka-desk is opened
    And the owner presses "Choose an instance folder…" and chooses the folder "notes"
    Then the body is the core-choosing screen for "notes"
    And the header ends with the "Pause motion" control, which reads as not pressed, with no "Motion paused" beside it
    When the owner presses the "Pause motion" control
    Then the "Pause motion" control reads as pressed, with "Motion paused" beside it

  Scenario: Pressing "Pause motion" while the scene turns stops every motion at once at its resting geometry and keeps every word, and pressing it again starts the scene with no entrance
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And a host instance "host" whose core/ folder holds a scripted journey server
    And the scripted journey server knows the project "tracker18"
    And the scripted journey server reads the change "2026-12-09_first" as running for "tracker18", waiting on
      | step   | run    |
      | plan   | plan   |
      | review | review |
    And the project "tracker18" has the open station "Walk it", with no reached-when
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened with reduced motion in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the project view shows "2026-12-09_first"
    When the screen is noted as it stands
    And ka-desk is quit
    And macOS stops asking for reduced motion
    And ka-desk is opened in a window 1440 by 900 CSS pixels
    Then the project view is the body, on the project "tracker18" of "host"
    And the project view shows "2026-12-09_first"
    When the scene is watched for 3 seconds, with the pointer still
    Then the scene moved while it was watched
    When the owner moves the pointer to the window's right edge, half way down
    Then the scene is turned toward the pointer, by no more than 7 degrees on either axis
    When the words on the screen are noted
    And the owner presses the "Pause motion" control
    Then at once, the "Pause motion" control reads as pressed, with "Motion paused" beside it
    And at once, the scene stands at its noted resting geometry, in its unturned pose
    And at once, every part stands at its noted resting place, fully opaque
    And no element has a CSS animation or a CSS transition
    And no animation is running
    And the screen shows the same words as when they were noted, with "Motion paused" added
    When the owner moves the pointer across the whole window
    Then the scene stands at its noted resting geometry, in its unturned pose
    And for 2 seconds, nothing in the scene moves
    When the parts are watched again
    And the owner presses the "Pause motion" control
    Then the "Pause motion" control reads as not pressed, with no "Motion paused" beside it
    And within 3 seconds, with no input, the scene moves again
    And no part left its resting place or was drawn partly transparent while the parts were watched

  Scenario: The pause is not kept: after a quit, ka-desk opens with the control off and the scene moving, and the settings file gains nothing
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And a host instance "host" whose core/ folder holds a scripted journey server
    And the scripted journey server knows the project "tracker18"
    And the project "tracker18" has the open station "Walk it", with no reached-when
    And ka-desk has opened the project "tracker18" of "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    Then the project view is the body, on the project "tracker18" of "host"
    When the settings file's fields are noted
    And the owner presses the "Pause motion" control
    Then the "Pause motion" control reads as pressed, with "Motion paused" beside it
    When ka-desk is quit
    Then the settings file holds the fields it held when they were noted, and no word of motion or pause
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    Then the project view is the body, on the project "tracker18" of "host"
    And the "Pause motion" control reads as not pressed, with no "Motion paused" beside it
    And within 3 seconds, with no input, the scene moves again

  Scenario: Turning reduced motion on in macOS while ka-desk runs stops all motion at once, the control still toggles and starts nothing, and turning the setting off starts the scene again with no entrance
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And a host instance "host" whose core/ folder holds a scripted journey server
    And the scripted journey server knows the project "tracker18"
    And the scripted journey server reads the change "2026-12-09_first" as running for "tracker18", waiting on
      | step   | run    |
      | plan   | plan   |
      | review | review |
    And the project "tracker18" has the open station "Walk it", with no reached-when
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the project view shows "2026-12-09_first"
    When the scene is watched for 3 seconds, with the pointer still
    Then the scene moved while it was watched
    When the page is marked, so that a reload would show
    And macOS starts asking for reduced motion
    Then within 2 seconds, with no input, nothing on the screen moves
    And the header says "Motion reduced by macOS" beside the "Pause motion" control
    And the "Pause motion" control reads as not pressed, with no "Motion paused" beside it
    When the owner presses the "Pause motion" control
    Then the "Pause motion" control reads as pressed, with "Motion paused" beside it
    And the header says "Motion reduced by macOS" beside the "Pause motion" control
    When the owner presses the "Pause motion" control
    Then the "Pause motion" control reads as not pressed, with no "Motion paused" beside it
    And the header says "Motion reduced by macOS" beside the "Pause motion" control
    And for 2 seconds, nothing in the scene moves
    And no element has a CSS animation or a CSS transition
    When the parts are watched again
    And macOS stops asking for reduced motion
    Then within 3 seconds, with no input, the scene moves again
    And the header no longer says "Motion reduced by macOS"
    And no part left its resting place or was drawn partly transparent while the parts were watched
    And the page was not reloaded

  Scenario: With reduced motion on from launch and the control on, the header holds the control and both words over the project list's layer, covering nothing and hiding no focus
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And a host instance "host" whose core/ folder holds a scripted journey server
    And the scripted journey server knows the project "tracker18"
    And the project "tracker18" has the open station "Walk it", with no reached-when
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened with reduced motion in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the header says "Motion reduced by macOS" beside the "Pause motion" control
    And no animation is running
    When the owner presses the "Pause motion" control
    And the owner opens the project list from the header's project
    Then the project list opens over the project view
    And the "Pause motion" control reads as pressed, with "Motion paused" beside it
    And the header says "Motion reduced by macOS" beside the "Pause motion" control
    And neither the header nor the words beside the "Pause motion" control cover the project list's field or lines
    When the owner reaches the "Pause motion" control with Tab alone
    Then the focused "Pause motion" control and the ring around it lie wholly inside the window, with nothing drawn over them
