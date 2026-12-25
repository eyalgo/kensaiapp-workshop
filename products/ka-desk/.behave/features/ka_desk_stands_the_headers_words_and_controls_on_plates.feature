Feature: ka-desk's header draws no ground of its own, and stands each of its words and controls on a plate

  On every screen the header has no strip behind it. Where the screen draws the scene, the scene's
  sky shows behind the header up to the window's top edge; where it draws none, the window's sky
  ground does. Every word and control in the header stands on an opaque plate of its own with an
  ink outline, and no character stands between plates. "KensaiApp" stands on the paper
  product-name plate. The state stands on a chip its meaning picks: "Walk running" on the blue
  progress chip, "State cannot be shown yet" on the white ink chip. The change mark with its age,
  "Old", "Motion paused" and "Motion reduced by macOS" each stand on a plain white chip of their own.
  A newly shown change mark rises with its chip, its words never leaving it, while the state's chip
  stays still; with motion stopped the chip appears at once at rest. When the header wraps, each
  plate wraps whole. Every word holds 4.5 to 1 against its own plate, and every plate's outline 3 to
  1 against what the window draws around it, with the scene turning and moving behind it.

  In these scenarios the instance's KensaiApp core holds a scripted journey server. A wide window
  is 1440 by 900 CSS pixels, and a narrow one 320 by 700.

  Background:
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And a host instance "host" whose core/ folder holds a scripted journey server
    And the scripted journey server knows the project "tracker18"
    And the project "tracker18" has the open station "Walk it", with no reached-when

  Scenario: On the project view, the header draws no ground, the scene's sky shows behind it to the window's top edge, and every word stands on a plate
    Given the scripted journey server reads the walk as running for "tracker18"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the header reads "Walk running"
    And the header and every element in it that is not a plate draw no ground
    And the scene's sky shows behind the header up to the window's top edge, with nothing drawing a ground between them
    And every word in the header stands on a plate inside the header, with no character drawn between plates

  Scenario: On the first-use screen, which draws no scene, the window's sky ground shows behind the header, and "KensaiApp" and "Pause motion" stand on their plates
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    Then the body is the first-use screen
    And no scene is drawn
    And the header and every element in it that is not a plate draw no ground
    And the window's sky ground shows behind the header up to the window's top edge, with nothing drawing a ground between them
    And every word in the header stands on a plate inside the header, with no character drawn between plates
    And "KensaiApp" stands on the product-name plate: a paper ground, ink words in 18px bold Space Grotesk, 9px corners, 9px by 14px padding and the ink outline
    And every plate's outline in the header holds at least 3 to 1 against every colour drawn around it

  Scenario: With the project list open over the project view, the header still draws no ground and every word stands on a plate
    Given ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    When the owner opens the project list from the header's project
    Then the project list opens over the project view
    And the header and every element in it that is not a plate draw no ground
    And every word in the header stands on a plate inside the header, with no character drawn between plates

  Scenario: On the project view, "KensaiApp" stands on its plate and "Walk running" on the blue progress chip
    Given the scripted journey server reads the walk as running for "tracker18"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the header reads "Walk running"
    And "KensaiApp" stands on the product-name plate: a paper ground, ink words in 18px bold Space Grotesk, 9px corners, 9px by 14px padding and the ink outline
    And the header's state "Walk running" stands on a chip of its own, a pill with a primary ground and white words at weight 600, the 12px Inter type, 3px by 9px padding and the ink outline

  Scenario: "State cannot be shown yet" stands on the white ink chip
    Given ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the header reads "State cannot be shown yet"
    And the header's state "State cannot be shown yet" stands on a chip of its own, a pill with a white ground and ink words at weight 400, the 12px Inter type, 3px by 9px padding and the ink outline

  Scenario: While motion runs, a new header mark rises with its own chip, its words inside the chip in every frame, and the state's chip stays still
    Given the scripted journey server reads the walk as running for "tracker18"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the header reads "Walk running"
    When the parts have had 2 seconds to come to rest
    And the header's plates are watched in every frame, with its state words "State cannot be shown yet"
    And the scripted journey server stops listing read_walk_states
    Then the header carries a mark beside its state words "State cannot be shown yet", ending "· just now"
    And the header's mark stands on a chip of its own, apart from the state's, a pill with a white ground and muted words, the 12px Inter type, 3px by 9px padding and the ink outline
    And in every frame the header's new mark was drawn, its words lay inside a chip of its own, and that chip rose with them to its resting place
    And the chip of the header's state words was drawn in every frame and stood still

  Scenario: With "Pause motion" on, a new header mark's chip appears at once at its resting place, with its words, and nothing animates
    Given the scripted journey server reads the walk as running for "tracker18"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the header reads "Walk running"
    When the owner presses the "Pause motion" control
    Then the "Pause motion" control reads as pressed, with "Motion paused" beside it
    When the parts have had 2 seconds to come to rest
    And the header's plates are watched in every frame, with its state words "State cannot be shown yet"
    And the scripted journey server stops listing read_walk_states
    Then the header carries a mark beside its state words "State cannot be shown yet", ending "· just now"
    And in every frame the header's new mark was drawn, its words lay inside a chip of its own, which stood at its resting place
    And the chip of the header's state words was drawn in every frame and stood still
    And no animation is running

  Scenario: While the server is lost, "Old" stands on a plain white chip of its own after the state's chip
    Given the scripted journey server reads the walk as running for "tracker18"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the header reads "Walk running"
    When the scripted journey server stops listing read_walk_states
    Then the header reads "State cannot be shown yet"
    When the scripted journey server's process exits, and it cannot be started again
    Then the header reads "State cannot be shown yet", marked "old" in words
    And the header's words "Old" stand on a chip of their own, a pill with a white ground and muted words, the 12px Inter type, 3px by 9px padding and the ink outline
    And the chip "Old" comes after the chip of the header's state "State cannot be shown yet"
    And every word in the header stands on a plate inside the header, with no character drawn between plates

  Scenario: With reduced motion on and "Pause motion" on, "Motion paused" and "Motion reduced by macOS" each stand on a plain white chip, before the control
    Given ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened with reduced motion in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the header says "Motion reduced by macOS" beside the "Pause motion" control
    When the owner presses the "Pause motion" control
    Then the "Pause motion" control reads as pressed, with "Motion paused" beside it
    And the header's words "Motion paused" stand on a chip of their own, a pill with a white ground and muted words, the 12px Inter type, 3px by 9px padding and the ink outline
    And the header's words "Motion reduced by macOS" stand on a chip of their own, a pill with a white ground and muted words, the 12px Inter type, 3px by 9px padding and the ink outline
    And the chips "Motion paused" and "Motion reduced by macOS" both stand before the "Pause motion" control

  Scenario: In a narrow window with both motion words shown, the header wraps with every plate whole and the ground showing only between plates
    Given ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened with reduced motion in a window 320 by 700 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the header reads "State cannot be shown yet"
    When the owner presses the "Pause motion" control
    Then the "Pause motion" control reads as pressed, with "Motion paused" beside it
    And the header says "Motion reduced by macOS" beside the "Pause motion" control
    And every plate in the header is drawn as one box, on one row, and every line of its words lies inside it, uncut
    And the header and every element in it that is not a plate draw no ground
    And every word in the header stands on a plate inside the header, with no character drawn between plates
    And the screen does not scroll horizontally

  Scenario: At 200% text with both motion words shown, the header wraps with every plate whole and the ground showing only between plates
    Given ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened with reduced motion in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the header reads "State cannot be shown yet"
    When the owner presses the "Pause motion" control
    Then the "Pause motion" control reads as pressed, with "Motion paused" beside it
    When the owner sets the text size to 200%
    Then every plate in the header is drawn as one box, on one row, and every line of its words lies inside it, uncut
    And the header and every element in it that is not a plate draw no ground
    And every word in the header stands on a plate inside the header, with no character drawn between plates
    And the screen does not scroll horizontally

  Scenario: Over the moving scene, at rest and turned toward each corner, every header word holds 4.5 to 1 on its plate and every plate's outline 3 to 1 against what lies around it
    Given the scripted journey server reads the change "2026-12-09_first" as running for "tracker18", waiting on
      | step   | run    |
      | plan   | plan   |
      | review | review |
    And the scripted journey server reads the walk as running for "tracker18"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the header reads "Walk running"
    And the scene draws a sun, its rays and its ring
    And every header text has a contrast of at least 4.5 to 1 against its own plate's ground
    And every plate's outline in the header holds at least 3 to 1 against every colour drawn around it, at rest and with the pointer at each of the window's four corners, while the scene moves
