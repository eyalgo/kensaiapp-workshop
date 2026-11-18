Feature: The tracker carried into tracker18 keeps its rules and its saved data

  The tracker works as it did before it was carried into tracker18: a project and a task made
  on its pages are saved, a new task starts as "todo", and both are still there after the
  operator stops the tracker and starts it again.

  Scenario: A project and its task made in the browser are still there after a restart
    Given the tracker is started from its folder on no saved data
    And a project "Kitchen" holds a task "Buy flour"
    When the tracker is stopped with Ctrl-C and started again from the same folder
    Then the Projects page lists a project named "Kitchen"
    And the Tasks of "Kitchen" list the task "Buy flour" with the status "todo"
