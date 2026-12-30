Feature: ka-desk draws a scene behind the project view, from the three readings and nothing else

  While the body is the project view, a scene of water, sky and horizon fills the window behind the
  parts, with no cloud in its sky. On it the scene draws only what the readings give: the steps the
  change walk waits on as stones, the open stations as gates, each carrying a plate with its name,
  and the seed's stations still ahead as posts, each in the server's order from near to far, with no
  road through them. While it draws any of these, a sun stands on the horizon with its rays and its
  ring. With no journey reading it is water, sky and horizon only. While the server is lost it keeps
  what it drew. It shows no word a part does not show, and it is hidden from assistive technology,
  takes no focus and lets every click through to the parts. No other body draws a scene.

  In these scenarios the instance's KensaiApp core holds a scripted journey server. A wide window
  is 1440 by 900 CSS pixels.

  Background:
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And a host instance "host" whose core/ folder holds a scripted journey server
    And the scripted journey server knows the project "tracker18"

  Scenario: The scene fills the window behind the parts of the project view
    Given the scripted journey server reads the change "2026-12-09_first" as running for "tracker18", waiting on
      | step   | run    |
      | plan   | plan   |
      | review | review |
    And the project "tracker18" has the open station "Walk it", with no reached-when
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the scene is drawn across the window's full width, from the header down to the window's bottom
    And the scene draws water, a sky and a horizon
    And every part of the project view stands in front of the scene

  Scenario: A change in flight's steps are stones, the open station a gate with its plate and the stations ahead posts past it, with the sun behind them
    Given the scripted journey server reads the change "2026-12-09_first" as running for "tracker18", waiting on
      | step   | run    |
      | plan   | plan   |
      | review | review |
    And the project "tracker18" has the open station "Walk it", with no reached-when
    And the project "tracker18" has a picked seed "look-and-read" whose stations are
      | station      | ticked |
      | Route cut    | yes    |
      | Walk it      | no     |
      | Harbour gate | no     |
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the scene draws these stones, from near to far
      | name   |
      | plan   |
      | review |
    And the scene draws these gates, from near to far
      | name    |
      | Walk it |
    And the scene draws these posts, from near to far
      | name         |
      | Harbour gate |
    And every post the scene draws is farther than every gate it draws
    And the scene draws a sun, its rays and its ring
    And the gate "Walk it" carries one plate, which reads exactly "Walk it"
    And the scene draws nothing for "Route cut"
    And the scene draws nothing but water, sky, a horizon, a sun, its rays, its ring, stones, gates, posts, the gates' plates and marks of the stones and gates it draws
    And every word the scene shows is a gate's name or a stone's plain words, and a part of the project view shows that gate's name or that stone's step and run
    And every word of the scene lies on a gate's plate or on its own stone
    And no waiting colour is used on the screen
    And the project view shows "2026-12-09_first"

  Scenario: With no change in flight and no seed picked, the open station is a gate standing in the water, with no road, no stone and no post
    Given the scripted journey server reads the change walk's state for "tracker18" as "ended"
    And the project "tracker18" has the open station "Walk it", with no reached-when
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the scene draws these gates, from near to far
      | name    |
      | Walk it |
    And the scene draws no road, and water shows at the foot of every gate and post it draws and between and around every stone
    And the scene draws no stone and no post

  Scenario: An open station is drawn only as its gate, ticked or not, and a ticked station that is not open is not drawn
    Given the project "tracker18" has the open station "Harbour gate", with no reached-when
    And the project "tracker18" has a picked seed "look-and-read" whose stations are
      | station         | ticked |
      | Lay the stones  | yes    |
      | Harbour gate    | yes    |
      | Light the lamps | no     |
      | Walk the trail  | no     |
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the scene draws these gates, from near to far
      | name         |
      | Harbour gate |
    And the scene draws these posts, from near to far
      | name            |
      | Light the lamps |
      | Walk the trail  |
    And every post the scene draws is farther than every gate it draws
    And the scene draws nothing for "Lay the stones"
    And the scene draws no stone

  Scenario: With no journey reading the scene is water, sky and horizon only, with no sun, and its objects and the sun come back with the reading
    Given the scripted journey server reads the change "2026-12-09_first" as running for "tracker18", waiting on
      | step   | run    |
      | plan   | plan   |
      | review | review |
    And the project "tracker18" has the open station "Walk it", with no reached-when
    And the project "tracker18" has a picked seed "look-and-read" whose stations are
      | station      | ticked |
      | Route cut    | yes    |
      | Walk it      | no     |
      | Harbour gate | no     |
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the scene draws these gates, from near to far
      | name    |
      | Walk it |
    When the scripted journey server stops listing read_journey
    Then "Where the project stands" says in one line that the open stations and the seed cannot be shown yet
    And the scene draws water, a sky and a horizon, with nothing on them: no sun, no rays, no ring, no road, no cloud, no stone, no gate, no post and no plate
    And the project view shows "2026-12-09_first"
    When the scripted journey server lists read_journey again
    Then "Where the project stands" shows "Walk it"
    And the scene draws these stones, from near to far
      | name   |
      | plan   |
      | review |
    And the scene draws these gates, from near to far
      | name    |
      | Walk it |
    And the scene draws these posts, from near to far
      | name         |
      | Harbour gate |
    And the scene draws a sun, its rays and its ring

  Scenario: While the server is lost, the scene keeps what it drew and changes nothing
    Given the scripted journey server reads the change "2026-12-09_first" as running for "tracker18", waiting on
      | step   | run    |
      | plan   | plan   |
      | review | review |
    And the project "tracker18" has the open station "Walk it", with no reached-when
    And the project "tracker18" has a picked seed "look-and-read" whose stations are
      | station      | ticked |
      | Walk it      | no     |
      | Harbour gate | no     |
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the scene draws these stones, from near to far
      | name   |
      | plan   |
      | review |
    When the scene is noted as it is
    And the scripted journey server's process exits, and it cannot be started again
    Then the project view shows the open station "Walk it", marked "old" in words
    And for 3 seconds, the scene draws exactly what it drew when it was noted

  Scenario: A change on disk reaches the scene within 2 seconds, the new gate with its plate, as it reaches the parts
    Given the project "tracker18" has the open station "Walk it", with no reached-when
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the scene draws these gates, from near to far
      | name    |
      | Walk it |
    When the project "tracker18" gains the open station "Lantern bridge" on the scripted journey server
    Then within 2 seconds, the scene draws a gate for "Lantern bridge"
    And within 2 seconds, the gate "Lantern bridge" carries one plate, which reads exactly "Lantern bridge"
    And within 2 seconds, the project view shows the open station "Lantern bridge"
    And the scene draws these gates, from near to far
      | name           |
      | Walk it        |
      | Lantern bridge |

  Scenario: A station's name reaches the scene's plate as text only, and adds no element to it
    Given the project "tracker18" has the open station "<img src=x onerror=alert(1)>", with no reached-when
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the scene draws these gates, from near to far
      | name                          |
      | <img src=x onerror=alert(1)> |
    And the gate "<img src=x onerror=alert(1)>" carries one plate, which reads exactly "<img src=x onerror=alert(1)>"
    And the scene adds no element for the station's name
    And the screen shows the characters "<img src=x onerror=alert(1)>" and they add no element to the page

  Scenario: The scene is hidden from assistive technology, takes no focus, and lets every click through to the parts
    Given the scripted journey server reads the change "2026-12-09_first" as running for "tracker18", waiting on
      | step   | run    |
      | plan   | plan   |
      | review | review |
    And the project "tracker18" has the open station "Walk it", with no reached-when
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the scene draws these gates, from near to far
      | name    |
      | Walk it |
    And the scene draws these stones, from near to far
      | name   |
      | plan   |
      | review |
    And the project view shows "2026-12-09_first"
    And no part of the project view still says the journey is being read
    And the scene and everything in it are hidden from assistive technology
    And nothing in the scene can take focus
    And pressing Tab through the whole project view never stops in the scene
    And a click at any point of every "Copy path" reaches that control
    When the owner clicks on the water, where no part is drawn
    Then the screen is as it was before the click
    When the owner clicks the middle of the "Copy path" beside the open station "Walk it"
    Then "Copy path" reads "Copied"

  Scenario: The first-use screen and the project list draw no scene
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    Then the body is the first-use screen
    And no scene is drawn
    When the owner presses "Choose an instance folder…" and chooses the folder "host"
    Then the body is the project list, showing "host" by its folder's name and full path
    And no scene is drawn
