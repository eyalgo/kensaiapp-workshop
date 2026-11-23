# PRD — tracker18

**Status:** Settled
**Owner:** CPO
**Version:** 5 — the automated checks run in the current release of Chrome and of Firefox, and in WebKit, the engine Safari is built on, run with no window (headless WebKit), in place of the released Safari; Safari stays a supported browser where the machine is a Mac, and the owner's own pass/fail calls may still be made in it. At 4: tracker18 supports three browsers, Chrome, Firefox and, where the machine is a Mac, Safari, and no longer supports Edge; every automated check passes in each of the three. At 3: the breathing border is on overdue tasks: it starts on the day a task becomes overdue, stops when the task is done or cancelled, and holds still, with the word "Overdue" on the card, while motion is paused or reduced. At 2: the pause control covers every motion that runs past five seconds, the focused text field's beam included; the theme follows the machine's setting until the operator picks one; tracker18 opens at a browser address of its own; the automated checks run in all four supported browsers, and the network-off run also checks the fonts and that nothing loads from outside the machine; where the design system shows a move or a screen tracker17 does not have, tracker18 leaves it out. At 1: tracker17's task tracker kept whole, with a new surface built on the tracker18 design system, a control that pauses motion, and the fonts shipped with the product.

This document says what tracker18 is, who it is for, and what counts as done. Paths in it are
written from the instance root.

---

## Blurb

tracker18 is tracker17 rebuilt with a new look: the same small task tracker you run on your own
machine and use in your browser, with the same features and the same rules. Its surface has depth,
3D, motion and effects, so a developer can see what Claude design does with a whole working product.

## Purpose

tracker18 shows what Claude design can do with a real product. It is the task tracker tracker17
already is, with the same features and the same rules. What changes is the surface. It is built on a
design system made for motion first, with depth, 3D and effects.
*(confirmed: `products/tracker18/docs/trail/prd/cycle-1.md` § 1.1)*

It is needed now for two reasons. tracker17 is finished and stays in this instance as a record
(`kensaiapp.md` § What this is about). And this instance exists to show what Claude design can do
(`system/michi.md`, Way 2, `design-to-the-edge`). tracker18 puts that aim on a product whose
features are already finished.

## Problem Statement

Someone who wants to see what Claude design can do has no real, working product to look at. They can
see demos and previews of single components. They cannot see a whole app where the design carries
real features from end to end. tracker17 shows how kensaiapp builds an app, but its surface is plain.
*(confirmed: `products/tracker18/docs/trail/prd/cycle-1.md` § 1.3)*

## Why This

- **The nearest alternative is a demo or a component preview.** It shows an effect in isolation. It
  does not show the effect carrying a real feature, with real rules, real refusals and real saved data.
- **The other alternative is tracker17 itself.** It is the same product, and it works. Its surface is
  plain, so it shows how kensaiapp builds an app and not what Claude design can do.
- **What tracker18 adds** is the same product with a showcase surface. A reader can put the two side
  by side and see that only the surface changed. *(confirmed: `products/tracker18/docs/trail/prd/cycle-1.md` § 1.3)*
- **Not yet proven:** that a surface this rich can keep tracker17's simplicity. A reader of the code
  may find the motion and 3D harder to follow than the product they serve (see Risks).

## Target Users

The same two people as tracker17. *(confirmed: `products/tracker18/docs/trail/prd/cycle-1.md` § 1.2)*

- **The reader** — a developer who is curious about how kensaiapp builds apps, and who now also wants
  to see what Claude design can do with a real product. Until outside readers arrive, the owner stands
  in for this person.
- **The operator** — the one person who runs tracker18 on their own machine and uses it in the
  browser. Team members appear only as the names that tasks are assigned to. They do not sign in or
  use it themselves.

## Goals

- **It works the same as tracker17.** Every feature and rule behaves as tracker17 defines it, in the
  browser and in the automated tests.
- **It is simple to set up.** Someone going from a fresh copy to a working tracker in their browser
  needs only the written instructions.
- **It is simple to read.** A reader can take in the whole product, and follow one feature from its
  definition to its code and tests.
- **It shows what Claude design can do.** Depth, 3D, motion and effects carry the product, as the
  tracker18 design system describes them.
- **It holds the instance's limits while it does so.** The showcase never costs a person the
  product: what it shows stays readable, reachable and usable for everyone, including people who ask
  for less motion.
- **It costs nothing to run, and it earns nothing.** It runs on the operator's machine and uses no
  outside service, paid or free. There is no revenue story, because it is an example and not a
  business. *(confirmed: `products/tracker18/docs/trail/prd/cycle-1.md` § 1.8)*

