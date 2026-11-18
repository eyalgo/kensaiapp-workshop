Feature: Every page the tracker serves names it tracker18

  Each page's title ends with " - tracker18", and its header names the product tracker18.
  No text the tracker writes on a page names tracker17. Text the operator typed is shown as
  it was typed, whatever it says.

  Scenario: Each page's title ends with " - tracker18", and its header names tracker18
    Given the tracker is started from its folder on no saved data
    And a project "Kitchen" holds a task "Buy flour"
    Then each of these pages has its title, and a header that names "tracker18":
      | page                                 | title                        |
      | Projects                             | Projects - tracker18         |
      | the Tasks of Kitchen                 | Kitchen: Tasks - tracker18   |
      | the Summary of Kitchen               | Kitchen: Summary - tracker18 |
      | All tasks                            | All tasks - tracker18        |
      | the task Buy flour                   | Buy flour - tracker18        |
      | People                               | People - tracker18           |
      | an address the tracker does not have | Not found - tracker18        |
    And no text the tracker wrote on those pages contains "tracker17"

  Scenario: A project the operator names "tracker17" keeps that name on a page that names tracker18
    Given the tracker is started from its folder on no saved data
    When a project named "tracker17" is created in the browser
    Then the page has the title "tracker17: Tasks - tracker18"
    And the page's header names "tracker18"
    And the Projects page lists a project named "tracker17"

  Scenario: The page for saved data that can't be read names tracker18
    Given a copy of the tracker's folder holds saved data that can't be read
    And the tracker is started from that folder
    When the address "http://127.0.0.1:8018/" is opened in the browser
    Then the page is headed "The saved data can't be read"
    And the page has the title "The saved data can't be read - tracker18"
    And the page's header names "tracker18"
