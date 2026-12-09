Feature: ka-desk finds an instance's KensaiApp core in KensaiApp's own order

  The first that applies decides: the instance's .env CORE= line, else the instance's own core/
  folder, else the core folder the owner chose for it. A folder decides only when it holds both
  tools/locked_python.sh and mcp/kensaiapp_server.py. A CORE= line that names an unusable folder
  never falls back to core/. A core found this way is used without a question, and never saved.
  From the .env ka-desk takes the CORE= value and nothing else.

  Background:
    Given a Mac whose login shell's PATH holds Claude Code, git and uv

  Scenario: A host instance's own core/ is used without a question, and is not saved
    Given a host instance "host" whose core/ folder holds KensaiApp
    When ka-desk is opened
    And the owner presses "Choose an instance folder…" and chooses the folder "host"
    Then the body is the project list, showing "host" by its folder's name and full path
    And the settings file holds the path of "host"
    And the settings file does not hold the path of the core/ folder of "host"

  Scenario: A satellite's quoted, relative CORE= line is read from the instance's folder, and the token beside it appears nowhere
    Given a KensaiApp core folder "kensaiapp/core"
    And an instance "satellite" whose .env reads:
      """
      # the instance's own settings
      API_TOKEN=ka-desk-scenario-env-token-9b7e21

      CORE="../kensaiapp/core"
      """
    When ka-desk is opened
    And the owner presses "Choose an instance folder…" and chooses the folder "satellite"
    Then the body is the project list, showing "satellite" by its folder's name and full path
    And the token in the .env is nowhere on the screen and nowhere in the settings file
    And the settings file does not hold the path of "kensaiapp/core"

  Scenario: A satellite's absolute CORE= line is used without a question
    Given a KensaiApp core folder "kensaiapp-core"
    And an instance "satellite" whose .env reads:
      """
      CORE={folders}/kensaiapp-core
      """
    When ka-desk is opened
    And the owner presses "Choose an instance folder…" and chooses the folder "satellite"
    Then the body is the project list, showing "satellite" by its folder's name and full path

  Scenario: A commented-out CORE= line is no line, and ka-desk asks
    Given a KensaiApp core folder "kensaiapp-core"
    And an instance "satellite" whose .env reads:
      """
      # CORE={folders}/kensaiapp-core
      """
    When ka-desk is opened
    And the owner presses "Choose an instance folder…" and chooses the folder "satellite"
    Then the body is the core-choosing screen for "satellite"

  Scenario: A CORE= line naming a folder that is gone finds no core, and core/ is not used in its place
    Given an instance "both" whose .env reads:
      """
      CORE={folders}/gone-core
      """
    And the instance "both" also holds a core/ folder that holds KensaiApp
    When ka-desk is opened
    And the owner presses "Choose an instance folder…" and chooses the folder "both"
    Then the body is the core-choosing screen for "both"

  Scenario: A CORE= line with an empty value counts as no line, and core/ is used
    Given an instance "both" whose .env reads:
      """
      CORE=
      """
    And the instance "both" also holds a core/ folder that holds KensaiApp
    When ka-desk is opened
    And the owner presses "Choose an instance folder…" and chooses the folder "both"
    Then the body is the project list, showing "both" by its folder's name and full path

  Scenario: A CORE= line naming a usable core decides before the instance's own core/
    Given a KensaiApp core folder "kensaiapp-core"
    And an instance "both" whose .env reads:
      """
      CORE={folders}/kensaiapp-core
      """
    And the instance "both" also holds a core/ folder that lacks mcp/kensaiapp_server.py
    When ka-desk is opened
    And the owner presses "Choose an instance folder…" and chooses the folder "both"
    Then the body is the project list, showing "both" by its folder's name and full path

  Scenario: A core/ folder that lacks mcp/kensaiapp_server.py is no core, and ka-desk asks
    Given a host instance "host" whose core/ folder lacks mcp/kensaiapp_server.py
    When ka-desk is opened
    And the owner presses "Choose an instance folder…" and chooses the folder "host"
    Then the body is the core-choosing screen for "host"