The full ambition would be a tracker a team shares over a network, with the same showcase surface on
every screen size. This version keeps tracker17's product exactly, on a desktop browser, and changes
only the surface. That cut is deliberate, because the product's job is to let the two be compared.
*(added — not in the input; confirmed: `products/tracker18/docs/trail/prd/cycle-2.md` § 2.8)*

## Success Metrics

Four bars, the three tracker17 carries and one for the look.
*(confirmed: `products/tracker18/docs/trail/prd/cycle-1.md` § 1.6)* Each bar is checked before the
product is called done, and again on every later release.
*(added — not in the input; confirmed: `products/tracker18/docs/trail/prd/cycle-2.md` § 2.7)*

Wherever a bar runs an automated check, that check passes in Chrome and in Firefox, at the release
of each that is current on the day the bar is checked. It also passes in headless WebKit: WebKit,
the engine Safari is built on, run with no window. Headless WebKit stands in for the released
Safari, so the automated checks do not show what only the released Safari does. Where a bar is the
owner's own pass/fail call, the owner may make it in any one of the three supported browsers
(UX Notes), the released Safari included.
*(added — not in the input; confirmed: `products/tracker18/docs/trail/prd/cycle-2.md` § 2.6; changed
from four to three — confirmed: `products/tracker18/docs/trail/prd/cycle-4.md` § 4.1; headless WebKit
in place of the released Safari — confirmed: `products/tracker18/docs/trail/prd/cycle-5.md` § 4.1)*

- **Works** (Key Use Cases 3–5): the owner runs Key Use Cases 3, 4 and 5 in the browser with no error
  and no wrong result. A right result is the one tracker17's rules give. The full automated suite
  passes, with all three of its layers present: unit, integration and end-to-end. The same run also
  passes with the machine's network turned off. That network-off run also checks two things: every
  screen shows the design system's own three type families, and the tracker loads nothing from
  outside the machine.
  *(the network-off conditions are added — not in the input; confirmed: `products/tracker18/docs/trail/prd/cycle-2.md` § 2.7)*
- **Simple to set up** (Key Use Case 1): the owner starts on a machine that has only the product's
  stated prerequisites. Working from a fresh copy and only the written setup instructions, they reach
  the tracker open in the browser. It takes no more than three commands and no more than ten minutes.
  Commands joined with `&&` or `;` count as separate commands. Nothing along the way asks for an
  account, a key or a sign-up.
- **Simple to read** (Key Use Case 2): the owner reads the code cold and judges it simple. This is a
  pass/fail call by the owner, and no line count stands in for it. The owner also picks any one Core
  Feature the operator uses, at the time of the check. They trace it from the product definition to
  the code that builds it and the tests that check it. They reach each step through what the
  documents and the code point to, never by searching. The trace is a pass/fail call by the owner too.
- **Shows the design** (Key Use Cases 3–5, as the operator sees them): two parts, and both must pass.
  - The owner uses tracker18 and judges that it shows what Claude design can do, with depth, 3D,
    motion and effects as the tracker18 design system describes them. This is a pass/fail call by the
    owner.
  - Every limit in `system/experience/visual_restrictions.md` and `system/experience/voice_restrictions.md`
    passes its own check on every screen. The checks run in both themes, and with the machine's
    reduced-motion setting both off and on.
    *(the both-themes condition is added — not in the input; confirmed: `products/tracker18/docs/trail/prd/cycle-2.md` § 2.3)*

## Key Use Cases

The same five as tracker17. *(confirmed: `products/tracker18/docs/trail/prd/cycle-1.md` § 1.4)*

1. A reader gets a copy of tracker18, follows the setup instructions, and has it open in their
   browser.
2. A reader reads the code and its tests, and follows one feature from the product definition to
   where it is built and where it is tested.
3. The operator creates a project and adds tasks with a priority, a due date, labels and an assignee.
   They move a task through its statuses, and they see an invalid move refused with a clear reason.
4. The operator narrows a task list by status, priority, assignee, label, due-date range or overdue,
   sorts it, and opens a project summary.
5. The operator comments on a task, and the comment appears under their name with the time it was
   written.

## Core Features

