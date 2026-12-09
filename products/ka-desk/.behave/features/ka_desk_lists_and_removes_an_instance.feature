Feature: ka-desk lists the instance, keeps it between runs, and removes it only when asked

  The project list shows each listed instance by its folder's name, with its full path below,
  and offers "Remove from the list". An instance whose folder is gone is marked "Missing" in
  words, and the mark is not saved. Removing asks first, in place, with focus on the choice that
  keeps the instance; Escape keeps it. Confirming forgets the instance and the KensaiApp folder
  kept for it, and touches no folder.

  Background:
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And a host instance "host" whose core/ folder holds KensaiApp

  Scenario: The listed instance is back when ka-desk opens again
    Given ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    Then the body is the project list, showing "host" by its folder's name and full path
    And the header names "KensaiApp", and the screen shows no project state word

  Scenario: An instance whose folder is gone is marked "Missing", and the mark is not saved
    Given ka-desk has been opened, has listed the folder "host" and has been quit
    And the folder "host" is deleted
    When ka-desk is opened
    Then "host" is marked "Missing" in words, and offers "Remove from the list"
    And the settings file is byte for byte as it was

  Scenario: Escape in the removal's confirmation keeps the instance
    When ka-desk is opened
    And the owner presses "Choose an instance folder…" and chooses the folder "host"
    Then the body is the project list, showing "host" by its folder's name and full path
    When the owner presses "Remove from the list"
    Then a confirmation opens in place, with focus on the choice that keeps the instance
    When the owner presses Escape
    Then the body is the project list, showing "host" by its folder's name and full path
    When ka-desk is quit and opened again
    Then the body is the project list, showing "host" by its folder's name and full path

  Scenario: Confirming the removal forgets the instance and its kept core, and touches no folder
    Given a folder "notes" that holds no KensaiApp
    And a KensaiApp core folder "kensaiapp-core"
    And the folders "notes" and "kensaiapp-core" are noted as they are
    When ka-desk is opened
    And the owner presses "Choose an instance folder…" and chooses the folder "notes"
    And the owner presses "Choose KensaiApp's folder…" and chooses the folder "kensaiapp-core"
    Then the body is the project list, showing "notes" by its folder's name and full path
    When the owner presses "Remove from the list"
    Then a confirmation opens in place, with focus on the choice that keeps the instance
    When the owner confirms the removal
    Then the body is the first-use screen
    And focus is on "Choose an instance folder…"
    And the settings file does not hold the path of "notes"
    And the settings file does not hold the path of "kensaiapp-core"
    And the folders "notes" and "kensaiapp-core" are byte for byte as they were
    When ka-desk is quit and opened again
    Then the body is the first-use screen

  Scenario: The core-choosing screen offers removal too, so a wrong folder can be taken off
    Given a folder "notes" that holds no KensaiApp
    And the folder "notes" is noted as it is
    When ka-desk is opened
    And the owner presses "Choose an instance folder…" and chooses the folder "notes"
    Then the body is the core-choosing screen for "notes"
    When the owner presses "Remove from the list"
    Then a confirmation opens in place, with focus on the choice that keeps the instance
    When the owner confirms the removal
    Then the body is the first-use screen
    And the settings file does not hold the path of "notes"
    And the folder "notes" is byte for byte as it was
