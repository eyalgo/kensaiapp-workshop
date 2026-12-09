Feature: ka-desk needs no network, and its page reaches nothing but the font service

  The only thing ka-desk reaches on the network is the web font service, for its two typefaces,
  and the page reaches it. With no network, every screen works as it does with one: the font
  stylesheet's failure blocks nothing.

  Background:
    Given a Mac whose login shell's PATH holds every tool but "uv"
    And a folder "notes" that holds no KensaiApp
    And a KensaiApp core folder "kensaiapp-core"

  Scenario Outline: With both font hosts <behaviour>, every screen draws and each control works
    When ka-desk is opened with both font hosts <behaviour>
    Then the missing-tools screen names "uv" alone
    When uv is added to the folder on the login shell's PATH
    And the owner presses "Check again"
    Then the body is the first-use screen
    When the owner presses "Choose an instance folder…" and chooses the folder "notes"
    Then the body is the core-choosing screen for "notes"
    When the owner presses "Choose KensaiApp's folder…" and chooses the folder "kensaiapp-core"
    Then the body is the project list, showing "notes" by its folder's name and full path
    When the owner presses "Remove from the list"
    Then a confirmation opens in place, with focus on the choice that keeps the instance
    When the owner confirms the removal
    Then the body is the first-use screen

    Examples:
      | behaviour                        |
      | refusing every request           |
      | leaving every request unanswered |

  Scenario: The page reaches nothing but ka-desk itself and the two font hosts
    When ka-desk is opened
    Then the missing-tools screen names "uv" alone
    When uv is added to the folder on the login shell's PATH
    And the owner presses "Check again"
    And the owner presses "Choose an instance folder…" and chooses the folder "notes"
    And the owner presses "Choose KensaiApp's folder…" and chooses the folder "kensaiapp-core"
    Then the body is the project list, showing "notes" by its folder's name and full path
    And every request the page made went to ka-desk's loopback address or to the two font hosts