**tracker18 has exactly tracker17's features and rules.** They are the ones `products/tracker17/docs/PRD.md`
§ Core Features states at its version 9, and this document does not restate them. Where this document
and that section seem to differ on a feature or a rule, that section governs.
*(confirmed: `products/tracker18/docs/trail/prd/cycle-1.md` § 1.4 and § 1.5)* A later change to
tracker17's PRD reaches tracker18 only when this document says so.
*(the version-9 pin is added — not in the input; confirmed: `products/tracker18/docs/trail/prd/cycle-2.md` § 2.1)*

tracker18 adds no feature to those. It adds the following to the product's surface:

- **The tracker18 design surface.** Every screen is built on the tracker18 design system, kept at
  `system/projects/tracker18/material/tracker18-design-system/`. It sets the look and the motion:
  depth, 3D, motion and effects. None of tracker17's visual choices carry over.
  *(verified: `system/projects/tracker18/material/tracker18-design-system/README.md`, its opening)*
- **A control that pauses motion.** Some motion keeps running beside content: the drifting
  background, the swaying stage, the turning count display, the spinner on in-progress statuses
  *(confirmed: `products/tracker18/docs/trail/prd/cycle-1.md` § 1.10)*, and the breathing border on
  overdue tasks *(changed — the setup answer put this loop on critical tasks; verified:
  `system/projects/tracker18/material/tracker18-design-system/components/TaskSlab/README.md`, its
  overdue line; confirmed: `products/tracker18/docs/trail/prd/cycle-3.md` § 2.1)*. So does the
  beam that keeps turning round a text field while it has focus *(added — not in the input; verified:
  `system/projects/tracker18/material/tracker18-design-system/components/Field/README.md`, its focus
  line; confirmed: `products/tracker18/docs/trail/prd/cycle-2.md` § 2.4)*. A visible control pauses
  all of it. *(confirmed: `products/tracker18/docs/trail/prd/cycle-1.md` § 1.10)* The pause covers any
  motion that keeps running for more than five seconds, whatever started it, including motion that
  starts when the operator points at something or moves focus to it. Only moves that end within five
  seconds still play while paused, such as a task travelling to its new status. The pause stays in
  effect until the operator turns motion back on, including after the tracker is stopped and started
  again. *(added — not in the input; confirmed: `products/tracker18/docs/trail/prd/cycle-2.md` § 2.4)*
  The breathing border follows tracker17's overdue rule, which tracker18 keeps. It starts on the day
  a task becomes overdue, and it stops when the task is `done` or `cancelled`, even if its due date
  has passed. While motion is paused, or when the machine asks for reduced motion, the border holds
  still in the design system's overdue colour, and the word "Overdue" stays on the card.
  *(confirmed: `products/tracker18/docs/trail/prd/cycle-3.md` § 2.1)*
- **Two themes.** tracker18 offers both themes the design system carries, Night and Day. Until the
  operator picks one, it follows the machine's light or dark setting, including when that setting
  changes. Once the operator picks, their pick holds, even if the machine's setting changes later, and
  the tracker keeps it. *(added — not in the input; confirmed: `products/tracker18/docs/trail/prd/cycle-2.md` § 2.3)*
- **Its fonts ship with it.** The design system's three type families are part of the product, so the
  tracker needs no network to look as designed. *(confirmed: `products/tracker18/docs/trail/prd/cycle-1.md` § 1.8)*
  All three are licensed under the SIL Open Font License 1.1, which allows shipping a font with
  software when its copyright notice and licence travel with it. So tracker18 carries each font's
  notice and licence beside the font. *(added — not in the input; verified (external):
  `https://github.com/google/fonts/blob/main/ofl/unbounded/OFL.txt`,
  `https://github.com/google/fonts/blob/main/ofl/manrope/OFL.txt` and
  `https://github.com/google/fonts/blob/main/ofl/jetbrainsmono/OFL.txt`, each file's licence name and
  its permission to bundle)*
- **Tested throughout.** As tracker17 is, tracker18 is built test-first and carries unit, integration
  and end-to-end tests. They are part of what the reader comes to read.

## UX Notes

- **tracker17's experience stays, and only its look and motion change.** Arrival through the written
  setup instructions, the empty first run, the empty-project and no-match states, the refusals that
  say why, the failure states and persistence are all as `products/tracker17/docs/PRD.md` § UX Notes
  states them at its version 9. So are its defaults: English only, a desktop browser, dates as
  calendar dates in the machine's local day, and every action usable from the keyboard.
  *(confirmed: `products/tracker18/docs/trail/prd/cycle-1.md` § 1.4, § 1.5 and § 1.9)*
