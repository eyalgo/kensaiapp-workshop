<!-- Template-file metadata is stamped by the merge, never on a change branch; this file carries none. -->

# Change Text — Set the scene moving, and let the owner stop it

**Date:** 2026-12-10
**Category:** feature
**Behaviour:** changing

---

## Text

This change puts three short strings in front of the owner. All three sit in the header at its right
end, on every screen and over every open layer. Each string below is whole and stands alone. None
has a variable part, and none is joined to another string or to a separator character.

### The header's "Pause motion" control, on every screen

**The control is off (not pressed): motion runs, or macOS alone has stopped it**

> Pause motion

When the person sees it: the owner can press it, or press Enter or Space on it, to stop everything on the screen that moves on its own.

**The control is on (pressed): the owner has paused motion**

> Pause motion

When the person sees it: nothing moves on its own, and the owner can press the same control again to turn the pause off. The visible label stays the same. Assistive technology reads the control as pressed, and the words "Motion paused" stand beside it.

**The control's accessible name, in both states**

> Pause motion

When the person sees it: a screen reader announces this name with the control's pressed or not-pressed state. No other words are added to the name, because only one such control is on any screen.

### The line beside the control while motion is paused

**The control is on (whatever macOS's setting is)**

> Motion paused

When the person sees it: the owner has turned the pause on in this session, so nothing on the screen moves on its own. The words stay until the owner turns the control off.

**The control is off**

No text is shown. The words "Motion paused" are absent, not replaced by other words.

### The line beside the control while macOS asks for reduced motion

**macOS's reduced-motion setting is on (whatever the control says)**

> Motion reduced by macOS

When the person sees it: macOS asks apps to reduce motion, so ka-desk moves nothing on its own, and turning "Pause motion" off will not start motion. The words go away by themselves once the setting is turned off in macOS.

**macOS's reduced-motion setting is on and the control is on: both lines show**

> Motion paused

> Motion reduced by macOS

When the person sees it: both are true, so both stand beside the control. They are two separate strings, read in this order: "Motion paused" first, then "Motion reduced by macOS". They are never merged into one sentence.

**macOS's reduced-motion setting is off**

No text is shown. The words "Motion reduced by macOS" are absent, not replaced by other words.

---

## Wording decisions

- **The three strings are kept word for word as `products/ka-desk/docs/UXD.md` UX-I16 fixes them.** The spec's rules CP-482, CP-485 and CP-486 quote them, and QA's committed Behave scenarios assert them exactly (`products/ka-desk/.behave/features/motion_page.py` lines 50–51). Each one meets `products/ka-desk/docs/CONTENT.md` § Grammar and mechanics as it stands: sentence case, and no final period on a control label or a standalone status label. So no rewording was needed or made.
- **The control's visible label stays "Pause motion" while it is on, and does not change to "Resume motion" or similar.** UX-I16 makes it one toggle that "reads as pressed" while on. A label that changed with its state would make a screen reader say "Resume motion, pressed", which leaves the owner unsure whether motion is paused or not. `CONTENT.md` § Accessibility of text also says that pressed-state information stays with assistive technology rather than being repeated as visible words.
- **The accessible name is the visible label alone.** `CONTENT.md` § Accessibility of text adds an object to a name only "when several controls share a label". There is one "Pause motion" control per screen, so nothing is added.
- **"Motion reduced by macOS" is kept, although ka-desk stops all motion rather than reducing it.** The words name the setting the owner turned on in macOS and say who asked for it, which the system does establish, because the `native-services` adapter reads that setting. Changing the words would move text that UX-I16 fixes and that a committed scenario asserts. They claim only that macOS asked, which is true, and say nothing false about how much ka-desk stops.
- **The order when both lines show is fixed: "Motion paused", then "Motion reduced by macOS".** The spec and the design say both stand beside the control and leave their order open (Locked Answers, Gap 6). "Motion paused" comes first because it reports the owner's own press on the control. The macOS line follows it as the second, independent reason. Fixing the order here means the Developer chooses no sequence of words. Where the strings sit on screen, and the space between them, stay with the design.
- **No separator character is part of either string.** `CONTENT.md` § Grammar and mechanics allows a middle dot between short independent facts, but it does not require one. Each line stands in its own element, so adding a dot would be a character the Developer had to place without it being written here.
- **No status announcement is written for turning the control on or off, or for macOS's setting changing.** The spec's Out of Scope says the control's pressed state is read from the control itself, and UXD UX-A9 lists no such announcement. `CONTENT.md` § Accessibility of text says to announce only the events UX-A9 lists.
- **No alternative text is written for the clouds, lanterns, running ball or water lines.** The scene stays hidden from assistive technology (spec CP-490). `CONTENT.md` § Accessibility of text says the duplicate journey scene adds no spoken narration.
- **No words are written for "ka-desk cannot tell whether macOS asks for reduced motion".** The spec parked that case in `deferred_decisions.md` for the content seat. The design says it cannot arise in a release build, because macOS answers that question with a plain yes or no that cannot fail (`change_design.md` § Architect Review Notes, the test build's unreadable setting file). In the test build, a setting file that cannot be read counts as off and writes a log line. A log line is not text on the screen, so this change publishes no words for that case.
- **The change lines that now rise keep their words.** Spec CP-481 moves "No longer given by KensaiApp's journey server · {age}" and its return line, and changes none of their words. The "shown again" wording stays out of this change, as the spec's Out of Scope says.

---

## Findings for the Content Manager

None. `CONTENT.md` § Traceability, row UX-I15–UX-I18, covers the pause and reduced-motion words, and its rules answered every string here.
