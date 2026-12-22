Feature: ka-desk sets an unreadable setting aside, and never loses or half-writes its list

  ka-desk keeps one settings file. When the file is there but cannot be read, ka-desk moves it,
  unchanged, to a new name beside it that no file holds, starts as on first use, and a notice
  shows where the file now is, with "Copy path". The notice leads whichever body shows, and stays
  until the owner closes it or adds an instance. When the file cannot be set aside, it is left
  untouched and no save writes anything. A save that fails leaves the file exactly as it was. An
  absent file means first use, with no notice.

  The settings file is the one file ka-desk keeps under the Library/Application Support folder of
  the scenario's temporary home.

  Background:
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And a host instance "host" whose core/ folder holds KensaiApp
    And ka-desk has been opened, has listed the folder "host" and has been quit

  Scenario: An unreadable settings file is set aside unchanged, and the notice says where it is
    Given the settings file is replaced by bytes that are not a setting
    When ka-desk is opened
    Then the body is the first-use screen
    And the notice shows the path the unreadable file was set aside to, with "Copy path"

  Scenario: A second unreadable file takes a new name, and the file set aside before stays as it was
    Given the settings file is replaced by bytes that are not a setting
    When ka-desk is opened
    Then the notice shows the path the unreadable file was set aside to, with "Copy path"
    When the owner presses "Choose an instance folder…" and chooses the folder "host"
    Then the body is the project list, showing "host" by its folder's name and full path
    When ka-desk is quit
    And the settings file is replaced by bytes that are not a setting
    And ka-desk is opened
    Then the body is the first-use screen
    And the notice shows the path the unreadable file was set aside to, with "Copy path"
    And the file set aside before is byte for byte as it was

  Scenario: The notice leads the missing-tools screen when a tool is missing too
    Given the settings file is replaced by bytes that are not a setting
    And the tool "uv" is taken off the login shell's PATH
    When ka-desk is opened
    Then the missing-tools screen names "uv" alone
    And the notice shows the path the unreadable file was set aside to, with "Copy path"

  Scenario: "Copy path" reads "Copied" until focus leaves it
    Given the settings file is replaced by bytes that are not a setting
    When ka-desk is opened
    Then the notice shows the path the unreadable file was set aside to, with "Copy path"
    When the owner presses "Copy path"
    Then "Copy path" reads "Copied"
    When the owner moves focus away from "Copied"
    Then the control reads "Copy path" again

  Scenario: Adding an instance closes the notice
    Given the settings file is replaced by bytes that are not a setting
    When ka-desk is opened
    Then the notice shows the path the unreadable file was set aside to, with "Copy path"
    When the owner presses "Choose an instance folder…" and chooses the folder "host"
    Then the body is the project list, showing "host" by its folder's name and full path
    And the notice has left

  Scenario: An unreadable file that cannot be set aside is left untouched, and no save writes anything
    Given the settings file is replaced by bytes that are not a setting
    And the folder that holds the settings file cannot be written to
    When ka-desk is opened
    Then the body is the first-use screen
    And the notice shows the settings file's own path, with "Copy path"
    And the settings file is byte for byte as it was
    When the owner presses "Choose an instance folder…" and chooses the folder "host"
    Then the body is the project list, showing "host" by its folder's name and full path
    And the settings file is byte for byte as it was
    When ka-desk is quit and opened again
    Then the body is the first-use screen
    And the settings file is byte for byte as it was

  Scenario: A save that fails leaves the file as it was, and the list is back on the next start
    Given the folder that holds the settings file cannot be written to
    When ka-desk is opened
    Then the body is the project list, showing "host" by its folder's name and full path
    When the owner presses "Remove from the list"
    Then a confirmation opens in place, with focus on the choice that keeps the instance
    When the owner confirms the removal
    Then the body is the first-use screen
    And the settings file is byte for byte as it was
    When ka-desk is quit and opened again
    Then the body is the project list, showing "host" by its folder's name and full path

  Scenario: With the settings file deleted between runs, ka-desk starts as on first use, with no notice
    Given the settings file is deleted
    When ka-desk is opened
    Then the body is the first-use screen
    And the screen shows no notice