- **Where people use it.** In a desktop browser on the machine it runs on. tracker18 supports the
  current release of Chrome, Firefox and Safari on a desktop computer. Safari runs only on a Mac, so
  Safari is supported where the machine is a Mac.
  *(the browser list is added — not in the input; confirmed: `products/tracker18/docs/trail/prd/cycle-2.md` § 2.6;
  Edge removed from it — confirmed: `products/tracker18/docs/trail/prd/cycle-4.md` § 4.1)*
- **What must stay effortless.** Moving a task to its next status, seeing which tasks are overdue,
  and narrowing a list to what matters now stay effortless, as tracker17 requires. The surface may
  make each of them more visible, and must never make one of them take longer.
- **The design source and the limits.** The tracker18 design system says how the product looks and
  moves. The instance's limits in `system/experience/visual_restrictions.md` and
  `system/experience/voice_restrictions.md` hold over it. Where the two disagree, the limit holds.
  The one known disagreement is motion with no pause control, which the pause control above settles.
  *(confirmed: `products/tracker18/docs/trail/prd/cycle-1.md` § 1.10)*
- **The design source and tracker17's rules.** Where the design system shows a move or a screen
  tracker17 does not have, tracker17's rules hold and tracker18 leaves it out. The design system's
  task card offers "Reopen" on a done or cancelled task, and its travel move names "Reopen" as the
  action after "Done". tracker17 makes `done` and `cancelled` final, and a final status offers no
  move, so tracker18 offers no "Reopen". The design system also suggests its ambient background for
  a sign-in screen. tracker17 has no sign-in, so tracker18 has none.
  *(confirmed: `products/tracker18/docs/trail/prd/cycle-1.md` § 1.4 and § 1.5; verified:
  `system/projects/tracker18/material/tracker18-design-system/components/TaskSlab/README.md`, its
  closed-slab line; `components/LaneMove/README.md`, its button-label line;
  `components/Aurora/README.md`, its opening; `products/tracker17/docs/PRD.md` § Core Features,
  "Status workflow", and § UX Notes, "The status workflow is visible")*
- **Under reduced motion, every function still works.** When the machine asks for reduced motion,
  nothing travels, enters, sways or bursts. State changes become a short fade, and the depth stays as
  a still scene. *(verified: `system/projects/tracker18/material/tracker18-design-system/README.md`
  § Motion, rule 1)*
- **Every state is also a word.** A status, an overdue task or a finished task is never shown by
  colour, depth or motion alone. The word stays on screen after every effect has ended
  (`system/experience/visual_restrictions.md`, `effect-not-sole-carrier`).
- **Motion never holds the operator back.** Every control works while anything moves, and a second
  action during a move works (`system/experience/visual_restrictions.md`, `effects-never-block`).
- **The screen holds up when enlarged.** The instance's accessibility floor, the Web Content
  Accessibility Guidelines (WCAG) 2.2 at Level AA, binds every screen (`system/experience/visual_restrictions.md`, `wcag-2-2-aa`). So the screens stay usable
  when the browser is zoomed in, though tracker18 makes no commitment to a phone layout.
- **The words stay plain.** The showcase is the design, not the wording (`kensaiapp.md` § What this is
  about).

## Scope (In)

- Everything under Core Features, used in a browser on the machine it runs on.
- Written setup instructions, as tracker17 has. They take a fresh copy to a running tracker, and say
  where the saved data is kept and how to set it aside.
- Unit, integration and end-to-end tests.

## Out of Scope

- **Any feature or rule tracker17 does not have.** Anything tracker17 leaves out, tracker18 leaves out
  too. *(confirmed: `products/tracker18/docs/trail/prd/cycle-1.md` § 1.5)* That includes:
  - hosting, and use over a network
  - login or accounts
  - real-time collaboration and notifications
  - export
  - a command-line interface
  - a package, an installer or a hosted demo
- **A redesign of the product itself.** What tracker17's product definition says stays as it is.
  Only the look and the motion change.
- **Loading fonts or anything else from the network.** The design system says to load its fonts from
  Google Fonts. tracker18 ships them instead, so it keeps tracker17's rule of no outside service.
  *(confirmed: `products/tracker18/docs/trail/prd/cycle-1.md` § 1.8)*
- **tracker17's visual choices.** The tracker18 design system carries none of them, and tracker18
  takes none.
- **A phone or touch layout.** As with tracker17, there is no commitment to one.
- **Edge.** tracker18 does not support Edge, and no automated check runs in it. The owner chose to drop
  Edge if it could not be set up for the automated checks without trouble on an Apple-silicon Mac,
  and it could not. *(confirmed: `products/tracker18/docs/trail/prd/cycle-4.md` § 4.1; verified:
  `products/tracker18/docs/adr/0008-drive-chrome-and-firefox-from-published-images-and-safari-on-the-mac-and-drop-edge.md`,
  its Decision, the Edge item)*
