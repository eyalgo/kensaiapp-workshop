# Self-answer report — DESIGN.md

## Header

- **Companion:** products/tracker18/docs/DESIGN_open_issues.md
- **Document:** products/tracker18/docs/DESIGN.md
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-17
- **Sources re-read:**
  - W3C WAI-ARIA Authoring Practices, button pattern
    (`https://www.w3.org/WAI/ARIA/apg/patterns/button/`), re-read 2026-11-17. It says "it is
    critical the label on a toggle does not change when its state changes". In its mute example, if
    the label changes from "Mute" to "Unmute" instead, "the aria-pressed attribute would not be
    needed". It gives no separate guidance on announcing a state change. § 2.1 rests on this, and the
    page still says what the item quotes.

## Items worked

### 2.1 — The pause control is a plain button and carries no pressed state

- **Bucket:** 2. Choices to confirm
- **Verdict:** confirmed with addition
- **Why:** The pressed state goes and the control becomes a plain button. The draft holds, and for
  the reason it gives. I add two cases it does not cover.

  The draft is sound. `DESIGN.md` § Components, the display controls, already gives the control a
  word for playing and a word for paused, so its visible label changes with the state. SRS FR-48
  asks the control to say in words whether motion is playing or paused. UXD UX-F12 and UX-S11 ask the
  same. UXD UX-A5 asks each display control to have a name that contains its visible label and says
  what is in effect now. `CONTENT.md` § Message patterns, Display controls, fixes those labels and
  names, and its RN-13 records that the change belongs here. The Authoring Practices page, re-read
  today, says a toggle's label must not change, and that a control whose label changes needs no
  `aria-pressed`. A control that did both would state its state twice. Keeping the pressed state
  would mean freezing the label, which goes against three settled documents to keep one sentence of
  this one. Nothing I checked contradicts the draft.

  **Addition 1: the third label.** The draft says the visible word says "whether motion is playing or
  paused". `CONTENT.md` fixes a third label, "Motion reduced by your machine", for a machine that
  asks for reduced motion while the saved setting is playing (UXD UX-F12 keeps the control shown and
  working under reduced motion). `DESIGN.md` names an icon only for playing and for paused. A fold
  that took the draft word for word would leave the third label with no icon. It takes the two bars,
  the icon of "Motion playing", because in both states the saved setting is playing and a press
  pauses. The word, not the icon, tells them apart, as § Shapes requires: an icon always sits beside
  a word. The label is the longest of the three, so the paragraph also says it is never cut off or
  shrunk, and the control takes the width its label needs. That is the same rule § Layout gives every
  row inside a slab.

  **Addition 2: the announcement.** With `aria-pressed` gone, nothing changes on a press except the
  label and the name. `CONTENT.md` § Accessibility of text requires a change to a display control to
  be announced as a status message without moving focus, and says `DESIGN.md` and the SDD decide
  how. UXD UX-A5 carries status messages under SC 4.1.3. So the paragraph that drops the pressed
  state also says the new label is announced as a status message, without moving focus, and only
  once the setting is saved (UXD UX-F12, "a result is shown only once it is saved"). It also says
  that a save that fails leaves the label as it was and shows UX-I5's message. How the message is
  built is the SDD's, and this document does not name a mechanism. I did not rest this on any claim
  about how a particular screen reader treats a changed name. I found no source for one, and the
  settled requirement is enough.

  The failure paths. *Absent:* the unreadable-data page has no pause control (SRS FR-48), so nothing
  changes there. *Stale:* the page opens with the saved setting in effect (SRS FR-63), so the label
  is right from the first frame. *Refused:* a failed save is covered by addition 2. *Concurrent:*
  another open page sees the change on its next load (SRS FR-64). This item does not change that.

  The seat is this document's. The edit lands in `DESIGN.md`, and the answer commits no person, money
  or outside party. I could name no ground I cannot see. I was not close to overriding. An override
  would have needed a reason to keep the pressed state that outweighs FR-48, UX-A5 and UX-S11, and I
  found none.

  I also read the theme control's paragraph, which the item leaves out. `CONTENT.md` makes the theme
  caption the group's accessible description and leaves how that is built to `DESIGN.md` and the SDD.
  `DESIGN.md` says nothing false about it and contradicts nothing, and the wiring is a build detail,
  so I raised no change for it.

## Left for the owner

None this run.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

- **products/tracker18/docs/DESIGN.md** — `<CORE>/launchers/skill/launcher.sh product-design tracker18`
