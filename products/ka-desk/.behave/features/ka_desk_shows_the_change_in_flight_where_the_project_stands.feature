Feature: ka-desk shows the change in flight where the project stands, and gives no part to what is running

  The project screen has four parts: What waits on you, Where the project stands, Seeds not yet
  picked and Walked so far. The change in flight stands in Where the project stands, after the open
  station's lines and before the seed, drawn from read_change_step alone. It stands there with no
  station open too, and while the journey reading is not given. Under a change in flight stand its
  change request's path, the running step's role with how long the run has gone, and the rest of
  the chain, each said to be not shown yet, and nothing is guessed. The steps are not drawn: a
  screen reader is given each step the stones show, in their order, with its state and its run, in
  lines that take no space on the screen and no focus. One drawn word beside the change's name
  names each step the newest changing answer turned running or done. No walk gets a line of its
  own, and the header still says whether a walk runs. Everything the server gives is drawn as text.

  In these scenarios the instance's KensaiApp core holds a scripted journey server.

  Background:
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And a host instance "host" whose core/ folder holds a scripted journey server
    And the scripted journey server knows the project "tracker18"

  Scenario: The project screen has four parts, in this order, and none for what is running
    Given the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step | run  |
      | plan | plan |
    And the scripted journey server reads the walk as running for "tracker18"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the project view's parts are these, in this order, and no other
      | part                     |
      | What waits on you        |
      | Where the project stands |
      | Seeds not yet picked     |
      | Walked so far            |
    And the screen nowhere shows "Running now"

  Scenario: A running change stands after the open station's lines and before the seed, with three lines under it, and nothing guessed
    Given the project "tracker18" has the open station "Harbour gate", reached when "The gate opens on a named project"
    And the project "tracker18" has a picked seed "look-and-read" whose stations are
      | station        | ticked |
      | Lay the stones | yes    |
      | Harbour gate   | no     |
    And the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step  | run     |
      | audit | audit-a |
      | audit | audit-b |
    And the scripted journey server reads the walk as running for "tracker18"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the change's drawn lines read exactly, in order
      | line                                                                                      |
      | Change in flight: 2026-12-09_x                                                            |
      | Its change request's path can't be shown yet.                                             |
      | The running step's role can't be shown yet. How long the run has gone can't be shown yet. |
      | The rest of the chain can't be shown yet.                                                 |
    And in "Where the project stands", the line "Change in flight: 2026-12-09_x" stands before every line that holds "look-and-read", and after every line that holds one of these
      | words                             |
      | Open station: Harbour gate        |
      | The gate opens on a named project |
      | shukuba/harbour-gate.md           |
    And the screen nowhere shows "Its place in the chain can't be shown yet."
    And the screen names no role
    And the screen offers no control that stops a walk

  Scenario: A running change whose name the server does not give stands with no station open, in today's words
    Given the scripted journey server reads a change with no name as running for "tracker18", waiting on
      | step | run  |
      | plan | plan |
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the change's drawn lines read exactly, in order
      | line                                                                                      |
      | A change is in flight, but its name can't be shown.                                       |
      | Its change request's path can't be shown yet.                                             |
      | The running step's role can't be shown yet. How long the run has gone can't be shown yet. |
      | The rest of the chain can't be shown yet.                                                 |
    And in "Where the project stands", the line "A change is in flight, but its name can't be shown." stands before every line that holds "No seed is picked.", and after every line that holds one of these
      | words               |
      | No station is open. |

  Scenario: A change with no step under way says so, and its second line keeps only how long the run has gone
    Given the scripted journey server reads the change "2026-12-09_x" as having no step pending for "tracker18"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the change's drawn lines read exactly, in order
      | line                                          |
      | Change in flight: 2026-12-09_x                |
      | No step is under way.                         |
      | Its change request's path can't be shown yet. |
      | How long the run has gone can't be shown yet. |
      | The rest of the chain can't be shown yet.     |
    And the screen nowhere shows "The running step's role"

  Scenario: No step pending and no change named says no change is in flight, with only how long the run has gone under it
    Given the scripted journey server reads no change as having a step pending for "tracker18"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the change's drawn lines read exactly, in order
      | line                                          |
      | No change is in flight.                       |
      | How long the run has gone can't be shown yet. |

  Scenario Outline: A change walk that ended, or has no state file, says no change is in flight, and nothing under it
    Given the scripted journey server reads the change walk's state for "tracker18" as "<status>"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the change's drawn lines read exactly, in order
      | line                    |
      | No change is in flight. |
    And the screen nowhere shows "Nothing is running"

    Examples:
      | status        |
      | ended         |
      | no-state-file |

  Scenario Outline: A change walk's state the server could not use is said in today's words, with its state file's path
    Given the scripted journey server reads the change walk's state for "tracker18" as "<status>"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Where the project stands" shows "The change's state can't be shown from this file:"
    And "Where the project stands" shows the path of the change walk's state file, with "Copy path"
    And "Where the project stands" nowhere shows "No change is in flight."

    Examples:
      | status            |
      | unreadable        |
      | not-a-change-walk |

  Scenario: Before read_change_step answers, the change's place says the journey is being read, and never that no change is in flight
    Given the scripted journey server takes 1.5 seconds to answer read_change_step for "tracker18"
    And the scripted journey server takes 1.5 seconds to answer read_walk_states for "tracker18"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Where the project stands" does not yet show "No change is in flight."
    And the header reads "State cannot be shown yet"
    And the change's drawn lines read exactly, in order
      | line                    |
      | No change is in flight. |
    And the screen nowhere shows "Nothing is running"

  Scenario: A change reading not given is said in today's words where the change stands
    Given the scripted journey server does not list read_change_step
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the change's drawn lines read exactly, in order
      | line                                              |
      | Whether a change is in flight can't be shown yet. |

  Scenario: A change reading never taken before the server is lost says in today's words that the server can't be reached
    Given the scripted journey server takes 30 seconds to answer read_change_step for "tracker18"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    When the scripted journey server's process exits, and it cannot be started again
    Then the header reads "State cannot be shown yet", marked "old" in words
    And "Where the project stands" shows "Whether a change is in flight can't be shown, because ka-desk can't reach KensaiApp's journey server."

  Scenario: While the journey reading is not given, the change still stands in Where the project stands
    Given the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step | run  |
      | plan | plan |
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    When the scripted journey server stops listing read_journey
    Then words in "Where the project stands" read "just now"
    And "Where the project stands" nowhere shows "No station is open."
    And the change's drawn lines read exactly, in order
      | line                                                                                      |
      | Change in flight: 2026-12-09_x                                                            |
      | Its change request's path can't be shown yet.                                             |
      | The running step's role can't be shown yet. How long the run has gone can't be shown yet. |
      | The rest of the chain can't be shown yet.                                                 |

  Scenario: A screen reader is given every step of five audits running at once, in the stones' order, in lines that take no space and no focus
    Given the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step  | run     |
      | plan  | plan    |
      | audit | audit-a |
      | audit | audit-b |
      | audit | audit-c |
      | audit | audit-d |
      | audit | audit-e |
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And a screen reader is given these steps among the change's lines, in this order
      | step  | state   | run     |
      | plan  | running |         |
      | audit | running | audit-a |
      | audit | running | audit-b |
      | audit | running | audit-c |
      | audit | running | audit-d |
      | audit | running | audit-e |
    And every line of a step or its run among the change's lines takes no space on the screen, takes no focus and is no Tab stop
    And no line of a step or its run among the change's lines is drawn

  Scenario: One drawn word beside the change's name names the steps the newest changing answer turned running or done, in the stones' order, and a later change of step replaces it
    Given the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step  | run   |
      | plan  | plan  |
      | build | build |
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Where the project stands" shows "Change in flight: 2026-12-09_x"
    And for 3 seconds, the change's drawn lines draw no word of a step's change
    When the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step   | run    |
      | review | review |
      | build  | build  |
    Then within 2 seconds, the change's drawn lines draw the one word "plan done, review running · just now"
    And a screen reader is given these steps among the change's lines, in this order
      | step   | state   | run |
      | plan   | done    |     |
      | build  | running |     |
      | review | running |     |
    When the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step   | run    |
      | review | review |
      | build  | build  |
      | close  | close  |
    Then within 2 seconds, the change's drawn lines draw the one word "close running · just now"

  Scenario: Another change in flight takes the word away, and its name carries the mark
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
    Then within 2 seconds, the change's drawn lines draw the one word "review running · just now"
    When the scripted journey server now reads the change "2026-12-09_b" as running for "tracker18", waiting on
      | step | run  |
      | plan | plan |
    Then the line "Change in flight: 2026-12-09_b" in "Where the project stands" carries a mark ending "· just now"
    And the change's drawn lines draw no word of a step's change

  Scenario: A step is named once however many runs it has, and a new run of a step already running reads as that step running
    Given the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step | run  |
      | plan | plan |
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Where the project stands" shows "Change in flight: 2026-12-09_x"
    When the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step  | run     |
      | plan  | plan    |
      | audit | audit-a |
      | audit | audit-b |
      | audit | audit-c |
    Then within 2 seconds, the change's drawn lines draw the one word "audit running · just now"
    When the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step  | run     |
      | plan  | plan    |
      | plan  | plan-2  |
      | audit | audit-a |
      | audit | audit-b |
      | audit | audit-c |
    Then within 2 seconds, the change's drawn lines draw the one word "plan running · just now"

  Scenario: A step that leaves with no step taking its place gives the removal line as the last of the change's lines, and its word goes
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
    Then within 2 seconds, the change's drawn lines draw the one word "review running · just now"
    When the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step | run  |
      | plan | plan |
    Then the change's lines end with the line "Something shown here before is no longer given · just now"
    And the change's drawn lines draw no word of a step's change
    And a screen reader is given these steps among the change's lines, in this order
      | step | state   | run |
      | plan | running |     |

  Scenario: The change's removal line and the journey's removal line stand in the part together
    Given the project "tracker18" has the open station "Walk it", with no reached-when
    And the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step   | run    |
      | plan   | plan   |
      | review | review |
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Where the project stands" shows "Open station: Walk it"
    And a screen reader is given "Step: review" among the change's lines
    When the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step | run  |
      | plan | plan |
    Then the change's lines end with the line "Something shown here before is no longer given · just now"
    When the open station "Walk it" leaves the scripted journey server's answer for "tracker18"
    Then the line "No station is open." in "Where the project stands" carries a mark ending "· just now"
    And "Where the project stands" draws the line "Something shown here before is no longer given · just now" twice, once as the last of the change's lines and once after them
    And the change's lines end with the line "Something shown here before is no longer given · just now"

  Scenario: While motion runs, the word rises once with its words shown from its first frame, and the stone of the step moves in the same view
    Given the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step  | run   |
      | plan  | plan  |
      | build | build |
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Where the project stands" shows "Change in flight: 2026-12-09_x"
    When the parts have had 2 seconds to come to rest
    And the mark on the line "plan done, review running" in "Where the project stands" is watched for
    And the scene's stones, gates and posts are watched in every frame
    And the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step   | run    |
      | review | review |
      | build  | build  |
    Then the mark showed with its word and its age in its first frame, fully opaque in every frame
    And the mark rose to its resting place within 0.4 seconds of showing, and then stood still
    And the stone of "review" moved once, starting in the view in which the line "plan done, review running" in "Where the project stands" first carried a mark, and came to rest within 0.4 seconds of that view

  Scenario: With "Pause motion" on, the word appears at once at its resting place, and nothing moves
    Given the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step | run  |
      | plan | plan |
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Where the project stands" shows "Change in flight: 2026-12-09_x"
    When the owner presses the "Pause motion" control
    Then the "Pause motion" control reads as pressed, with "Motion paused" beside it
    When the parts have had 2 seconds to come to rest
    And the mark on the line "review running" in "Where the project stands" is watched for
    And the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step   | run    |
      | plan   | plan   |
      | review | review |
    Then the mark showed with its word and its age in its first frame, fully opaque in every frame
    And the mark stood at its resting place in every frame it was drawn
    And no animation is running

  Scenario: With reduced motion on, the word appears at once at its resting place, its age moves on without moving it, and nothing moves
    Given the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step | run  |
      | plan | plan |
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened with reduced motion
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Where the project stands" shows "Change in flight: 2026-12-09_x"
    When the parts have had 2 seconds to come to rest
    And the mark on the line "review running" in "Where the project stands" is watched for
    And the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step   | run    |
      | plan   | plan   |
      | review | review |
    Then the mark showed with its word and its age in its first frame, fully opaque in every frame
    And the mark stood at its resting place in every frame it was drawn
    When the mark on the line "review running" in "Where the project stands" is watched until its age reads "1 min ago"
    Then the mark's age went from "just now" to "1 min ago" while it was watched, and the mark did not move
    And no animation is running

  Scenario: No walk gets a line of its own, whichever walk runs, and the header and the title still say a walk runs
    Given the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step | run  |
      | plan | plan |
    And the scripted journey server reads the walk, the change walk, the owed moves and the product documents as running for "tracker18"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the header reads "Walk running"
    And the window's title names "tracker18" and "Walk running"
    And the change's drawn lines read exactly, in order
      | line                                                                                      |
      | Change in flight: 2026-12-09_x                                                            |
      | Its change request's path can't be shown yet.                                             |
      | The running step's role can't be shown yet. How long the run has gone can't be shown yet. |
      | The rest of the chain can't be shown yet.                                                 |
    And the page holds none of these words, seen or for a screen reader
      | words                                      |
      | Nothing is running                         |
      | The walk is running.                       |
      | The change is running.                     |
      | The owed moves are running.                |
      | Writing the product documents is running.  |
      | walk-step-specs                            |
      | walk-run-specs                             |
      | change-walk-step-design                    |
      | owed-step-cut                              |
      | Retire the cut seed                        |
      | docs-step-prd                              |
      | PRD-for-the-walk.md                        |
      | chain-walk-tracker18-state.json            |
      | chain-tracker18-change-state.json          |
      | build-idea-tracker18-state.json            |
    And the screen offers no control that stops a walk

  Scenario: A walk running that is not the change's own, with no change in flight, adds nothing but the header's words
    Given the scripted journey server reads the walk as running for "tracker18"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the header reads "Walk running"
    And the change's drawn lines read exactly, in order
      | line                    |
      | No change is in flight. |
    And the page holds none of these words, seen or for a screen reader
      | words                           |
      | Nothing is running              |
      | The walk is running.            |
      | specs                           |
      | chain-walk-tracker18-state.json |

  Scenario: A change's name, a step's name and a run's name that hold markup are drawn as their characters, and add no element
    Given the scripted journey server reads the change "<img src=x onerror=alert(1)>" as running for "tracker18", waiting on
      | step  | run                 |
      | plan  | plan                |
      | audit | <b>audit-bold</b>   |
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Where the project stands" shows "Change in flight: <img src=x onerror=alert(1)>"
    And the screen shows the characters "<img src=x onerror=alert(1)>" and they add no element to the page
    And a screen reader is given these steps among the change's lines, in this order
      | step  | state   | run               |
      | plan  | running |                   |
      | audit | running | <b>audit-bold</b> |
    When the scripted journey server now reads the change "<img src=x onerror=alert(1)>" as running for "tracker18", waiting on
      | step         | run          |
      | plan         | plan         |
      | audit        | <b>audit-bold</b> |
      | <i>close</i> | close        |
    Then within 2 seconds, the change's drawn lines draw the one word "<i>close</i> running · just now"
    And the page holds no element "b" or "i"
