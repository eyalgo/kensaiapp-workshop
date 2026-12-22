Feature: ka-desk asks for an instance's KensaiApp folder, and keeps the one the owner chooses

  When ka-desk finds no core for the one listed instance, the core-choosing screen names the
  instance and offers "Choose KensaiApp's folder…". A chosen folder that holds both
  tools/locked_python.sh and mcp/kensaiapp_server.py is kept with the instance, in place of any
  kept before, and ka-desk does not ask again. A folder that does not hold both is refused, and
  the kept one stays as it was. A CORE= line or a core/ folder the instance holds still decides
  before the kept folder.

  Background:
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And a folder "notes" that holds no KensaiApp
    And a KensaiApp core folder "kensaiapp-core"

  Scenario: A core the owner chooses is kept, and ka-desk does not ask again on the next start
    When ka-desk is opened
    And the owner presses "Choose an instance folder…" and chooses the folder "notes"
    Then the body is the core-choosing screen for "notes"
    When the owner presses "Choose KensaiApp's folder…" and chooses the folder "kensaiapp-core"
    Then the body is the project list, showing "notes" by its folder's name and full path
    And the settings file holds the path of "kensaiapp-core"
    When ka-desk is quit and opened again
    Then the body is the project list, showing "notes" by its folder's name and full path

  Scenario: A folder without both entries cannot serve as KensaiApp's folder, and nothing is kept
    Given a folder "half-core" that holds tools/locked_python.sh but no mcp/kensaiapp_server.py
    When ka-desk is opened
    And the owner presses "Choose an instance folder…" and chooses the folder "notes"
    Then the body is the core-choosing screen for "notes"
    When the owner presses "Choose KensaiApp's folder…" and chooses the folder "half-core"
    Then the body is the core-choosing screen for "notes"
    And the settings file does not hold the path of "half-core"
    When ka-desk is quit and opened again
    Then the body is the core-choosing screen for "notes"

  Scenario: Cancelling the folder chooser on the core-choosing screen changes nothing
    When ka-desk is opened
    And the owner presses "Choose an instance folder…" and chooses the folder "notes"
    Then the body is the core-choosing screen for "notes"
    When the owner presses "Choose KensaiApp's folder…" and cancels the folder chooser
    Then the body is the core-choosing screen for "notes"
    And the settings file does not hold the path of "kensaiapp-core"

  Scenario: When the kept core is gone, ka-desk asks again, and the new choice replaces it
    Given a KensaiApp core folder "other-core"
    When ka-desk is opened
    And the owner presses "Choose an instance folder…" and chooses the folder "notes"
    And the owner presses "Choose KensaiApp's folder…" and chooses the folder "kensaiapp-core"
    Then the body is the project list, showing "notes" by its folder's name and full path
    When ka-desk is quit
    And the folder "kensaiapp-core" is deleted
    And ka-desk is opened
    Then the body is the core-choosing screen for "notes"
    When the owner presses "Choose KensaiApp's folder…" and chooses the folder "other-core"
    Then the body is the project list, showing "notes" by its folder's name and full path
    And the settings file holds the path of "other-core"
    And the settings file does not hold the path of "kensaiapp-core"
    When ka-desk is quit and opened again
    Then the body is the project list, showing "notes" by its folder's name and full path

  Scenario: A CORE= line the instance gains later decides before the kept core, without a question
    Given a KensaiApp core folder "named-core"
    When ka-desk is opened
    And the owner presses "Choose an instance folder…" and chooses the folder "notes"
    And the owner presses "Choose KensaiApp's folder…" and chooses the folder "kensaiapp-core"
    Then the body is the project list, showing "notes" by its folder's name and full path
    When ka-desk is quit
    And the folder "kensaiapp-core" is deleted
    And the .env of "notes" is made to read:
      """
      CORE={folders}/named-core
      """
    And ka-desk is opened
    Then the body is the project list, showing "notes" by its folder's name and full path
