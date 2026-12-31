Feature: ka-desk marks the header when the reading of which walks are running stops being given, or is given again

  When the journey server stops listing read_walk_states, the header carries a mark beside its state
  words saying that this reading is no longer given, whatever those words read. When the reading
  comes back and the header's words are drawn from its answer again, a mark saying it is given again
  takes that mark's place, whatever the words read. Each mark is its words, then " · ", then how long
  ago ka-desk first showed it. The two marks' words differ, claim no walk started or stopped, never
  read as the header's "updated" mark, and name nothing the journey gives a name to; the return
  mark's words hold no "state". A reading not listed when the project opened has nothing to come back
  from: its first answer marks the header as any change of its words does, and not at all where the
  words stay the same. A withdrawal made while the server was lost is marked once it answers again.
  The mark's age moves on without moving it. It stays through the same project opened again and
  through a lost server, during which it is not drawn, and goes when the owner switches project. The
  window's title carries no mark. While motion runs the mark rises once and the state words stay
  still; while motion is stopped it appears at once at rest. It moves no focus, keeps what the owner
  is typing, scrolls nothing, is not announced and reloads nothing. The change-step and journey
  readings going and coming back still give the header no mark.

  In these scenarios the instance's KensaiApp core holds a scripted journey server.

  Background:
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And a host instance "host" whose core/ folder holds a scripted journey server
    And the scripted journey server knows the project "tracker18"

  Scenario: The walks reading withdrawn from "Walk running" marks the header, and its return marks it again in other words, claiming nothing
    Given the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step | run  |
      | plan | plan |
    And the scripted journey server reads the walk as running for "tracker18"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the header reads "Walk running"
    When the scripted journey server stops listing read_walk_states
    Then the header reads "State cannot be shown yet"
    And the header carries a mark beside its state words "State cannot be shown yet", ending "· just now", noted as "the header's withdrawal mark"
    And the window's title reads exactly "tracker18 — State cannot be shown yet"
    And the line noted as "the header's withdrawal mark" holds none of these words, in any case
      | word         |
      | started      |
      | stopped      |
      | ended        |
      | finished     |
      | done         |
      | new          |
      | updated      |
      | changed      |
      | 2026-12-09_x |
      | plan         |
      | specs        |
      | tracker18    |
    When the scripted journey server now reads no walk as running for "tracker18"
    And the scripted journey server lists read_walk_states again
    Then the header carries a mark beside its state words "State cannot be shown yet", ending "· just now", in words other than the mark noted as "the header's withdrawal mark", noted as "the header's return mark"
    And the window's title reads exactly "tracker18 — State cannot be shown yet"
    And the line noted as "the header's return mark" holds none of these words, in any case
      | word         |
      | state        |
      | started      |
      | stopped      |
      | ended        |
      | finished     |
      | done         |
      | new          |
      | updated      |
      | changed      |
      | 2026-12-09_x |
      | plan         |
      | specs        |
      | tracker18    |

  Scenario: The walks reading withdrawn while the header already reads "State cannot be shown yet" still marks it, and its return marks "Walk running" with the return mark
    Given ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the header reads "State cannot be shown yet"
    And for 3 seconds, the header carries no mark
    When the scripted journey server stops listing read_walk_states
    Then the header carries a mark beside its state words "State cannot be shown yet", ending "· just now", noted as "the header's withdrawal mark"
    When the scripted journey server now reads the walk as running for "tracker18"
    And the scripted journey server lists read_walk_states again
    Then the header reads "Walk running"
    And the header carries a mark beside its state words "Walk running", ending "· just now", in words other than the mark noted as "the header's withdrawal mark", noted as "the header's return mark"
    And the line noted as "the header's return mark" holds none of these words, in any case
      | word    |
      | state   |
      | updated |
      | new     |
      | changed |
      | started |

  Scenario: A walks reading not listed when the project opened, whose first answer changes the header's words, gives the header's mark for a change of its words
    Given the scripted journey server does not list read_walk_states
    And the scripted journey server reads the walk as running for "tracker18"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the header reads "State cannot be shown yet"
    And for 3 seconds, the header carries no mark
    When the scripted journey server lists read_walk_states again
    Then the header reads "Walk running"
    And the header carries a mark beside its state words "Walk running", ending "· just now", noted as "the first answer's mark"
    When the scripted journey server now reads no walk as running for "tracker18"
    Then the header carries a mark beside its state words "State cannot be shown yet", ending "· just now", in the same words as the mark noted as "the first answer's mark"

  Scenario: A walks reading not listed when the project opened, whose first answer leaves the header's words as they were, gives no mark
    Given the scripted journey server does not list read_walk_states
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the header reads "State cannot be shown yet"
    When the scripted journey server lists read_walk_states again
    Then "Where the project stands" shows "No change is in flight."
    And the header reads "State cannot be shown yet"
    And for 3 seconds, the header carries no mark

  Scenario: A walks reading withdrawn while the server was lost is marked in the header once the server answers again
    Given the scripted journey server reads the walk as running for "tracker18"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the header reads "Walk running"
    When the scripted journey server's process exits, and it cannot be started again
    Then the header reads "Walk running", marked "old" in words
    And the header carries no mark
    When the scripted journey server stops listing read_walk_states
    And the scripted journey server can be started again
    Then "Reading again" shows, and no "old" mark is left
    And the header carries a mark beside its state words "State cannot be shown yet", ending "· just now", noted as "the header's withdrawal mark"

  Scenario: The withdrawal mark's age moves on without moving it, and the mark stays through the same project opened again and a lost server, and goes on a project switch
    Given the scripted journey server reads the walk as running for "tracker18"
    And the scripted journey server knows the project "ledger"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the header reads "Walk running"
    When the scripted journey server stops listing read_walk_states
    Then the header carries a mark beside its state words "State cannot be shown yet", ending "· just now", noted as "the header's withdrawal mark"
    When the header's mark is watched until its age reads "1 min ago"
    Then the header's mark's age went from "just now" to "1 min ago" while it was watched, and the mark did not move
    And the window's title reads exactly "tracker18 — State cannot be shown yet"
    When the owner opens the project list from the header's project
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And within 10 seconds, the header carries the mark noted as "the header's withdrawal mark", ending "· 1 min ago", beside its state words "State cannot be shown yet"
    And the screen nowhere shows "Resting"
    When the scripted journey server's process exits, and it cannot be started again
    Then the header reads "State cannot be shown yet", marked "old" in words
    And the header carries no mark
    When the scripted journey server can be started again
    Then "Reading again" shows, and no "old" mark is left
    And the header carries the mark noted as "the header's withdrawal mark", at an age of a minute or more
    When the owner opens the project list from the header's project
    And the owner types "ledger" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "ledger" of "host"
    And for 3 seconds, nothing in the header and no line of the project view carries a mark
    When the owner opens the project list from the header's project
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the header reads "State cannot be shown yet"
    And for 3 seconds, nothing in the header and no line of the project view carries a mark

  Scenario: While motion runs, the withdrawal mark rises once with its words shown from its first frame, and the header's state words stay still
    Given the scripted journey server reads the walk as running for "tracker18"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the header reads "Walk running"
    When the parts have had 2 seconds to come to rest
    And the header is watched in every frame, with its state words "State cannot be shown yet"
    And the scripted journey server stops listing read_walk_states
    Then the header carries a mark beside its state words "State cannot be shown yet", ending "· just now", noted as "the header's withdrawal mark"
    And the header's new mark showed its words and its age in the first frame it was drawn, fully opaque in every frame
    And the header's new mark rose once to its resting place within 0.4 seconds of showing, and then stood still
    And the header's state words stood still in every frame they were drawn

  Scenario: With "Pause motion" on, the withdrawal mark appears at once at its resting place with its words, and nothing moves
    Given the scripted journey server reads the walk as running for "tracker18"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the header reads "Walk running"
    When the owner presses the "Pause motion" control
    Then the "Pause motion" control reads as pressed, with "Motion paused" beside it
    When the parts have had 2 seconds to come to rest
    And the header is watched in every frame, with its state words "State cannot be shown yet"
    And the scripted journey server stops listing read_walk_states
    Then the header carries a mark beside its state words "State cannot be shown yet", ending "· just now", noted as "the header's withdrawal mark"
    And the header's new mark showed its words and its age in the first frame it was drawn, fully opaque in every frame
    And the header's new mark stood at its resting place in every frame it was drawn
    And no animation is running

  Scenario: With reduced motion on, the return mark appears at once at its resting place with its words, and nothing moves
    Given ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened with reduced motion
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the header reads "State cannot be shown yet"
    When the scripted journey server stops listing read_walk_states
    Then the header carries a mark beside its state words "State cannot be shown yet", ending "· just now", noted as "the header's withdrawal mark"
    When the parts have had 2 seconds to come to rest
    And the header is watched in every frame, with its state words "State cannot be shown yet"
    And the scripted journey server lists read_walk_states again
    Then the header carries a mark beside its state words "State cannot be shown yet", ending "· just now", in words other than the mark noted as "the header's withdrawal mark", noted as "the header's return mark"
    And the header's new mark showed its words and its age in the first frame it was drawn, fully opaque in every frame
    And the header's new mark stood at its resting place in every frame it was drawn
    And no animation is running

  Scenario: A withdrawal mark that appears while the owner types in the project list keeps the text and the focus, scrolls nothing, is not announced and reloads nothing
    Given the scripted journey server reads the walk as running for "tracker18"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the header reads "Walk running"
    When the owner opens the project list from the header's project
    And the owner types "a half-typed name" into the "Project name" field
    And the page is marked, so that a reload would show
    And the screen's scroll is noted
    And the scripted journey server stops listing read_walk_states
    Then the header carries a mark beside its state words "State cannot be shown yet", ending "· just now", noted as "the header's withdrawal mark"
    And the "Project name" field holds "a half-typed name", with focus in it
    And the screen has not scrolled
    And nothing that reads "just now" is announced
    And the page was not reloaded

  Scenario: The change-step and journey readings going and coming back give the header no mark
    Given the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step | run  |
      | plan | plan |
    And the scripted journey server reads the walk as running for "tracker18"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the header reads "Walk running"
    When the scripted journey server stops listing read_change_step
    Then right after the line "Whether a change is in flight can't be shown yet.", the change's lines draw a line carrying a mark ending "· just now", noted as "the change withdrawal line"
    And the header reads "Walk running"
    And for 3 seconds, the header carries no mark
    When the scripted journey server lists read_change_step again
    Then "Where the project stands" shows "Change in flight: 2026-12-09_x"
    And the header reads "Walk running"
    And for 3 seconds, the header carries no mark
    When the scripted journey server stops listing read_journey
    Then "Where the project stands" shows "No longer given by KensaiApp's journey server"
    And the header reads "Walk running"
    And for 3 seconds, the header carries no mark
    When the scripted journey server lists read_journey again
    Then "Where the project stands" shows "Station and seed details shown again"
    And the header reads "Walk running"
    And for 3 seconds, the header carries no mark
