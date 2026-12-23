Feature: Opening a project starts keyboard reading at its leading line

  CP-526, CP-527, CP-528, CP-529, CP-530 and CP-537. The reading is
  qualified: it never says that nothing waits beyond what the server can show.
  Each opening is through the real test build and a scripted journey server.

  Background:
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And a host instance "host" whose core/ folder holds a scripted journey server
    And the scripted journey server knows the project "tracker18"
    And the scripted journey server knows the project "other"
    And the project "tracker18" has the open station "Harbour gate", reached when "The gate opens"
    And ka-desk has been opened, has listed the folder "host" and has been quit

  Scenario Outline: The leading reading line receives immediate visible non-action focus — <mode>
    When the owner prepares a keyboard opening with <mode>
    And the first painted project reading is watched
    And the owner opens tracker18 using <input>
    Then the project view is the body, on the project "tracker18" of "host"
    And the first painted reading focused the qualified leading line, fully opaque with its whole ring
    And Enter and Space on the leading reading line perform no action
    And actual Tab and reverse Tab reach the offered reading controls before the header

    Examples:
      | mode           | input   |
      | motion on      | Enter   |
      | motion on      | pointer |
      | pause on       | Enter   |
      | reduced motion | Enter   |
      | narrow reflow  | Enter   |
      | double text    | Enter   |

  Scenario Outline: A successful opening through the list returns to the leading reading — <project>
    When ka-desk is opened with reduced motion
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    When the owner opens the project list from the header's project
    And the first painted project reading is watched
    And the owner types "<project>" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "<project>" of "host"
    And the list is closed and the qualified leading reading line has focus

    Examples:
      | project   |
      | tracker18 |
      | other     |

