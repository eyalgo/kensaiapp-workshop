Feature: The change in flight marks a step leaving without naming what the reading no longer gives

  CP-504 and CP-506 apply to the change's lines as well as the rest of Where the project stands.
  When a step leaves with no step taking its place, the change's lines end with one line saying
  that something shown here before is no longer given, and a later removal replaces it rather than
  adding a second line. The change's name keeps its words without acquiring a new mark, and the
  drawn word that called the step running goes.

  Background:
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And a host instance "host" whose core/ folder holds a scripted journey server
    And the scripted journey server knows the project "tracker18"

  Scenario: Successive steps leaving replace one unnamed removal line, the last of the change's lines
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
    Then the change's lines end with exactly one unnamed removal line marked "· just now", naming none of
      | name           |
      | review         |
      | review-session |
      | 2026-12-09_x   |
      | plan           |
      | plan-session   |
    And "Where the project stands" nowhere shows "Step: review"
    And the line "Change in flight: 2026-12-09_x" in "Where the project stands" carries no mark
    And the change's drawn lines draw no word of a step's change
    When the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step | run |
    Then the change's lines no longer hold "Step: plan" and end with exactly one unnamed removal line marked "· just now", naming none of
      | name           |
      | review         |
      | review-session |
      | 2026-12-09_x   |
      | plan           |
      | plan-session   |
    And "Where the project stands" nowhere shows "Step: plan"
