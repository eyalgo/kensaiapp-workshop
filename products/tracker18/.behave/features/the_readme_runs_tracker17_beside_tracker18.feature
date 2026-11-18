Feature: The README's last part runs tracker17 beside tracker18

  The README's last part, which is optional, says how to start tracker17 in a second terminal,
  from the top of the copy, while tracker18 runs. tracker17 opens at http://127.0.0.1:8017,
  tracker18 keeps running at http://127.0.0.1:8018, and each keeps its own saved data.

  Scenario: Typed in a second terminal, the commands of the README's last part open tracker17 at 127.0.0.1:8017, on saved data of its own
    Given the commands the README gives for a fresh copy are typed in a new directory
    And the tracker they start has said it is running at "http://127.0.0.1:8018", with its saved data inside the copy
    And the commands of the README's last part are typed in a second terminal at the top of the copy
    And a project "Kitchen" holds a task "Buy flour"
    When the address "http://127.0.0.1:8017/" is opened in the browser
    Then the page has the title "Projects - tracker17"
    And the page lists no project
    And the Projects page lists a project named "Kitchen"
