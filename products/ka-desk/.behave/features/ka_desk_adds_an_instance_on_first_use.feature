Feature: ka-desk adds a KensaiApp instance on first use

  While no instance is listed, the body is the first-use screen, headed "Add a KensaiApp
  instance". It offers "Choose an instance folder…", which opens macOS's folder chooser, and
  points an owner with no KensaiApp to KensaiApp's address. The folder the owner chooses joins
  the list at once and is saved, as chosen: ka-desk judges nothing about it from its files.

  In these scenarios the test build's fake folder chooser answers for the owner, and its fake
  help service stands for the owner's browser.

  Background:
    Given a Mac whose login shell's PATH holds Claude Code, git and uv

  Scenario: With no settings file, ka-desk opens on the first-use screen, with no notice
    When ka-desk is opened
    Then the body is the first-use screen
    And the screen shows KensaiApp's address in full, as a link, with a control that copies it
    And the screen shows no notice
    And the header names "KensaiApp", and the screen shows no project state word

  Scenario: Cancelling the folder chooser lists nothing, and focus returns to the control
    When ka-desk is opened
    And the owner presses "Choose an instance folder…" and cancels the folder chooser
    Then the body is the first-use screen
    And focus is on "Choose an instance folder…"
    And no settings file is kept

  Scenario: A folder that holds no KensaiApp is listed and saved as chosen, and ka-desk asks for its core
    Given a folder "notes" that holds no KensaiApp
    When ka-desk is opened
    And the owner presses "Choose an instance folder…" and chooses the folder "notes"
    Then the body is the core-choosing screen for "notes"
    And the screen shows KensaiApp's address in full, as a link, with a control that copies it
    And the settings file holds the path of "notes"

  Scenario: The chosen folder stays listed when ka-desk is quit while it asks for the core
    Given a folder "notes" that holds no KensaiApp
    When ka-desk is opened
    And the owner presses "Choose an instance folder…" and chooses the folder "notes"
    Then the body is the core-choosing screen for "notes"
    When ka-desk is quit and opened again
    Then the body is the core-choosing screen for "notes"

  Scenario: A folder whose name is markup is drawn as text
    Given a folder "<img src=x onerror=alert(1)>" that holds no KensaiApp
    When ka-desk is opened
    And the owner presses "Choose an instance folder…" and chooses the folder "<img src=x onerror=alert(1)>"
    Then the body is the core-choosing screen for "<img src=x onerror=alert(1)>"
    And the screen shows the characters "<img src=x onerror=alert(1)>" and they add no element to the page

  Scenario: Activating KensaiApp's address hands exactly that address to the owner's browser
    When ka-desk is opened
    Then the body is the first-use screen
    When the owner activates KensaiApp's address
    Then the help service was handed exactly KensaiApp's address, and nothing else
    And the page has not left ka-desk
