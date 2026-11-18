Feature: The README's commands take a fresh copy of the repository to the tracker in the browser

  The README gives the commands a reader types to go from nothing to the running tracker: a
  "git clone" of the repository, a move into tracker18's directory inside the copy, and
  "python3 main.py". Once the tracker says it is running, the reader opens
  http://127.0.0.1:8018 in a browser and sees the Projects page, with no project yet.

  The scenario's own clone of the repository under test stands for the README's "git clone",
  in the directory that command would make, so nothing is fetched over the network.

  Scenario: Typed in a new directory, the README's commands start the tracker, and the browser shows its first-run Projects page
    Given the commands the README gives for a fresh copy are typed in a new directory
    And the tracker they start has said it is running at "http://127.0.0.1:8018", with its saved data inside the copy
    When the address "http://127.0.0.1:8018/" is opened in the browser
    Then the page is headed "Projects"
    And the page lists no project
    And the page shows a sentence that begins "There are no projects yet."
    And the page shows the form that creates a project
