Feature: ka-desk's window title says which screen is open

  The window's title names the body: the checking body, the missing-tools screen, the first-use
  screen, the core-choosing screen or the project list. No two of them share a title, the title
  changes when the body changes, and it names no project and no project state word. The header
  names "KensaiApp".

  Scenario: The title changes with each body, and no two bodies share one
    Given the login shell never exits
    And the PATH ka-desk is opened with holds every tool but "uv"
    And a folder "notes" that holds no KensaiApp
    And a KensaiApp core folder "kensaiapp-core"
    When ka-desk is opened
    Then the body says ka-desk is checking for the tools, and offers no first-use, core-choosing or project-list control
    And the window's title is noted as the title of the checking body
    And the body is the missing-tools screen, once the login shell has run past its limit
    And the window's title is noted as the title of the missing-tools screen
    When uv is added to the folder on the PATH ka-desk was opened with
    And the owner presses "Check again"
    Then the body is the first-use screen
    And the window's title is noted as the title of the first-use screen
    When the owner presses "Choose an instance folder…" and chooses the folder "notes"
    Then the body is the core-choosing screen for "notes"
    And the window's title is noted as the title of the core-choosing screen
    And the header names "KensaiApp", and the screen shows no project state word
    When the owner presses "Choose KensaiApp's folder…" and chooses the folder "kensaiapp-core"
    Then the body is the project list, showing "notes" by its folder's name and full path
    And the window's title is noted as the title of the project list
    And the header names "KensaiApp", and the screen shows no project state word
    And the 5 titles noted are all different
