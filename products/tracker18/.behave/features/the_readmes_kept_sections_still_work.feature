Feature: The README's two kept sections still work, typed in a copy of the repository

  "Starting the tracker again" and "Setting saved data aside" stay in the README as they are.
  Their commands are typed at the top of a copy, the directory that holds "products".
  Started again, the tracker shows the work saved before it stopped. After the saved data is
  set aside, the tracker starts with no projects.

  Scenario: Typed again after a stop, the commands of "Starting the tracker again" bring back the earlier work
    Given a fresh copy of the repository
    And the commands of the README's section "Starting the tracker again" are typed at the top of the copy
    And a project "Kitchen" holds a task "Buy flour"
    When the tracker is stopped with Ctrl-C in its terminal
    And the commands of the README's section "Starting the tracker again" are typed again at the top of the copy
    Then the Projects page lists a project named "Kitchen"

  Scenario: After the commands of "Setting saved data aside", the tracker starts with no projects
    Given a fresh copy of the repository
    And the commands of the README's section "Starting the tracker again" are typed at the top of the copy
    And a project "Kitchen" holds a task "Buy flour"
    When the tracker is stopped with Ctrl-C in its terminal
    And the commands of the README's section "Setting saved data aside" are typed at the top of the copy, followed by "python3 main.py"
    And the address "http://127.0.0.1:8018/" is opened in the browser
    Then the page lists no project
    And the page shows a sentence that begins "There are no projects yet."
