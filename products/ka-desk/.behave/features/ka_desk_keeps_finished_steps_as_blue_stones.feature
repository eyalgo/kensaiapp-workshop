Feature: ka-desk keeps the steps it saw running and shows the ones the walk went past as done

  While a project is open, ka-desk keeps each step of the change in flight that an answer gave it
  running. A step is done once a later answer for the same change gives no entry for it and gives
  a step that was not given beside it. A done step is one blue stone with no ball, where its stone
  stood, and a screen reader is given its line, at the change's place in Where the project stands,
  with the word "done". A step that leaves with no step taking its place is not done, and leaves
  at once. A step given again is running again. A
  step one of whose runs is still given is still running. Nothing turns done while the reading is
  old, nor on an answer that names no change. The kept steps last while the same project stays
  open, and go when the change in flight is another one or another project is opened.

  In these scenarios the instance's KensaiApp core holds a scripted journey server.

  Background:
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And a host instance "host" whose core/ folder holds a scripted journey server
    And the scripted journey server knows the project "tracker18"

  Scenario: A step the walk goes past stays as one blue stone at its place, and its line says done
    Given the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step  | run   |
      | plan  | plan  |
      | build | build |
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And a screen reader is given "Step: plan" among the change's lines
    When the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step   | run    |
      | review | review |
      | build  | build  |
    Then within 2 seconds, a screen reader is given these steps among the change's lines, in this order
      | step   | state   | run |
      | plan   | done    |     |
      | build  | running |     |
      | review | running |     |
    And the change's drawn lines draw the one word "plan done, review running · just now"
    And the scene draws these stones, from near to far
      | name   |
      | plan   |
      | build  |
      | review |
    And the scene draws one stone for "plan", blue with no ball on it
    And the stone of "build" is light with an ink ring, and a ball stands on it
    And the stone of "review" is light with an ink ring, and a ball stands on it
    And the blue stone of "plan" holds at least 3 to 1 against the scene around it
    And the scene and everything in it are hidden from assistive technology
    And the screen offers no move control and no answer field

  Scenario: A done step stays done through an answer with no steps, and a step with nothing taking its place leaves
    Given the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step | run  |
      | plan | plan |
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And a screen reader is given "Step: plan" among the change's lines
    When the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step   | run    |
      | review | review |
    Then a screen reader is given these steps among the change's lines, in this order
      | step   | state   | run |
      | plan   | done    |     |
      | review | running |     |
    When the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step | run |
    Then the change's lines end with exactly one unnamed removal line marked "· just now", naming none of
      | name         |
      | review       |
      | plan         |
      | 2026-12-09_x |
    And "Where the project stands" nowhere shows "Step: review"
    And a screen reader is given these steps among the change's lines, in this order
      | step | state | run |
      | plan | done  |     |
    And the scene draws these stones, from near to far
      | name |
      | plan |
    And the scene draws one stone for "plan", blue with no ball on it

  Scenario: A step that left turns done when a later answer shows the walk went past it
    Given the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step   | run    |
      | plan   | plan   |
      | review | review |
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And a screen reader is given "Step: review" among the change's lines
    When the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step | run  |
      | plan | plan |
    Then a screen reader is given these steps among the change's lines, in this order
      | step | state   | run |
      | plan | running |     |
    And "Where the project stands" nowhere shows "Step: review"
    When the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step  | run   |
      | close | close |
    Then a screen reader is given these steps among the change's lines, in this order
      | step   | state   | run |
      | plan   | done    |     |
      | review | done    |     |
      | close  | running |     |
    And the change's drawn lines draw the one word "plan done, review done, close running · just now"
    And the scene draws these stones, from near to far
      | name   |
      | plan   |
      | review |
      | close  |
    And the scene draws one stone for "plan", blue with no ball on it
    And the scene draws one stone for "review", blue with no ball on it
    And the stone of "close" is light with an ink ring, and a ball stands on it

  Scenario: A done step given again is running again at its place
    Given the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step | run  |
      | plan | plan |
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And a screen reader is given "Step: plan" among the change's lines
    When the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step   | run    |
      | review | review |
    Then a screen reader is given these steps among the change's lines, in this order
      | step   | state   | run |
      | plan   | done    |     |
      | review | running |     |
    When the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step  | run   |
      | plan  | plan  |
      | close | close |
    Then a screen reader is given these steps among the change's lines, in this order
      | step   | state   | run |
      | plan   | running |     |
      | review | done    |     |
      | close  | running |     |
    And the change's drawn lines draw the one word "plan running, review done, close running · just now"
    And the scene draws these stones, from near to far
      | name   |
      | plan   |
      | review |
      | close  |
    And the stone of "plan" is light with an ink ring, and a ball stands on it
    And the scene draws one stone for "review", blue with no ball on it

  Scenario: A step stays running while one of its runs is still given, and turns done as one stone and one line when none is
    Given the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step | run   |
      | plan | run-1 |
      | plan | run-2 |
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And a screen reader is given "Identified as run-2" among the change's lines
    When the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step | run   |
      | plan | run-1 |
    Then the change's lines end with exactly one unnamed removal line marked "· just now", naming none of
      | name  |
      | run-2 |
      | plan  |
    And "Where the project stands" nowhere shows "run-2"
    And a screen reader is given these steps among the change's lines, in this order
      | step | state   | run |
      | plan | running |     |
    And the stone of "plan" is light with an ink ring, and a ball stands on it
    When the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step   | run    |
      | review | review |
    Then a screen reader is given these steps among the change's lines, in this order
      | step   | state   | run |
      | plan   | done    |     |
      | review | running |     |
    And "Where the project stands" nowhere shows "run-1"
    And the scene draws one stone for "plan", blue with no ball on it

  Scenario: An answer that names no change hides the kept steps and keeps them, and another change takes them away
    Given the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step | run  |
      | plan | plan |
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And a screen reader is given "Step: plan" among the change's lines
    When the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step   | run    |
      | review | review |
    Then a screen reader is given these steps among the change's lines, in this order
      | step   | state   | run |
      | plan   | done    |     |
      | review | running |     |
    When the scripted journey server now reads a change with no name as running for "tracker18"
    Then a screen reader is given no step among the change's lines
    And the scene draws no stone
    When the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step   | run    |
      | review | review |
    Then a screen reader is given these steps among the change's lines, in this order
      | step   | state   | run |
      | plan   | done    |     |
      | review | running |     |
    And the scene draws one stone for "plan", blue with no ball on it
    When the scripted journey server now reads the change "2026-12-09_b" as running for "tracker18", waiting on
      | step  | run   |
      | plan  | plan  |
      | build | build |
    Then "Where the project stands" shows "Change in flight: 2026-12-09_b"
    And a screen reader is given these steps among the change's lines, in this order
      | step  | state   | run |
      | plan  | running |     |
      | build | running |     |
    And the stone of "plan" is light with an ink ring, and a ball stands on it
    And the stone of "build" is light with an ink ring, and a ball stands on it

  Scenario: Kept steps last through the same project opened again, and go when another project is opened
    Given the scripted journey server knows the project "ledger"
    And the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step | run  |
      | plan | plan |
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And a screen reader is given "Step: plan" among the change's lines
    When the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step   | run    |
      | review | review |
    Then a screen reader is given these steps among the change's lines, in this order
      | step   | state   | run |
      | plan   | done    |     |
      | review | running |     |
    When the owner opens the project "tracker18" again from the header's project with the keyboard alone
    Then the project view is the body, on the project "tracker18" of "host"
    And a screen reader is given these steps among the change's lines, in this order
      | step   | state   | run |
      | plan   | done    |     |
      | review | running |     |
    And the scene draws one stone for "plan", blue with no ball on it
    When the owner opens the project list from the header's project
    And the owner types "ledger" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "ledger" of "host"
    When the owner opens the project list from the header's project
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And a screen reader is given these steps among the change's lines, in this order
      | step   | state   | run |
      | review | running |     |
    And "Where the project stands" nowhere shows "Step: plan"
    And the scene draws these stones, from near to far
      | name   |
      | review |

  Scenario: While the server is lost the done stones stay as last drawn and nothing turns done, and the first answer after counts
    Given the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step | run  |
      | plan | plan |
    And the scripted journey server reads the walk as running for "tracker18"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And a screen reader is given "Step: plan" among the change's lines
    When the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step   | run    |
      | review | review |
    Then a screen reader is given these steps among the change's lines, in this order
      | step   | state   | run |
      | plan   | done    |     |
      | review | running |     |
    When the scripted journey server's process exits, and it cannot be started again
    Then the header reads "Walk running", marked "old" in words
    When the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step  | run   |
      | close | close |
    Then for 3 seconds, a screen reader is not given the step "review" as "done"
    And for 1 seconds, a screen reader is still given the step "plan" as "done"
    And "Where the project stands" nowhere shows "Step: close"
    And the scene draws one stone for "plan", blue with no ball on it
    When the scripted journey server can be started again
    Then "Reading again" shows, and no "old" mark is left
    And a screen reader is given these steps among the change's lines, in this order
      | step   | state   | run |
      | plan   | done    |     |
      | review | done    |     |
      | close  | running |     |
    And the scene draws one stone for "review", blue with no ball on it

  Scenario: With macOS reduced motion on, a step that turns done turns blue where it stands, and nothing moves
    Given the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step | run  |
      | plan | plan |
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened with reduced motion in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And a screen reader is given "Step: plan" among the change's lines
    When the parts have had 2 seconds to come to rest
    And the scene's stones, gates and posts are watched in every frame
    And the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step   | run    |
      | review | review |
    Then the change's drawn lines draw the one word "plan done, review running · just now"
    And the stone of "plan" stood in every frame where it stood before, and is now one blue stone with no ball on it
    And the stone of "review" stood at one place in every frame it was drawn, the next place farther than the stone of "plan"
    And a screen reader is given these steps among the change's lines, in this order
      | step   | state   | run |
      | plan   | done    |     |
      | review | running |     |
    And no animation is running

  Scenario: A step turning done is not announced, and the owner's typing keeps its text and its focus
    Given the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step | run  |
      | plan | plan |
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And a screen reader is given "Step: plan" among the change's lines
    When the owner opens the project list from the header's project
    And the owner types "led" into the "Project name" field
    And the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step   | run    |
      | review | review |
    Then a screen reader is given these steps among the change's lines, in this order
      | step   | state   | run |
      | plan   | done    |     |
      | review | running |     |
    And the "Project name" field holds "led", with focus in it
    And nothing on the page announces "done"
    And nothing that reads "just now" is announced

  Scenario: A done step's name is shown as its characters, and adds no element
    Given the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step                         | run  |
      | <img src=x onerror=alert(1)> | plan |
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And a screen reader is given "Step: <img src=x onerror=alert(1)>" among the change's lines
    When the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step   | run    |
      | review | review |
    Then a screen reader is given these steps among the change's lines, in this order
      | step                         | state   | run |
      | <img src=x onerror=alert(1)> | done    |     |
      | review                       | running |     |
    And the screen shows the characters "<img src=x onerror=alert(1)>" and they add no element to the page
