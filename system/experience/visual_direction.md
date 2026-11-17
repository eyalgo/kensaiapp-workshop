---
version: alpha
name: kensaiapp-workshop
description: The visual direction every product in kensaiapp-workshop inherits — depth, 3D, motion and effects that serve the product.
omitted:
  - section: colors
    reason: "This instance sets no shared value here, so each product decides."
  - section: typography
    reason: "This instance sets no shared value here, so each product decides."
  - section: spacing
    reason: "This instance sets no shared value here, so each product decides."
  - section: rounded
    reason: "This instance sets no shared value here, so each product decides."
  - section: components
    reason: "This instance sets no shared value here, so each product decides."
---

# Visual direction — kensaiapp-workshop

**Status:** Settled
**Owner:** CDO
**Version:** 2 — the bound line on depth, 3D, motion and effects now says that the fence's motion limits, such as reduced motion, hold over it.

## 0. What governs this file

The rules this document is authored under are `<CORE>/doctrine/setup/setting_up_an_instance.md`
§ The three rules. Read them there. Nothing in this file repeats them, and a copy that disagrees is
a bug in the copy (`<CORE>/doctrine/governance/single_source.md`).

## Overview

This document says what every product in this instance inherits visually. A product's design run
reads it when no value of its own and no limit answers the question in front of it. Each line
below carries one marker: `binds`, `may be replaced`, or none. The three markers are defined in
`<CORE>/doctrine/setup/setting_up_an_instance.md` § The marker vocabulary.

Every product here exists to show what Claude design can do. That aim comes from the instance's
second Way, `design-to-the-edge`, in `system/michi.md`. A Way is one of the endless goals the
instance steers by, and that file defines the term.

- **Every product uses depth, 3D, motion and effects in how it looks and moves.** A flat surface
  with these left out does not meet this line. Where a limit in
  `system/experience/visual_restrictions.md` stops or replaces motion, the limit holds. A product
  that pauses its motion or honours a person's reduced-motion setting still meets this line. — `binds`
- **Each effect has a job.** It shows where something came from or went, what changed, what can be
  acted on, or how surfaces stack in depth. An effect with none of these jobs is the first one a
  design run removes. — `may be replaced`
- **When nothing else decides, take the option with more depth or more motion.** That holds only
  while the limits in `system/experience/visual_restrictions.md` still hold. Where the richer option
  would break one, take the plainer option. — `may be replaced`

What a product's words say, and how they say it, is the verbal half of this layer. The
`experience-voice` skill writes that half, and this document sets nothing in it.

## Colors

This instance carries no shared colour. Each product decides its own palette, and `colors` is
declared in `omitted:` above.

## Typography

This instance carries no shared type levels. Each product decides its own, and `typography` is
declared in `omitted:` above.

## Layout

This instance carries no shared grid, content width or spacing scale. Each product decides its own,
and `spacing` is declared in `omitted:` above.

## Elevation & Depth

This instance carries no shared border or shadow values. How a product builds depth is its own
design run's call, inside the bound line in § Overview.

## Shapes

This instance carries no shared corner radius or border treatment. Each product decides its own,
and `rounded` is declared in `omitted:` above.

## Components

This instance holds no component contract across products. Each product defines its own, and
`components` is declared in `omitted:` above.

---

## Direction Review Notes

- **RN-1:** "Every product uses depth, 3D, motion and effects" is marked `binds` — *because* the
  owner declared it of every product, so the instance needs one answer across products: a shared
  identity. A product's design run cannot choose a flat design and still serve Way 2. The owner
  confirmed the marker on 2026-11-17. *(re: § Overview; source: citation, `system/michi.md:20-21`
  and `kensaiapp.md` § What this is about, and owner answer,
  `system/experience/trail/visual/cycle-2.md` § 2.1)*
- **RN-2:** "Each effect has a job" is marked `may be replaced` — *because* Way 2 says the effects
  serve the product, and the four jobs are this run's reading of serving. A product may find a job
  not on the list, so the line is a starting point rather than a rule. *(re: § Overview; source:
  citation, `system/michi.md:21`, reading by the CDO)*
- **RN-3:** "Take the option with more depth or more motion" is marked `may be replaced` — *because*
  Way 2 asks for effects pushed further each time, which settles which way a tie breaks. A product
  may still choose a plainer option on purpose. *(re: § Overview; source: citation,
  `system/michi.md:20-21`)*
- **RN-4:** Every token category is absent, declared as "each product decides" — *because* no owner
  statement names a shared palette, type, spacing, shape or component. Way 2 also asks each product
  to go further than the last, which a shared value would hold back. The owner confirmed this
  absence on 2026-11-17. *(re: `omitted:`; source: citation, `system/michi.md:20-21`, and owner
  answer, `system/experience/trail/visual/cycle-2.md` § 2.2)*
- **RN-5:** § Do's and Don'ts is dropped from this document — *because* the fence is
  `system/experience/visual_restrictions.md`, in this same folder, and a second copy of it here buys
  nothing. `omitted:` cannot carry this drop, since it accepts only token sections. *(re: § Do's and
  Don'ts; source: the template's settled shape)*
- **RN-6:** No line here binds the verbal medium — *because* the plain-words sentence of Way 2 is
  the verbal half's to write. The one limit that reaches both mediums is in the fence,
  `effect-not-sole-carrier`. *(re: § Overview; source: citation, `system/michi.md:22`)*
- **RN-7:** The linter's five `declared-omission` notes are accepted — *because* each follows from
  one token category this instance declares absent in `omitted:`. Those categories are `colors`,
  `typography`, `spacing`, `rounded` and `components`. The run of 2026-11-17 under
  `npx @google/design.md@0.4.0 lint` printed 0 errors, 0 warnings and 5 infos. *(re: `omitted:`;
  source: the linter's JSON summary, measured 2026-11-17)*
- **RN-8:** The bound line in § Overview gained two sentences in version 2, saying that the fence's
  motion limits hold over it — *because* the fence now holds `motion-can-pause` and
  `reduced-motion-honoured`. Both can stop or replace a product's motion. Without the added
  sentences, a reader could take the bound line and those limits for a conflict. The line still
  binds every product to use depth, 3D, motion and effects, as the owner confirmed. *(re:
  § Overview; source: owner answers, `system/experience/trail/visual/cycle-1.md` § 1.1 and § 1.2)*
