Feature: ka-desk keeps the header's words, and the window's title, through a lost journey server

  While the journey server of the open project is lost, the header keeps the state words it read
  just before the loss, with "Old" beside them, and the window's title takes the same words with the
  same mark. After the server stopped listing read_walk_states, the header read "State cannot be
  shown yet", so a loss keeps those words: an answer of read_walk_states held from before the
  withdrawal is never drawn again in the header or the title by the loss alone. The words stay the
  same for the whole loss, and never read "Resting" or "Not read yet". When the server answers
  again, the header and the title follow the readings as they did before. A later loss starts again
  from the words the header reads just before that loss.

  In these scenarios the instance's KensaiApp core holds a scripted journey server.

  Background:
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And a host instance "host" whose core/ folder holds a scripted journey server
    And the scripted journey server knows the project "tracker18"

  Scenario: After the walks reading is withdrawn, a lost server keeps "State cannot be shown yet" in the header and the title, marked old, until it answers again
    Given the scripted journey server reads the walk as running for "tracker18"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the header reads "Walk running"
    When the scripted journey server stops listing read_walk_states
    Then the header reads "State cannot be shown yet"
    And the window's title reads exactly "tracker18 — State cannot be shown yet"
    When the scripted journey server's process exits, and it cannot be started again
    Then the window's title reads exactly "tracker18 — State cannot be shown yet · Old"
    And the header reads "State cannot be shown yet", marked "old" in words
    And for 3 seconds, neither the header nor the window's title reads "Walk running"
    And neither the header nor the window's title reads "Resting" or "Not read yet"
    When the scripted journey server can be started again
    Then "Reading again" shows, and no "old" mark is left
    And the header reads "State cannot be shown yet"
    And the window's title reads exactly "tracker18 — State cannot be shown yet"

  Scenario: A later loss starts again from the header's words just before it, so a loss after the walks reading came back and went again keeps "State cannot be shown yet"
    Given the scripted journey server reads the walk as running for "tracker18"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the header reads "Walk running"
    When the scripted journey server's process exits, and it cannot be started again
    Then the window's title reads exactly "tracker18 — Walk running · Old"
    And the header reads "Walk running", marked "old" in words
    When the scripted journey server can be started again
    Then "Reading again" shows, and no "old" mark is left
    And the window's title reads exactly "tracker18 — Walk running"
    When the scripted journey server stops listing read_walk_states
    Then the window's title reads exactly "tracker18 — State cannot be shown yet"
    When the scripted journey server's process exits, and it cannot be started again
    Then the window's title reads exactly "tracker18 — State cannot be shown yet · Old"
    And the header reads "State cannot be shown yet", marked "old" in words
    And for 3 seconds, neither the header nor the window's title reads "Walk running"
