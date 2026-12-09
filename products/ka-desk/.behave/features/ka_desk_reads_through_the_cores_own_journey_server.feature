Feature: ka-desk reads a project only through its core's own journey server, and asks for no move

  ka-desk starts the instance's journey server through the core's own start line,
  tools/locked_python.sh with mcp/kensaiapp_server.py, with no --role, with no KENSAIAPP_SEAT and
  with the PATH it took from the login shell. Every call names the instance's folder as
  instance_root and the typed name as project. It calls no tool but the three readings, whatever
  else the server lists, and no screen offers a move or an answer.

  Background:
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And a host instance "host" whose core/ folder holds a scripted journey server
    And the scripted journey server knows the project "tracker18"

  Scenario: The core's own server is started once and asked only to read, and nothing offers a move
    Given the scripted journey server also lists the tools "ask_shukuba_retire" and "start_walk"
    And the scripted journey server reads the walk as running for "tracker18"
    When ka-desk is opened
    And the owner presses "Choose an instance folder…" and chooses the folder "host"
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the header reads "Walk running"
    And the scripted journey server was started once, through the core's tools/locked_python.sh with mcp/kensaiapp_server.py, with no --role, no KENSAIAPP_SEAT and the login shell's PATH
    And every reading called named "host" as instance_root and "tracker18" as project
    And no tool but the three readings was called
    And the screen offers no move control and no answer field

  Scenario: A reading the server stops listing is said to be unavailable, and fills in within 2 seconds once listed again
    Given the scripted journey server reads the walk as running for "tracker18"
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the header reads "Walk running"
    When the scripted journey server stops listing read_walk_states
    Then the header reads "State cannot be shown yet"
    When the scripted journey server lists read_walk_states again
    Then within 2 seconds, the header reads "Walk running"
