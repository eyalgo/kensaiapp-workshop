Feature: A header mark gives way to the mark of its reading being withdrawn, and that one to the mark of its return

  CP-505 gives the header a mark when its state words change from one answer to the next. When the
  server stops offering read_walk_states, the header carries the mark of that withdrawal in place of
  any mark that stood, and when the reading comes back and the header's words are drawn from its
  answer again, the mark of the return takes the withdrawal mark's place (CP-592, CP-593). The
  earlier mark does not come back, and the next change of the header's words gives CP-505's mark
  again.

  Background:
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And a host instance "host" whose core/ folder holds a scripted journey server
    And the scripted journey server knows the project "tracker18"

  Scenario: Withdrawing and restoring the walk reading replaces an existing header mark with the withdrawal mark, then with the return mark
    Given the scripted journey server reads the walk as running for "tracker18"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the header reads "Walk running"
    When the scripted journey server now reads no walk as running for "tracker18"
    Then the header reads "State cannot be shown yet"
    And the header carries a mark beside its state words "State cannot be shown yet", ending "· just now", noted as "the header's answer mark"
    When the scripted journey server stops listing read_walk_states
    Then the header reads "State cannot be shown yet"
    And "Running now" shows "Which walks are running can't be shown yet."
    And right after the line "Which walks are running can't be shown yet.", "Running now" draws a line carrying a mark ending "· just now", noted as "the walks withdrawal line"
    And the header carries a mark beside its state words "State cannot be shown yet", ending "· just now", in words other than the mark noted as "the header's answer mark", noted as "the header's withdrawal mark"
    And for 3 seconds, no line of the project view carries a mark, but the line noted as "the walks withdrawal line" in "Running now", and the header carries only the mark noted as "the header's withdrawal mark"
    When the scripted journey server lists read_walk_states again
    Then the header reads "State cannot be shown yet"
    And the header carries a mark beside its state words "State cannot be shown yet", ending "· just now", in words other than the mark noted as "the header's withdrawal mark", noted as "the header's return mark"
    And the lines noted as "the header's return mark" and "the header's answer mark" differ in their words
    When the scripted journey server now reads the walk as running for "tracker18"
    Then the header reads "Walk running"
    And the header carries a mark beside its state words "Walk running", ending "· just now", in the same words as the mark noted as "the header's answer mark"
