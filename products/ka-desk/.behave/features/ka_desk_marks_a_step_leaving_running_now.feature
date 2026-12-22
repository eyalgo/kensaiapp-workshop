Feature: Running now marks a step leaving without naming what the reading no longer gives

  CP-504 and CP-506 apply to Running now as well as Where the project stands. The removal
  line comes after the change and walk lines, and a later removal replaces it rather than
  adding a second line. Unchanged lines keep their words without acquiring a new mark.

  Background:
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And a host instance "host" whose core/ folder holds a scripted journey server
    And the scripted journey server knows the project "tracker18"

  Scenario: Successive steps leaving Running now replace one unnamed removal line after the change and walk lines
    Given the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step   | run            |
      | plan   | plan-session   |
      | review | review-session |
    And the scripted journey server reads the walk as running for "tracker18"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Running now" shows "Step: review"
    When the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step | run          |
      | plan | plan-session |
    Then "Running now" ends with exactly one unnamed removal line marked "· just now", naming none of
      | name           |
      | review         |
      | review-session |
      | 2026-12-09_x   |
      | plan           |
      | plan-session   |
    And "Running now" nowhere shows "Step: review"
    And the line "Change in flight: 2026-12-09_x" in "Running now" carries no mark
    And the line "Step: plan" in "Running now" carries no mark
    When the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step | run |
    Then "Running now" no longer shows "Step: plan" and ends with exactly one unnamed removal line marked "· just now", naming none of
      | name           |
      | review         |
      | review-session |
      | 2026-12-09_x   |
      | plan           |
      | plan-session   |
    And "Running now" nowhere shows "Step: plan"
