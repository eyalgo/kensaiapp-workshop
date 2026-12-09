Feature: ka-desk tells two steps of the same name apart by the server's run name, in words that never say "run"

  Where two or more steps the change walk waits on share a name, the line under each one shows the
  server's run name for that step, exactly as given and drawn as text. The line's own words, all of
  it but the server's value, hold no form of the word "run" in any letter case, because the product
  rejects that word for a change's work. The server's value is never changed, even when it holds
  "run" itself. A step whose name no other step shares shows no such line.

  In these scenarios the instance's KensaiApp core holds a scripted journey server.

  Background:
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And a host instance "host" whose core/ folder holds a scripted journey server
    And the scripted journey server knows the project "tracker18"

  Scenario: The line under each same-named step shows its run name as given, and its own words hold no "run"
    Given the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step  | run     |
      | audit | audit-a |
      | audit | audit-b |
      | plan  | run-1   |
      | plan  | run-2   |
      | merge | merge-a |
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the project view shows "2026-12-09_x"
    And a line shows each of these run names exactly as given, and none of those lines holds a form of "run" in its own words
      | run     |
      | audit-a |
      | audit-b |
      | run-1   |
      | run-2   |
    And the screen nowhere shows "merge-a"
