# Visual restrictions — kensaiapp-workshop

**Status:** Settled
**Owner:** CDO
**Version:** 2 — adds WCAG 2.2 Level AA as the floor every product holds, with four limits on contrast over effects, flashing, pausing motion and reduced motion.

## 0. What governs this file

The rules this document is authored under are `<CORE>/doctrine/setup/setting_up_an_instance.md`
§ The three rules. Read them there. Nothing in this file repeats them, and a copy that disagrees is
a bug in the copy (`<CORE>/doctrine/governance/single_source.md`).

## 1. What this fence is

This document is the fence: the visual limits every product in this instance holds. A product may
not relax one, and a product's own design run starts inside them. The fence is over every screen a
product renders for a person to look at and act on. It covers each moment of a rendered screen,
including transitions, 3D scenes and ambient motion. A product that renders no screen is not bound
by it.

The limits come from two places. The first is the instance's second Way, `design-to-the-edge`,
declared in `system/michi.md`. A Way is one of the endless goals the instance steers by, and that
file defines the term. That Way asks every product to push depth, 3D, motion and effects as far as
they go. The fence marks where that push stops: at the point where an effect costs the person the
product. The second is the owner's answers of 2026-11-17 on accessibility and reduced motion, kept
in `system/experience/trail/visual/cycle-1.md`.

## 2. Entries

### `effects-never-hide` — An effect never covers or distorts what the person needs

- **The limit.** No effect may cover, blur, distort or move content or a control so that a person
  cannot read it or reach it. This holds for depth, 3D, motion, particles, light and every other
  effect. A transition between two states may move content while it runs. When the transition ends,
  every piece of text that carries information is readable and every control is in reach. The check
  is to stop the screen at any moment after a transition has ended. All of its text can then be
  read and all of its controls can be reached.
- **Where it comes from.** The owner's declaration in `system/michi.md:21-22`, Way 2,
  `design-to-the-edge`: "The effects serve the product and never hide it. A person can still see
  what the product does and use it."
- **Reaches.** Every product, on every screen it renders. Visual only: what an effect covers or
  distorts is a visual breach, and it has no wording form.

### `effects-never-block` — An effect never makes a person wait to act

- **The limit.** A control that is on screen accepts input while any effect runs. No product makes a
  person wait for an animation, an intro sequence or a 3D scene to finish before a control works. A
  person may wait for the work itself, such as loading or saving, and never for an effect. An effect
  that plays when a screen opens can be skipped by the first input the person makes.
- **Where it comes from.** The owner's declaration in `system/michi.md:21-22`, Way 2,
  `design-to-the-edge`: "A person can still see what the product does and use it."
- **Reaches.** Every product, on every screen it renders. Visual only: the breach is a control that
  does not respond while something moves, and it has no wording form.

### `effect-not-sole-carrier` — An effect is never the only thing that says what happened

- **The limit.** No product shows a state, a change or an outcome only through an effect. Motion,
  depth, glow, light and a colour shift are effects in this sense. Whatever an effect signals is
  also on screen as text or as a static mark. That text or mark stays visible after the effect has
  ended. The check is to look at the screen once every effect has stopped. The person can still see
  what happened.
- **Where it comes from.** The owner's declaration in `system/michi.md:21-22`, Way 2,
  `design-to-the-edge`: "A person can still see what the product does and use it." An effect that
  ends takes its signal with it, so the person can no longer see what the product did. That reading
  of the Way was the CDO's, and the owner confirmed it on 2026-11-17
  (`system/experience/trail/visual/cycle-1.md` § 2.1).
- **Reaches.** Every product, on every screen it renders. Visual and voice: the visual entry
  requires a static mark or text beside the effect. The verbal counterpart, under this same slug,
  is the words that say what the effect shows.

### `wcag-2-2-aa` — Every screen meets WCAG 2.2 at Level AA

