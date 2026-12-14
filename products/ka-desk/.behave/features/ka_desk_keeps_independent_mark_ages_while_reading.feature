Feature: Each difference keeps its own first-shown age during keyboard reading

  CP-538: another item changing and ordinary polls cannot reset an older mark.
  The two independently named steps and their words are read through the browser.

  Scenario: An older step mark keeps its age when a different step is first shown
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And a host instance "host" whose core/ folder holds a scripted journey server
    And the scripted journey server knows the project "tracker18"
    And the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step | run  |
      | plan | plan |
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened with reduced motion
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Running now" shows "Step: plan"
    When the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step   | run    |
      | plan   | plan   |
      | review | review |
    Then the line "Step: review" in "Running now" carries a mark ending "· just now"
    When the mark on the line "Step: review" in "Running now" is watched until its age reads "1 min ago"
    Then the mark's age went from "just now" to "1 min ago" while it was watched, and the mark did not move
    When the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step   | run    |
      | plan   | plan   |
      | review | review |
      | close  | close  |
    Then the line "Step: close" in "Running now" carries a mark ending "· just now"
    And the line "Step: review" in "Running now" carries a mark ending "· 1 min ago"
    And no animation is running
