# Voice restrictions — kensaiapp-workshop

**Status:** Settled
**Owner:** Content Manager
**Version:** 2 — the owner confirmed the control-name check and the open brand voice, so nothing in the fence awaits an answer.

## 0. What governs this file

The rules this document is authored under are `<CORE>/doctrine/setup/setting_up_an_instance.md`
§ The three rules. Read them there. Nothing in this file repeats them, and a copy that disagrees is
a bug in the copy (`<CORE>/doctrine/governance/single_source.md`).

## 1. What this fence is

This document is the fence: the verbal limits every product in this instance holds. A product may
not relax one. The fence is over every word a product shows a person on a screen it renders: labels,
headings, page titles, instructions, error messages, status text and text alternatives for images.
It is also over any text a product speaks aloud. A product that shows or says no words is not bound
by it. No product is named here.

The two limits come from the visual half of this layer. `system/experience/visual_voice_contract.md`
marks both as reaching words, and each shares its slug with the entry that states it in
`system/experience/visual_restrictions.md`.

## 2. Entries

### `effect-not-sole-carrier` — Words say what an effect shows

- **The limit.** Whenever an effect signals a state, a change or an outcome, words on screen say the
  same thing. Motion, depth, glow, light and a colour shift are effects in this sense. The words stay
  visible after the effect has ended. The check is to stop every effect and read the screen's text.
  That text states each state, change and outcome the effect showed. Words that appear only while the
  effect runs do not meet this limit.
- **Where it comes from.** The owner's declaration in `system/michi.md:21-22`, Way 2,
  `design-to-the-edge`: "A person can still see what the product does and use it." The visual entry
  of the same slug, in `system/experience/visual_restrictions.md`, states the same limit for what is
  drawn, and the owner confirmed that entry on 2026-11-17
  (`system/experience/trail/visual/cycle-1.md` § 2.1).
- **Reaches.** Every product, on every screen it renders. Visual and voice: this entry is the verbal
  counterpart, under the same slug, and it is stated in the terms a reader of words checks.

### `wcag-2-2-aa` — Every word on screen meets the text criteria of WCAG 2.2 Level AA

- **The limit.** The words on every screen meet the Web Content Accessibility Guidelines (WCAG) 2.2
  at Level AA. Here that means each of the following, and a string breaks the limit when it fails one.
  - Every image or graphic that carries information has a text alternative that says what it shows.
    A graphic that carries none has an empty alternative (1.1.1).
  - Every screen has a title that names what the screen is for (2.4.2).
  - Every heading and every label says what its section or control is for (2.4.6).
  - Every input has a visible label or an instruction that says what to enter (3.3.2).
  - An error is named in text, says which input it concerns, and is never shown by colour or by an
    effect alone (3.3.1).
  - Where the fix for an error is known, the error text says it (3.3.3).
  - Every control has a name in text that says what it does, and a control with a visible label has a
    name that contains that label. This includes the control that pauses motion (2.5.3, 4.1.2).

  The check is the standard's own: each criterion is tested against the strings on the rendered
  screen.
- **Where it comes from.** The owner's answer of 2026-11-17: "Every product here meets WCAG 2.2 at
  Level AA." (`system/experience/trail/visual/cycle-1.md` § 1.1). The visual entry of the same slug
  names criteria 1.1.1, 2.4.2, 2.4.6, 3.3.1, 3.3.2 and 3.3.3 as the words the standard governs. The
  criteria 2.5.3 and 4.1.2 are this seat's addition, and § 4 explains why. The standard is WCAG 2.2, a
  Recommendation of the World Wide Web Consortium (W3C).
- **Reaches.** Every product, on every screen it renders. Visual and voice: this entry is the verbal
  counterpart, under the same slug, and it covers the words only. What a screen shows and how it
  operates are the visual entry's.

## 3. Deliberate absences

- **Brand voice, humour, formality and second person:** n/a. No owner statement, regulator or
  instance standard limits them. `system/michi.md` Way 2 says the words stay plain and says no more.
  A limit here would be a preference with no origin. What the instance leans toward is in
  `system/experience/voice_direction.md`. The owner confirmed this absence on 2026-11-17
  (`system/experience/trail/voice/cycle-1.md` § 2.2).
- **WCAG 2.2 Level AAA text criteria:** not fenced. The owner chose Level AA
  (`system/experience/trail/visual/cycle-1.md` § 1.1), so a reading-level criterion at Level AAA, such
  as 3.1.5, is outside the fence.
- **What Way 1 implies for a product's words:** n/a. Way 1, `show-it-real`, governs how the
  instance's own history and records are kept (`system/michi.md:11-16`). It says nothing about what a
  product says to the people who use it, so no verbal limit derives from it.

## 4. Review notes

- **RN-1:** `effect-not-sole-carrier` restates the visual entry's limit in the terms of a reader of
  words, and not as a copy — *because* the two checkers differ. One looks at what a stopped screen
  still shows. This one reads the strings that stay. The two entries share one origin and one slug,
  and each is checkable alone. *(re: `effect-not-sole-carrier`; source: citation,
  `system/michi.md:21-22`, `system/experience/visual_restrictions.md`, and owner answer,
  `system/experience/trail/visual/cycle-1.md` § 2.1)*
- **RN-2:** `wcag-2-2-aa` lists seven checks of words, each one tied to a criterion — *because* the
  owner named the standard and its level and not a list, so a string needs a named criterion to be
  tested against. The first six follow the criteria the visual entry gives as the verbal ones. *(re:
  `wcag-2-2-aa`; source: owner answer, `system/experience/trail/visual/cycle-1.md` § 1.1)*
- **RN-3:** The seventh check, on control names (2.5.3 and 4.1.2), is this seat's addition — *because*
  the visual entry `motion-can-pause` says the label of the pause control "is governed by the verbal
  counterpart of `wcag-2-2-aa`", and none of the six listed criteria names a control's own name
  (`system/experience/visual_restrictions.md`, `motion-can-pause`). The owner confirmed the
  addition on 2026-11-17 (`system/experience/trail/voice/cycle-1.md` § 2.1). *(re: `wcag-2-2-aa`;
  source: owner answer, `system/experience/trail/voice/cycle-1.md` § 2.1)*
- **RN-4:** No entry is drawn from the instance's doctrine — *because* `system/doctrine/` states no
  rule about what a product says to its users (checked 2026-11-17). The writing bar holds a
  document's own sentences and says so, in `system/doctrine/writing_bar.md` § 1.5, rule 1. *(re: all
  entries; source: citation, `system/doctrine/writing_bar.md`)*
- **RN-5:** No entry originates in the verbal medium, so this run records no new row in
  `system/experience/visual_voice_contract.md` — *because* both entries already have a row there that
  names `visual + voice`, and a slug takes one row. *(re: both entries; source: citation,
  `system/experience/visual_voice_contract.md`)*
- **RN-6:** Version 2 changes no limit — *because* the owner's two answers confirmed what version 1
  held: the seventh check of `wcag-2-2-aa` stays, and brand voice, humour, formality and second
  person stay unfenced. The edits record the confirmations, drop the awaiting-owner wording, and set
  the status to Settled, since no companion remains. *(re: all entries and § 3; source: owner answer,
  `system/experience/trail/voice/cycle-1.md` §§ 2.1 and 2.2)*
