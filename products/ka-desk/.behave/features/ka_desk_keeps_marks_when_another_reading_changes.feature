Feature: A change elsewhere does not end a mark on the same project

  CP-508 ends a mark only when its own line changes or leaves, or the owner switches
  project. An unrelated answer and opening the same project again end neither a mark
  on a surviving line nor the latest unnamed removal line.

  Background:
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And a host instance "host" whose core/ folder holds a scripted journey server
    And the scripted journey server knows the project "tracker18"

  Scenario: A station mark and an unnamed removal line survive another reading changing and the same project opening again
    Given the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step   | run            |
      | plan   | plan-session   |
      | review | review-session |
    And the scripted journey server reads the walk as running for "tracker18"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And a screen reader is given "Step: review" among the change's lines
    When the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step | run          |
      | plan | plan-session |
    Then the change's lines no longer hold "Step: review" and end with exactly one unnamed removal line marked "· just now", naming none of
      | name           |
      | review         |
      | review-session |
      | 2026-12-09_x   |
      | plan           |
      | plan-session   |
    When the project "tracker18" gains the open station "Lantern bridge" on the scripted journey server
    Then the line "Open station: Lantern bridge" in "Where the project stands" carries a mark ending "· just now"
    And the change's lines end with exactly one unnamed removal line marked "· just now", naming none of
      | name           |
      | review         |
      | review-session |
      | 2026-12-09_x   |
      | plan           |
      | plan-session   |
    When the owner opens the project list from the header's project
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the line "Open station: Lantern bridge" in "Where the project stands" carries a mark ending "· just now"
    And the change's lines end with exactly one unnamed removal line marked "· just now", naming none of
      | name           |
      | review         |
      | review-session |
      | 2026-12-09_x   |
      | plan           |
      | plan-session   |
    When the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step  | run           |
      | close | close-session |
    Then the change's drawn lines draw the one word "plan done, review done, close running · just now"
    And a screen reader is given these steps among the change's lines, in this order
      | step   | state   | run |
      | plan   | done    |     |
      | review | done    |     |
      | close  | running |     |
    And the line "Open station: Lantern bridge" in "Where the project stands" carries a mark ending "· just now"