- **Automated checks in the released Safari.** No automated check runs in the released Safari. On a
  Mac, a check run in it stops whenever Safari's window loses focus, so it cannot run unattended. The
  checks run in headless WebKit instead (Success Metrics). Safari itself stays a supported browser.
  *(confirmed: `products/tracker18/docs/trail/prd/cycle-5.md` § 4.1)*

## Assumptions

- The reader is a developer who is comfortable getting a copy of a code repository and running a few
  commands on their own machine.
- Until there are outside readers, the owner's own reading, setup and judgement stand in for theirs.
  If an outside reader would judge "simple" or "shows the design" differently, the bars above would
  need revisiting.
- **tracker18 is public from its first commit.** It is built in this instance, which is public as it
  stands. *(added — not in the input; verified: `kensaiapp.md` § What this is about)*
- tracker17's rules are a sound base. tracker17 is finished, and its PRD is Settled.
  *(added — not in the input; verified: `products/tracker17/docs/PRD.md`, its Status line)*
- The design system is reference material, not a finished component library. Each of its components
  is a preview written to be copied. *(verified: `system/projects/tracker18/material/tracker18-design-system/README.md`
  § What is in it)*

## Dependencies / Integrations (Conceptual)

- **No outside service.** Nothing needs a login, a payment, an outside API or a network connection
  beyond the machine itself. *(confirmed: `products/tracker18/docs/trail/prd/cycle-1.md` § 1.8)*
- **tracker17** (`products/tracker17/`), the product tracker18 keeps. Its PRD defines every feature
  and rule. Its working code and tests are the preferred starting point.
  *(the starting-point line is added — not in the input; confirmed: `products/tracker18/docs/trail/prd/cycle-2.md` § 2.2)*
- **The tracker18 design system** (`system/projects/tracker18/material/tracker18-design-system/`),
  which sets the look and the motion.
- **Three fonts under the SIL Open Font License 1.1**, shipped with the product (Core Features).

## Data & Privacy

- tracker18 holds only the names the operator types in. These are the people on the assignee list,
  the operator's own name, and the comment authors. It also holds the work the operator enters.
  *(confirmed: `products/tracker18/docs/trail/prd/cycle-1.md` § 1.7)*
- It also keeps the operator's display choices: the theme and whether motion is paused. They say
  nothing about anyone. *(added — not in the input; confirmed: `products/tracker18/docs/trail/prd/cycle-2.md` § 2.3 and § 2.4)*
- **None of it leaves the machine.** Nothing is sent anywhere, and no account exists.
- **tracker18's saved data is its own.** It never reads or changes tracker17's saved data. Both can
  run on one machine at the same time, so a reader can compare them side by side. tracker18 opens at
  a browser address of its own, never tracker17's, so starting one never stops the other from
  starting. *(added — not in the input; confirmed: `products/tracker18/docs/trail/prd/cycle-2.md` § 2.5)*
- **Deletion:** the operator removes all of it by deleting the tracker's saved data. No obligation
  beyond the operator's own applies to it. The written setup instructions say where that data is kept.

## Risks

- **The showcase surface may make the product harder to read.** Depth, 3D and motion add code that
  tracker17 never needed. This would show up as a cold read that the owner does not judge simple.
  *(added — not in the input)*
- **The surface may change behaviour by accident.** Rebuilding every screen is where a rule can drift
  from tracker17's, such as an offered move the workflow does not allow. The Works bar is what catches
  it. *(added — not in the input)*
- **Some colour pairs fail the contrast floor.** Three accent colours fall below 4.5 to 1 when used
  as text on the slabs' edge colour. So does the lead accent as text on the page in the Day theme. No
  design-system component uses them that way, so a screen that does would break the limit.
  *(confirmed: `products/tracker18/docs/trail/prd/cycle-1.md` § 1.10)*
- **3D and zoom pull against each other.** A tilted stage and slabs at depth may hide or crowd content
  when the browser is zoomed in, or when a focused control sits behind another.
  *(added — not in the input)*
- **On a slower machine the effects may stutter.** That would undercut the "Shows the design" bar
  even where every feature works. *(added — not in the input)*
- **The only judge is the owner.** "Simple" and "shows the design" are measured by the owner's own
  judgement. Until an outside reader tries it, that judgement is untested against the person the
  product is for.

## Open Questions

None.
