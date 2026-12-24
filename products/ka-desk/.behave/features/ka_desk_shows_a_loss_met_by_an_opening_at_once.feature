Feature: ka-desk shows the open project as lost at once when the reading that opens a project meets its server lost

  When the owner opens a project and the reading that opens it meets the journey server of the
  project already open lost, the open project counts as lost in that same step. The view drawn
  right after it shows the loss as any loss shows: every held reading marked "Old", the lost line,
  and the header and the window's title marked "Old". The loss ends the same way, at the first usable
  answer. The opening itself behaves as it always has: it opens nothing, the "Project name" field
  keeps the typed name with focus in it, and the project already open stays open.

  In these scenarios the instance's KensaiApp core holds a scripted journey server. A reading that
  gets no answer within ka-desk's deadline counts as the server lost; the next time ka-desk asks, it
  starts the server again, and the server answers.

  Background:
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And a host instance "host" whose core/ folder holds a scripted journey server
    And the scripted journey server knows the project "tracker18"
    And the scripted journey server knows the project "ledger"

  Scenario: An opening of another project on the same core whose reading is lost shows the open project lost at once
    Given the scripted journey server reads the walk as running for "tracker18"
    And the scripted journey server never answers read_journey for "ledger" in time
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the window's title reads exactly "tracker18 — Walk running"
    When the window's title is watched from now on
    And the owner opens the project list from the header's project
    And the owner types "ledger" into the "Project name" field and presses Enter
    Then within 60 seconds, the window's title read exactly "tracker18 — Walk running · Old" while it was watched
    And the window's title reads exactly "tracker18 — Walk running"

  Scenario: An opening whose reading is lost opens nothing, keeps the typed name with focus in its field, and leaves the open project open
    Given the scripted journey server reads the walk as running for "tracker18"
    And the scripted journey server never answers read_journey for "ledger" in time
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    When the owner opens the project list from the header's project
    And the owner types "ledger" into the "Project name" field and presses Enter
    Then once the opening of "ledger" has ended, the project view is still on "tracker18", and the "Project name" field holds "ledger", with focus in it
