Feature: ka-desk takes the PATH it looks on from the owner's login shell

  When ka-desk opens, it runs the owner's login shell once and takes only the PATH from what it
  prints. When the shell fails or runs past its limit, ka-desk looks on the PATH it was opened
  with. The window does not wait for the shell: until the first look for the tools ends, the body
  says ka-desk is checking for them, and offers nothing else.

  The login shell of these scenarios prints noise around what it is asked for, and its shell files
  export a token, as an owner's shell files may.

  Scenario: A tool only the login shell's PATH holds is found, and nothing else the shell prints is shown
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And the PATH ka-desk is opened with holds every tool but "uv"
    When ka-desk is opened
    Then the body is the first-use screen
    And no tool on the list is named as missing
    And the token the shell files export is nowhere on the screen

  Scenario: When the login shell fails, ka-desk looks on the PATH it was opened with
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And the login shell exits with an error
    And the PATH ka-desk is opened with holds every tool but "uv"
    When ka-desk is opened
    Then the missing-tools screen names "uv" alone

  Scenario: A login shell that never exits holds nothing up, and ka-desk falls back to the PATH it was opened with
    Given the login shell never exits
    And the PATH ka-desk is opened with holds Claude Code, git and uv
    When ka-desk is opened
    Then the body says ka-desk is checking for the tools, and offers no first-use, core-choosing or project-list control
    And the body is the first-use screen, once the login shell has run past its limit
