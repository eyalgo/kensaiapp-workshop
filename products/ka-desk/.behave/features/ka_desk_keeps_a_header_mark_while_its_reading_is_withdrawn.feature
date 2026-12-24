Feature: A header mark is hidden while its reading is unavailable and returns with that reading

  CP-505 and CP-506 allow a header mark only beside state words drawn from an answer.
  CP-508 ends a mark only when its line changes or leaves, or the owner switches project;
  temporarily withdrawing the reading hides its mark without treating availability as a
  new change of state (CP-502).

  Background:
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And a host instance "host" whose core/ folder holds a scripted journey server
    And the scripted journey server knows the project "tracker18"

  Scenario: Withdrawing and restoring the walk reading hides and restores an existing header mark
    Given the scripted journey server reads the walk as running for "tracker18"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the header reads "Walk running"
    When the scripted journey server now reads no walk as running for "tracker18"
    Then the header reads "State cannot be shown yet"
    And the header carries a mark beside its state words "State cannot be shown yet", ending "· just now"
    When the scripted journey server stops listing read_walk_states
    Then the header reads "State cannot be shown yet"
    And "Running now" shows "Which walks are running can't be shown yet."
    And right after the line "Which walks are running can't be shown yet.", "Running now" draws a line carrying a mark ending "· just now", noted as "the walks withdrawal line"
    And for 3 seconds, nothing in the header and no line of the project view carries a mark, but the line noted as "the walks withdrawal line" in "Running now"
    When the scripted journey server lists read_walk_states again
    Then the header carries a mark beside its state words "State cannot be shown yet", ending "· just now"
