Feature: The change's place says when read_change_step stops being given, or is given again, and how long ago

  When the journey server stops listing read_change_step, or lists it again while its withdrawal
  still stands, the change's lines in Where the project stands draw one line for that reading,
  right after what that reading draws: its words, then " · ", then how long ago ka-desk first
  showed it. A return replaces the withdrawal line, and a withdrawal replaces the return line. The
  words say only that the reading is no longer given or is given again: they hold no word of change
  or completion and name no change, step or run. The line stays through the same project opened
  again and while the server is lost, and goes when the owner switches project. While motion runs
  it rises once; while motion is stopped it appears at once at rest. It moves no focus, keeps what
  the owner is typing and is not announced. The journey reading and the walks reading coming and
  going draw no such line among the change's lines, and a standing word keeps its age through them.

  In these scenarios the instance's KensaiApp core holds a scripted journey server.

  Background:
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And a host instance "host" whose core/ folder holds a scripted journey server
    And the scripted journey server knows the project "tracker18"

  Scenario: The change reading withdrawn draws one line right after its own line, in words that claim no change and name nothing
    Given the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step | run          |
      | plan | plan-session |
    And the scripted journey server reads the walk as running for "tracker18"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Where the project stands" shows "Change in flight: 2026-12-09_x"
    When the scripted journey server stops listing read_change_step
    Then right after the line "Whether a change is in flight can't be shown yet.", the change's lines draw a line carrying a mark ending "· just now", noted as "the change withdrawal line"
    And the change's drawn lines read exactly, in order
      | line                                              |
      | Whether a change is in flight can't be shown yet. |
      | the line noted as "the change withdrawal line"    |
    And the line noted as "the change withdrawal line" holds none of these words, in any case
      | word         |
      | new          |
      | updated      |
      | changed      |
      | started      |
      | ended        |
      | finished     |
      | done         |
      | 2026-12-09_x |
      | plan         |
      | plan-session |
      | specs        |
      | tracker18    |
      | json         |

  Scenario: The change reading given again replaces its withdrawal line with a return line, right after the line that says no change is in flight
    Given ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Where the project stands" shows "No change is in flight."
    When the scripted journey server stops listing read_change_step
    Then right after the line "Whether a change is in flight can't be shown yet.", the change's lines draw a line carrying a mark ending "· just now", noted as "the change withdrawal line"
    When the scripted journey server lists read_change_step again
    Then right after the line "No change is in flight.", the change's lines draw a line carrying a mark ending "· just now", noted as "the change return line"
    And the change's drawn lines read exactly, in order
      | line                                       |
      | No change is in flight.                    |
      | the line noted as "the change return line" |
    And the lines noted as "the change withdrawal line" and "the change return line" differ in their words
    And the line noted as "the change return line" holds none of these words, in any case
      | word     |
      | shown    |
      | show     |
      | shows    |
      | new      |
      | updated  |
      | changed  |
      | started  |
      | ended    |
      | finished |
      | done     |

  Scenario: A change reading not listed when the project opens, and listed later, draws no line
    Given the scripted journey server does not list read_change_step
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the change's drawn lines read exactly, in order
      | line                                              |
      | Whether a change is in flight can't be shown yet. |
    When the scripted journey server lists read_change_step again
    Then the change's drawn lines read exactly, in order
      | line                    |
      | No change is in flight. |
    And for 3 seconds, none of the change's lines carries a mark

  Scenario: The change reading's withdrawal line keeps its age as it moves on and through the same project opened again, gives way to the return line, and goes on a project switch
    Given the scripted journey server knows the project "ledger"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Where the project stands" shows "No change is in flight."
    When the scripted journey server stops listing read_change_step
    Then right after the line "Whether a change is in flight can't be shown yet.", the change's lines draw a line carrying a mark ending "· just now", noted as "the change withdrawal line"
    When the line noted as "the change withdrawal line" among the change's lines is watched until its age reads "1 min ago"
    Then the mark's age went from "just now" to "1 min ago" while it was watched, and the mark did not move
    When the owner opens the project list from the header's project
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the line noted as "the change withdrawal line" among the change's lines still shows, carrying a mark ending "· 1 min ago"
    When the scripted journey server lists read_change_step again
    Then right after the line "No change is in flight.", the change's lines draw a line carrying a mark ending "· just now", noted as "the change return line"
    And the change's drawn lines read exactly, in order
      | line                                       |
      | No change is in flight.                    |
      | the line noted as "the change return line" |
    When the owner opens the project list from the header's project
    And the owner types "ledger" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "ledger" of "host"
    And for 3 seconds, none of the change's lines carries a mark
    When the owner opens the project list from the header's project
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the change's drawn lines read exactly, in order
      | line                    |
      | No change is in flight. |
    And for 3 seconds, none of the change's lines carries a mark

  Scenario: A return line stays while the server is lost, no new line is drawn while it is lost, and a withdrawal made while it was lost is shown once it answers again
    Given ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Where the project stands" shows "No change is in flight."
    When the scripted journey server stops listing read_change_step
    Then right after the line "Whether a change is in flight can't be shown yet.", the change's lines draw a line carrying a mark ending "· just now", noted as "the change withdrawal line"
    When the scripted journey server lists read_change_step again
    Then right after the line "No change is in flight.", the change's lines draw a line carrying a mark ending "· just now", noted as "the change return line"
    When the scripted journey server's process exits, and it cannot be started again
    Then the header reads "State cannot be shown yet", marked "old" in words
    And for 3 seconds, none of the change's lines carries a mark but the line noted as "the change return line"
    When the scripted journey server stops listing read_change_step
    Then for 3 seconds, none of the change's lines carries a mark but the line noted as "the change return line"
    When the scripted journey server can be started again
    Then "Reading again" shows, and no "old" mark is left
    And right after the line "Whether a change is in flight can't be shown yet.", the change's lines draw a line carrying a mark ending "· just now", noted as "the second change withdrawal line"

  Scenario: While motion runs, the change reading's withdrawal line rises once with its words shown from its first frame, and so does the return line after it
    Given ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Where the project stands" shows "No change is in flight."
    When the parts have had 2 seconds to come to rest
    And the lines of "Where the project stands" are watched in every frame
    And the scripted journey server stops listing read_change_step
    Then right after the line "Whether a change is in flight can't be shown yet.", the change's lines draw a line carrying a mark ending "· just now", noted as "the change withdrawal line"
    And the line noted as "the change withdrawal line" showed its words and its age in the first frame it was drawn, fully opaque in every frame
    And the line noted as "the change withdrawal line" rose once to its resting place within 0.4 seconds of showing, and then stood still
    When the lines of "Where the project stands" are watched in every frame
    And the scripted journey server lists read_change_step again
    Then right after the line "No change is in flight.", the change's lines draw a line carrying a mark ending "· just now", noted as "the change return line"
    And the line noted as "the change return line" showed its words and its age in the first frame it was drawn, fully opaque in every frame
    And the line noted as "the change return line" rose once to its resting place within 0.4 seconds of showing, and then stood still

  Scenario: With reduced motion on, the change reading's return line appears at once at its resting place with its words, and nothing moves
    Given ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened with reduced motion
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Where the project stands" shows "No change is in flight."
    When the scripted journey server stops listing read_change_step
    Then right after the line "Whether a change is in flight can't be shown yet.", the change's lines draw a line carrying a mark ending "· just now", noted as "the change withdrawal line"
    When the parts have had 2 seconds to come to rest
    And the lines of "Where the project stands" are watched in every frame
    And the scripted journey server lists read_change_step again
    Then right after the line "No change is in flight.", the change's lines draw a line carrying a mark ending "· just now", noted as "the change return line"
    And the line noted as "the change return line" showed its words and its age in the first frame it was drawn, fully opaque in every frame
    And the line noted as "the change return line" stood at its resting place in every frame it was drawn
    And no animation is running

  Scenario: The change reading's withdrawal line, when it appears, keeps what the owner is typing, moves no focus, scrolls nothing, is not announced and reloads nothing
    Given ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Where the project stands" shows "No change is in flight."
    When the owner opens the project list from the header's project
    And the owner types "a half-typed name" into the "Project name" field
    And the page is marked, so that a reload would show
    And the screen's scroll is noted
    And the scripted journey server stops listing read_change_step
    Then right after the line "Whether a change is in flight can't be shown yet.", the change's lines draw a line carrying a mark ending "· just now", noted as "the change withdrawal line"
    And the "Project name" field holds "a half-typed name", with focus in it
    And the screen has not scrolled
    And nothing that reads "just now" is announced
    And the page was not reloaded

  Scenario: The journey reading stopping and coming back draws no line among the change's lines
    Given the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step | run  |
      | plan | plan |
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Where the project stands" shows "Change in flight: 2026-12-09_x"
    When the scripted journey server stops listing read_journey
    Then words in "Where the project stands" read "just now"
    And for 3 seconds, none of the change's lines carries a mark
    When the scripted journey server lists read_journey again
    Then "Where the project stands" shows "No station is open."
    And for 3 seconds, none of the change's lines carries a mark

  Scenario: A standing word keeps its words and its age through the walks reading stopping and coming back
    Given the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step | run  |
      | plan | plan |
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Where the project stands" shows "Change in flight: 2026-12-09_x"
    When the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step   | run    |
      | plan   | plan   |
      | review | review |
    Then the change's drawn lines draw the one word "review running · just now"
    When the scripted journey server stops listing read_walk_states
    Then for 3 seconds, the change's drawn lines still draw the one word "review running · just now"
    When the scripted journey server lists read_walk_states again
    Then for 3 seconds, the change's drawn lines still draw the one word "review running · just now"
