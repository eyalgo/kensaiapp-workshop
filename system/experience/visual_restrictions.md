# Visual restrictions — kensaiapp-workshop

**Status:** Draft
**Owner:** CDO
**Version:** 1 — the first fence: three limits that keep every effect from hiding the product, blocking it, or carrying meaning alone.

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

Every limit here comes from the instance's second Way, `design-to-the-edge`, declared in
`system/michi.md`. A Way is one of the endless goals the instance steers by, and that file defines
the term. That Way asks every product to push depth, 3D, motion and effects as far as they go. The
fence marks where that push stops: at the point where an effect costs the person the product.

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
  ends takes its signal with it, so the person can no longer see what the product did. This
  reading of the Way is this run's, and it is awaiting the owner in
  `system/experience/visual_restrictions_open_issues.md` § 2.1.
- **Reaches.** Every product, on every screen it renders. Visual and voice: the visual entry
  requires a static mark or text beside the effect. The verbal counterpart, under this same slug,
  is the words that say what the effect shows.

## 3. Deliberate absences

- **Colour, type, layout, shape and brand marks:** n/a. No owner statement, regulator or instance
  standard limits them, and Way 2 asks each product to take its design further than the last. A
  limit here would be a preference with no origin.
- **Accessibility conformance:** not fenced yet. The instance holds no accessibility standard today
  (`system/doctrine/` checked 2026-11-17). Whether it should is awaiting the owner in
  `system/experience/visual_restrictions_open_issues.md` § 1.1.
- **Reduced motion:** not fenced yet, for the same reason. It is awaiting the owner in
  `system/experience/visual_restrictions_open_issues.md` § 1.2.
- **What Way 1 implies for a screen:** n/a. Way 1, `show-it-real`, governs how the instance's own
  history and records are kept (`system/michi.md:10-16`). It says nothing about what a product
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
- **RN-3:** `effect-not-sole-carrier` is this run's reading of "can still see what the product does"
  — *because* a signal that exists only while an effect plays is gone the moment the effect ends. It
  is the one entry here that reaches the verbal medium, since its remedy is often words. The
  reading is awaiting the owner in `system/experience/visual_restrictions_open_issues.md` § 2.1.
  *(re: `effect-not-sole-carrier`; source: citation, `system/michi.md:21-22`, reading awaiting the owner)*
- **RN-4:** No entry is drawn from the instance's doctrine — *because* `system/doctrine/` states no
  visual rule today (checked 2026-11-17), so there is nothing to cite there. *(re: all entries;
  source: citation, `system/doctrine/kensaiapp_doctrine.md`)*
