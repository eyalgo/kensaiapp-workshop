Feature: Every screen of ka-desk's first use works for every owner

  Every control can be used with the keyboard alone, and when the body changes, focus goes to a
  control of the new body. Every actionable target is at least 44 by 44 CSS pixels. In a window
  320 CSS pixels wide no screen scrolls horizontally. With reduced motion on, nothing moves on
  its own. No screen uses the waiting colours, because none of them shows an item waiting on
  the owner.

  Background:
    Given a Mac whose login shell's PATH holds every tool but "uv"
    And a folder "notes" that holds no KensaiApp
    And a KensaiApp core folder "kensaiapp-core"
    And a folder "half-core" that holds tools/locked_python.sh but no mcp/kensaiapp_server.py

  Scenario: The keyboard alone adds an instance, keeps it, and removes it
    When ka-desk is opened
    Then the missing-tools screen names "uv" alone
    When uv is added to the folder on the login shell's PATH
    And the owner reaches "Check again" with Tab alone and presses Enter
    Then the body is the first-use screen
    When the owner reaches "Choose an instance folder…" with Tab alone and the folder chooser answers "notes"
    Then the body is the core-choosing screen for "notes"
    And focus is on a control of the new body
    When the owner reaches "Choose KensaiApp's folder…" with Tab alone and the folder chooser answers "kensaiapp-core"
    Then the body is the project list, showing "notes" by its folder's name and full path
    And focus is on a control of the new body
    When the owner reaches "Remove from the list" with Tab alone and presses Space
    Then a confirmation opens in place, with focus on the choice that keeps the instance
    When the owner presses Escape
    Then the body is the project list, showing "notes" by its folder's name and full path
    When the owner reaches "Remove from the list" with Tab alone and presses Enter
    Then a confirmation opens in place, with focus on the choice that keeps the instance
    When the owner reaches the choice that removes with Tab alone and presses Enter
    Then the body is the first-use screen
    And focus is on "Choose an instance folder…"

  Scenario: Every control on every screen is at least 44 by 44 CSS pixels
    When ka-desk is opened
    Then the missing-tools screen names "uv" alone
    And every control on the screen is at least 44 by 44 CSS pixels
    When uv is added to the folder on the login shell's PATH
    And the owner presses "Check again"
    Then the body is the first-use screen
    And every control on the screen is at least 44 by 44 CSS pixels
    When the owner presses "Choose an instance folder…" and chooses the folder "notes"
    Then the body is the core-choosing screen for "notes"
    And every control on the screen is at least 44 by 44 CSS pixels
    When the owner presses "Choose KensaiApp's folder…" and chooses the folder "kensaiapp-core"
    Then the body is the project list, showing "notes" by its folder's name and full path
    And every control on the screen is at least 44 by 44 CSS pixels

  Scenario: In a window 320 CSS pixels wide, no screen scrolls horizontally
    When ka-desk is opened in a window 320 CSS pixels wide
    Then the missing-tools screen names "uv" alone
    And the screen does not scroll horizontally
    When uv is added to the folder on the login shell's PATH
    And the owner presses "Check again"
    Then the body is the first-use screen
    And the screen does not scroll horizontally
    When the owner presses "Choose an instance folder…" and chooses the folder "notes"
    Then the body is the core-choosing screen for "notes"
    And the screen does not scroll horizontally
    When the owner presses "Choose KensaiApp's folder…" and chooses the folder "kensaiapp-core"
    Then the body is the project list, showing "notes" by its folder's name and full path
    And the screen does not scroll horizontally

  Scenario: With reduced motion on, nothing moves on any screen
    When ka-desk is opened with reduced motion
    Then the missing-tools screen names "uv" alone
    And no animation is running
    When uv is added to the folder on the login shell's PATH
    And the owner presses "Check again"
    Then the body is the first-use screen
    And no animation is running
    When the owner presses "Choose an instance folder…" and chooses the folder "notes"
    Then the body is the core-choosing screen for "notes"
    And no animation is running
    When the owner presses "Choose KensaiApp's folder…" and chooses the folder "kensaiapp-core"
    Then the body is the project list, showing "notes" by its folder's name and full path
    And no animation is running

  Scenario: A missing tool, a refused folder, a "Missing" mark and a removal's confirmation use no waiting colour
    When ka-desk is opened
    Then the missing-tools screen names "uv" alone
    And no waiting colour is used on the screen
    When uv is added to the folder on the login shell's PATH
    And the owner presses "Check again"
    And the owner presses "Choose an instance folder…" and chooses the folder "notes"
    And the owner presses "Choose KensaiApp's folder…" and chooses the folder "half-core"
    Then the body is the core-choosing screen for "notes"
    And no waiting colour is used on the screen
    When the owner presses "Choose KensaiApp's folder…" and chooses the folder "kensaiapp-core"
    Then the body is the project list, showing "notes" by its folder's name and full path
    When ka-desk is quit
    And the folder "notes" is deleted
    And ka-desk is opened
    Then "notes" is marked "Missing" in words, and offers "Remove from the list"
    And no waiting colour is used on the screen
    When the owner presses "Remove from the list"
    Then a confirmation opens in place, with focus on the choice that keeps the instance
    And the instance's "Remove from the list" and both choices of its confirmation use no waiting colour
