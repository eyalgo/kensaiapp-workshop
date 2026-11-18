Feature: The tracker serves its pages on its own address, 127.0.0.1:8018

  The tracker is started as its operator starts it: "python3 main.py", run from the
  tracker's own folder. In these scenarios it runs from a copy of that folder holding no
  saved data, so it starts empty and never touches the operator's own saved data.

  Scenario: Started from its folder, the tracker serves its Projects page at 127.0.0.1:8018
    Given the tracker is started from its folder on no saved data
    When the address "http://127.0.0.1:8018/" is opened in the browser
    Then the page is headed "Projects"
