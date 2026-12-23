Feature: A live reading keeps usable focus and scroll

  CP-531 keeps an existing reading target or later copy control through updates.
  Deliberately focusing the reading target here isolates retention from the new
  automatic opening target; the opening scenarios prove that separate operation.

  Background:
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And a host instance "host" whose core/ folder holds a scripted journey server
    And the scripted journey server knows the project "tracker18"
    And the project "tracker18" has the open station "Harbour gate", reached when "The gate opens"
    And ka-desk has been opened, has listed the folder "host" and has been quit

  Scenario Outline: A surviving target keeps focus and scroll through an update, loss and recovery — <target>
    When ka-desk is opened with reduced motion
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    When the owner focuses the surviving <target> and notes scroll
    And connection announcements are watched
    And the project "tracker18" gains the open station "Lantern bridge" on the scripted journey server
    Then within 2 seconds, the project view shows the open station "Lantern bridge"
    And the surviving keyboard target and scroll are unchanged
    When the scripted journey server's process exits, and it cannot be started again
    Then the project view shows the open station "Harbour gate", marked "old" in words
    And a connection loss announcement names the affected instance
    And the surviving keyboard target and scroll are unchanged
    When the scripted journey server can be started again
    Then "Reading again" shows, and no "old" mark is left
    And a connection recovery announcement names the affected instance
    And the surviving keyboard target and scroll are unchanged

    Examples:
      | target       |
      | reading line |
      | copy control |