- **The limit.** Every screen a product renders meets the Web Content Accessibility Guidelines
  (WCAG) 2.2 at Level AA. Here that means every success criterion at Level A and Level AA that
  governs what a person sees or operates. Among them are text contrast (1.4.3) and non-text contrast
  (1.4.11). Others are resize text (1.4.4), reflow (1.4.10), focus visible (2.4.7), focus not
  obscured (2.4.11) and target size (2.5.8). The check is the standard's own: each of those criteria
  is tested on the rendered screen, with every effect running. The four entries after this one say
  where this instance's effects most often meet the standard. They add to it and never narrow it.
- **Where it comes from.** The owner's answer of 2026-11-17: "Every product here meets WCAG 2.2 at
  Level AA." (`system/experience/trail/visual/cycle-1.md` § 1.1). The standard is WCAG 2.2, a
  Recommendation of the World Wide Web Consortium (W3C).
- **Reaches.** Every product, on every screen it renders. Visual and voice: the standard also
  governs words. The verbal counterpart, under this same slug, is the words the standard governs:
  labels, instructions, error messages, page titles and text alternatives (1.1.1, 2.4.2, 2.4.6,
  3.3.1, 3.3.2, 3.3.3).

### `contrast-over-effects` — Text over an effect keeps its contrast at every moment

- **The limit.** Text drawn over an effect meets the WCAG 2.2 contrast ratios against every colour
  the effect shows behind it. Body text holds 4.5 to 1, and large text holds 3 to 1 (1.4.3). A
  control, or a graphic a person needs to understand the screen, holds 3 to 1 against what is behind
  it (1.4.11). The check is to measure the ratio against the lightest and the darkest colour the
  effect reaches behind that text, at any moment it is on screen.
- **Where it comes from.** The owner's answer on WCAG 2.2 Level AA
  (`system/experience/trail/visual/cycle-1.md` § 1.1). The item it answered named this contrast floor
  as one of the limits the standard would add.
- **Reaches.** Every product, on every screen where text or a control sits over an effect. Visual
  only: the breach is a ratio between two colours, and it has no wording form.

### `flashing-under-threshold` — Nothing flashes more than three times a second

- **The limit.** Nothing on screen flashes more than three times in any one second. The one
  exception is a flash that stays below the general flash and red flash thresholds WCAG 2.2 defines
  at 2.3.1. Light, glow, particles and 3D lighting are held to this limit like any other content.
  The check is to count the flashes in any one-second stretch of the screen.
- **Where it comes from.** The owner's answer on WCAG 2.2 Level AA
  (`system/experience/trail/visual/cycle-1.md` § 1.1). The item it answered named this limit, 2.3.1,
  as one the standard would add.
- **Reaches.** Every product, on every screen it renders. Visual only: a flash is a change of light
  on screen, and it has no wording form.

### `motion-can-pause` — Long motion that starts on its own can be paused

- **The limit.** Some motion starts on its own, lasts more than five seconds and runs beside other
  content. That motion has a control that pauses it, stops it or hides it (WCAG 2.2, 2.2.2). Ambient
  motion counts, such as a 3D scene that keeps moving behind a screen or particles that keep
  drifting. The one exception is the standard's own: motion that is essential to what the screen
  does. The check is to find that control on any screen whose motion runs past five seconds.
- **Where it comes from.** The owner's answer on WCAG 2.2 Level AA
  (`system/experience/trail/visual/cycle-1.md` § 1.1). The item it answered named this pause control
  as one of the limits the standard would add.
- **Reaches.** Every product, on every screen with motion that runs past five seconds. Visual only:
  the breach is motion with no way to stop it. The control's label is a word, and it is governed by
  the verbal counterpart of `wcag-2-2-aa`.

### `reduced-motion-honoured` — A person's reduced-motion setting is honoured

- **The limit.** Where the person's system asks for reduced motion, a product replaces movement and
  3D camera motion with a fade or a static state, and every function still works. The check is to
  turn the system's reduced-motion setting on and use the screen. Nothing on it moves except by a
  fade, and every control still does what it did before.
- **Where it comes from.** The owner's answer of 2026-11-17: "Every product honours the
  reduced-motion setting, as the proposed entry `reduced-motion-honoured` states it."
  (`system/experience/trail/visual/cycle-1.md` § 1.2). The limit is worded as that item proposed it.
