Feature: ka-desk writes each step's name on its stone, in plain words that can be read whole

  Every stone the scene draws carries its own step's name in plain words, written on the stone:
  each hyphen becomes a space and every word starts with a capital, by one rule for any name, and
  the name as given stays the stone's own. A running audit's stone says which audit it is, and a
  screen reader is given that audit's run even when it runs alone. The words are white on a done stone and
  blue on a running one, stay on their stone wherever it goes, and are shown as plain text. Every
  stone's words can be read whole on the fullest path a change walk gives, in both wide windows,
  with motion stopped and with motion running, through every ball's hop and the scene's full turn
  toward the pointer: painted at every letter, inside their stone, at least 11px on the screen and
  at least 4.5 to 1 against what lies behind them. A reading panel in front of the scene may cover
  part of it, so the words are looked at with the parts and the header made invisible.

  In these scenarios the instance's KensaiApp core holds a scripted journey server. A wide window
  is 1440 by 900 or 960 by 900 CSS pixels.

  Background:
    Given a Mac whose login shell's PATH holds Claude Code, git and uv
    And a host instance "host" whose core/ folder holds a scripted journey server
    And the scripted journey server knows the project "tracker18"

  Scenario: Each stone carries its step's name in plain words, a capital on every word, beside the name as given, and the gate keeps only its plate
    Given the scripted journey server reads the change "2026-12-09_first" as running for "tracker18", waiting on
      | step           | run            |
      | specs          | specs          |
      | spec-review    | spec-review    |
      | red-behaviour  | red-behaviour  |
      | code-integrity | code-integrity |
      | lantern-check  | lantern-check  |
      | spec-reVIEW    | spec-reVIEW    |
      | x_y            | x_y            |
      | build          | build-1        |
      | build          | build-2        |
    And the project "tracker18" has the open station "Walk it", with no reached-when
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the stones carry these words, from near to far
      | name           | words          |
      | specs          | Specs          |
      | spec-review    | Spec Review    |
      | red-behaviour  | Red Behaviour  |
      | code-integrity | Code Integrity |
      | lantern-check  | Lantern Check  |
      | spec-reVIEW    | Spec ReVIEW    |
      | x_y            | X_y            |
      | build          | Build          |
      | build          | Build          |
    And the gate "Walk it" carries one plate, which reads exactly "Walk it"
    And every word of the scene lies on a gate's plate or on its own stone
    And a screen reader is given "Step: code-integrity" among the change's lines

  Scenario: Each running audit's stone says which audit it is, and an audit whose run names no step says what it can
    Given the scripted journey server reads the change "2026-12-09_first" as running for "tracker18", waiting on
      | step  | run                              |
      | audit | audit-development-specs          |
      | audit | audit-development-design         |
      | audit | audit-development-plan           |
      | audit | audit-development-content        |
      | audit | audit-development-implementation |
      | audit | audit-other-thing                |
      | audit | audit-development-               |
      | audit | ---                              |
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the stones carry these words, from near to far
      | name  | words                |
      | audit | Specs Audit          |
      | audit | Design Audit         |
      | audit | Plan Audit           |
      | audit | Content Audit        |
      | audit | Implementation Audit |
      | audit | Audit Other Thing    |
      | audit | Audit Development    |
      | audit | Audit                |

  Scenario: An audit running alone says which audit it is on its stone, and a screen reader is given its run
    Given the scripted journey server reads the change "2026-12-09_first" as running for "tracker18", waiting on
      | step           | run                      |
      | code-integrity | code-integrity           |
      | audit          | audit-development-design |
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the stones carry these words, from near to far
      | name           | words          |
      | code-integrity | Code Integrity |
      | audit          | Design Audit   |
    And a screen reader is given these steps among the change's lines, in this order
      | step           | state   | run                      |
      | code-integrity | running |                          |
      | audit          | running | audit-development-design |

  Scenario: A step that becomes done keeps its words, now white on its blue stone, and a done audit reads Audit
    Given the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step  | run                      |
      | plan  | plan                     |
      | audit | audit-development-design |
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the stones carry these words, from near to far
      | name  | words        |
      | plan  | Plan         |
      | audit | Design Audit |
    And the words on every done stone are white, and the words on every running stone are the design's blue
    When the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step   | run    |
      | review | review |
    Then within 2 seconds, the change's drawn lines draw the one word "plan done, audit done, review running · just now"
    And the scene draws one stone for "plan", blue with no ball on it
    And the stones carry these words, from near to far
      | name   | words  |
      | plan   | Plan   |
      | audit  | Audit  |
      | review | Review |
    And the words on every done stone are white, and the words on every running stone are the design's blue

  Scenario: A stone's words stay on it through its one movement, and leave with it
    Given the scripted journey server reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step  | run   |
      | plan  | plan  |
      | build | build |
    And the project "tracker18" has the open station "Lantern bridge", with no reached-when
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Where the project stands" shows "Change in flight: 2026-12-09_x"
    When the parts have had 2 seconds to come to rest
    And the scene's stones, gates and posts are watched in every frame
    And the stones and their words are watched in every frame
    And the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step   | run    |
      | review | review |
      | build  | build  |
    Then the stone of "review" moved once, starting in the view in which the line "plan done, review running" in "Where the project stands" first carried a mark, and came to rest within 0.4 seconds of that view, at the third place, farther than the stone of "build"
    And in every frame watched, every stone the scene drew carried its words inside it, and no words were drawn without their stone
    And the stones carry these words, from near to far
      | name   | words  |
      | plan   | Plan   |
      | build  | Build  |
      | review | Review |
    When the scripted journey server now reads the change "2026-12-09_x" as running for "tracker18", waiting on
      | step  | run   |
      | build | build |
    Then within 2 seconds, a screen reader is given these steps among the change's lines, in this order
      | step  | state   | run |
      | plan  | done    |     |
      | build | running |     |
    And the scene draws no words "Review"
    And the stones carry these words, from near to far
      | name  | words |
      | plan  | Plan  |
      | build | Build |

  Scenario: A step name that holds markup is written on its stone as plain text and adds no element to the page
    Given the scripted journey server reads the change "2026-12-09_first" as running for "tracker18", waiting on
      | step                          | run  |
      | <img-src=x-onerror=alert(1)> | plan |
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the stone of "<img-src=x-onerror=alert(1)>" carries the words "<img Src=x Onerror=alert(1)>" as text, and they add no element to the page

  Scenario: With motion paused, every stone keeps its words
    Given the scripted journey server reads the change "2026-12-09_first" as running for "tracker18", waiting on
      | step           | run            |
      | plan           | plan           |
      | code-integrity | code-integrity |
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    When the owner presses the "Pause motion" control
    Then the "Pause motion" control reads as pressed, with "Motion paused" beside it
    And the stones carry these words, from near to far
      | name           | words          |
      | plan           | Plan           |
      | code-integrity | Code Integrity |

  Scenario: An old reading kept after the server is lost keeps its stones and their words
    Given the scripted journey server reads the change "2026-12-09_first" as running for "tracker18", waiting on
      | step   | run    |
      | plan   | plan   |
      | review | review |
    And the project "tracker18" has the open station "Walk it", with no reached-when
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window 1440 by 900 CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And the stones carry these words, from near to far
      | name   | words  |
      | plan   | Plan   |
      | review | Review |
    When the scripted journey server's process exits, and it cannot be started again
    Then the project view shows the open station "Walk it", marked "old" in words
    And the stones carry these words, from near to far
      | name   | words  |
      | plan   | Plan   |
      | review | Review |

  Scenario Outline: On the fullest path, with motion running, every stone's words are read whole through every hop and the full turn, in a window <width> by <height>
    Given the scripted journey server reads the change "2026-12-09_first" as running for "tracker18", waiting on
      | step           | run            |
      | specs          | specs          |
      | spec-review    | spec-review    |
      | spec-fold      | spec-fold      |
      | red-behaviour  | red-behaviour  |
      | design         | design         |
      | plan           | plan           |
      | content        | content        |
      | implementation | implementation |
      | changelog      | changelog      |
      | code-integrity | code-integrity |
      | code-quality   | code-quality   |
      | security       | security       |
    And the project "tracker18" has the open station "Walk it", with no reached-when
    And the project "tracker18" has a picked seed "look-and-read" with 4 stations still ahead, named "Post 1" onward
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened in a window <width> by <height> CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Where the project stands" shows "Change in flight: 2026-12-09_first"
    When the scripted journey server now reads the change "2026-12-09_first" as running for "tracker18", waiting on
      | step  | run                              |
      | audit | audit-development-specs          |
      | audit | audit-development-design         |
      | audit | audit-development-plan           |
      | audit | audit-development-content        |
      | audit | audit-development-implementation |
    Then the stones carry these words, from near to far
      | name           | words                |
      | specs          | Specs                |
      | spec-review    | Spec Review          |
      | spec-fold      | Spec Fold            |
      | red-behaviour  | Red Behaviour        |
      | design         | Design               |
      | plan           | Plan                 |
      | content        | Content              |
      | implementation | Implementation       |
      | changelog      | Changelog            |
      | code-integrity | Code Integrity       |
      | code-quality   | Code Quality         |
      | security       | Security             |
      | audit          | Specs Audit          |
      | audit          | Design Audit         |
      | audit          | Plan Audit           |
      | audit          | Content Audit        |
      | audit          | Implementation Audit |
    And the words on every done stone are white, and the words on every running stone are the design's blue
    And every stone stands nearer than every gate, and every object's foot lies on the water below the horizon
    And every stone's words are painted whole at every moment of every ball's hop, inside their stone, at least 11px on the screen and at least 4.5 to 1 against what lies behind them
    And at each corner of the window the owner moves the pointer to, every stone's words are painted whole at every moment of every ball's hop, inside their stone, at least 11px on the screen and at least 4.5 to 1 against what lies behind them

    Examples:
      | width | height |
      | 1440  | 900    |
      | 960   | 900    |

  Scenario Outline: On the fullest path, with motion stopped, every stone's words are read whole, in a window <width> by <height>
    Given the scripted journey server reads the change "2026-12-09_first" as running for "tracker18", waiting on
      | step           | run            |
      | specs          | specs          |
      | spec-review    | spec-review    |
      | spec-fold      | spec-fold      |
      | red-behaviour  | red-behaviour  |
      | design         | design         |
      | plan           | plan           |
      | content        | content        |
      | implementation | implementation |
      | changelog      | changelog      |
      | code-integrity | code-integrity |
      | code-quality   | code-quality   |
      | security       | security       |
    And the project "tracker18" has the open station "Walk it", with no reached-when
    And ka-desk has been opened, has listed the folder "host" and has been quit
    When ka-desk is opened with reduced motion in a window <width> by <height> CSS pixels
    And the owner types "tracker18" into the "Project name" field and presses Enter
    Then the project view is the body, on the project "tracker18" of "host"
    And "Where the project stands" shows "Change in flight: 2026-12-09_first"
    When the scripted journey server now reads the change "2026-12-09_first" as running for "tracker18", waiting on
      | step  | run                              |
      | audit | audit-development-specs          |
      | audit | audit-development-design         |
      | audit | audit-development-plan           |
      | audit | audit-development-content        |
      | audit | audit-development-implementation |
    Then the stones carry these words, from near to far
      | name           | words                |
      | specs          | Specs                |
      | spec-review    | Spec Review          |
      | spec-fold      | Spec Fold            |
      | red-behaviour  | Red Behaviour        |
      | design         | Design               |
      | plan           | Plan                 |
      | content        | Content              |
      | implementation | Implementation       |
      | changelog      | Changelog            |
      | code-integrity | Code Integrity       |
      | code-quality   | Code Quality         |
      | security       | Security             |
      | audit          | Specs Audit          |
      | audit          | Design Audit         |
      | audit          | Plan Audit           |
      | audit          | Content Audit        |
      | audit          | Implementation Audit |
    And every stone's words are painted whole at every moment of every ball's hop, inside their stone, at least 11px on the screen and at least 4.5 to 1 against what lies behind them

    Examples:
      | width | height |
      | 1440  | 900    |
      | 960   | 900    |
