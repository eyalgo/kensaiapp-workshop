Feature: ka-desk checks that the tools KensaiApp needs are on the Mac

  ka-desk needs Claude Code, git and uv, found on the PATH the owner's login shell gives it.
  While one is missing, the body is the missing-tools screen. It names each missing tool, points
  to KensaiApp's address and offers "Check again". ka-desk runs none of the tools, reads no
  version and installs nothing.

  Each scenario runs ka-desk's test build and reads its page in Chromium, on a Mac made for the
  scenario: its login shell, its PATH and its folders are fixtures, and nothing is read from the
  computer the scenario runs on.

  Scenario Outline: A missing tool is named alone, with KensaiApp's address and "Check again" — <tool>
    Given a Mac whose login shell's PATH holds every tool but "<tool>"
    When ka-desk is opened
    Then the body is the missing-tools screen
    And the missing-tools screen names "<tool>" alone
    And the screen shows KensaiApp's address in full, as a link, with a control that copies it
    And the screen offers no move and no answer, only "Check again", copying and the header's "Pause motion"
    And the header names "KensaiApp", and the screen shows no project state word

    Examples:
      | tool        |
      | Claude Code |
      | git         |
      | uv          |

  Scenario: A tool whose file is not executable counts as missing
    Given a Mac whose login shell's PATH holds every tool, with "uv" a file that is not executable
    When ka-desk is opened
    Then the missing-tools screen names "uv" alone

  Scenario: With every tool on the Mac, no tool is named and none of them is run
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    When ka-desk is opened
    Then the body is the first-use screen
    And no tool on the list is named as missing
    And none of the tools on the PATH was run

  Scenario: "Check again" looks again on the PATH taken at open, without running the login shell again
    Given a Mac whose login shell's PATH holds every tool but "uv"
    When ka-desk is opened
    Then the missing-tools screen names "uv" alone
    When uv is added to the folder on the login shell's PATH
    And the owner presses "Check again"
    Then the body is the first-use screen
    And the login shell was run once