- **Reaches.** Every product, on every screen it renders. Visual only: the breach is something that
  moves when the person asked for less motion, and it has no wording form.

## 3. Deliberate absences

- **Colour, type, layout, shape and brand marks:** n/a. No owner statement, regulator or instance
  standard limits them, and Way 2 asks each product to take its design further than the last. A
  limit here would be a preference with no origin.
- **WCAG 2.2 Level AAA:** not fenced, apart from reduced motion. The owner chose Level AA
  (`system/experience/trail/visual/cycle-1.md` § 1.1). Reduced motion sits at Level AAA in the
  standard (2.3.3), and it is fenced only because the owner chose it on its own (§ 1.2 of the same
  file).
- **What Way 1 implies for a screen:** n/a. Way 1, `show-it-real`, governs how the instance's own
  history and records are kept (`system/michi.md:11-16`). It says nothing about what a product
  renders, so no visual limit derives from it.

## 4. Review notes

- **RN-1:** `effects-never-hide` is written as a limit on the settled screen, with a carve-out for a
  running transition — *because* every transition moves content while it runs. A limit with no
  carve-out would forbid motion, which Way 2 asks for. The carve-out ends when the transition does,
  which keeps the limit checkable. *(re: `effects-never-hide`; source: citation, `system/michi.md:20-22`)*
- **RN-2:** `effects-never-block` separates waiting for work from waiting for an effect — *because*
  loading and saving are part of what a product does. An effect that holds a control back is the
  effect standing in front of the product. The skip-on-first-input clause makes an opening
  effect checkable without banning it. *(re: `effects-never-block`; source: citation,
  `system/michi.md:21-22`)*
- **RN-3:** `effect-not-sole-carrier` is the CDO's reading of "can still see what the product does"
  — *because* a signal that exists only while an effect plays is gone the moment the effect ends. It
  reaches the verbal medium, since its remedy is often words. In version 1 the reading was awaiting
  the owner. The owner confirmed it, so only that note changed and the limit's text did not.
  *(re: `effect-not-sole-carrier`; source: citation, `system/michi.md:21-22`, and owner answer,
  `system/experience/trail/visual/cycle-1.md` § 2.1)*
- **RN-4:** No entry is drawn from the instance's doctrine — *because* `system/doctrine/` states no
  visual rule (checked 2026-11-17), so there is nothing to cite there. The accessibility standard
  this fence now holds comes from the owner's answer, not from doctrine. *(re: all entries; source:
  citation, `system/doctrine/kensaiapp_doctrine.md`)*
- **RN-5:** `wcag-2-2-aa` is written as one entry over the whole standard — *because* the owner's
  answer names the standard and its level, not a list of criteria. The criteria the entry names are
  the ones a screen's look and operation decide, so a reader knows what to test. It reaches the
  verbal medium because WCAG 2.2 also governs labels, error messages and text alternatives. *(re:
  `wcag-2-2-aa`; source: owner answer, `system/experience/trail/visual/cycle-1.md` § 1.1)*
- **RN-6:** `contrast-over-effects`, `flashing-under-threshold` and `motion-can-pause` are written as
  their own entries, though `wcag-2-2-aa` already covers them — *because* they are where Way 2's
  effects most often break the standard. The item the owner answered named all three as limits the
  standard would add. Each gives a design run one check it can make on a moving screen. *(re:
  `contrast-over-effects`, `flashing-under-threshold`, `motion-can-pause`; source: owner answer,
  `system/experience/trail/visual/cycle-1.md` § 1.1)*
- **RN-7:** `reduced-motion-honoured` keeps the proposed entry's words, and adds only the sentence
  that says how to check it — *because* the owner's answer accepted the entry "as the proposed entry
  states it". *(re: `reduced-motion-honoured`; source: owner answer,
  `system/experience/trail/visual/cycle-1.md` § 1.2)*
- **RN-8:** The Way 1 line in § 3 cited `system/michi.md:10-16` in version 1, and now cites lines
  11-16 — *because* line 10 is blank and Way 1's heading is line 11 (checked 2026-11-17). *(re: § 3;
  source: citation, `system/michi.md:11-16`)*
