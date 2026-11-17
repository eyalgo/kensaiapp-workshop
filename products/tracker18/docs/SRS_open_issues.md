# SRS open issues — tracker18

> Companion to `SRS.md`. The CTO authored the SRS non-interactively; this file holds
> what it could not settle from the inputs (the PRD and any context/constraints).
> **Answer inline** — fill each **Answer** / **Confirm-or-override** slot — **commit this
> file**, then re-run `product-srs`. It folds your answers into the SRS and drops the
> resolved items. When nothing is left open, `product-srs` **deletes this file**: no file =
> the SRS is done.
>
> Your answers are never thrown away. Each time the CTO folds them in, it first copies this
> file whole to `docs/trail/srs/` — so what you decided, and why, stays readable and citable
> for good.
>
> **§§ 1–2 are the CTO's own questions; § 3 is somebody else's.** A seat reading the SRS long after
> it settled can find a gap the authoring run had no way to see, and § 3 is where it says so.

---

## 1. Open issues — technical questions with no answer yet

None. The PRD is Settled at version 3 and answers every product question this SRS needs. What it
leaves open is drafted below as choices.

## 2. Choices to confirm — the CTO drafted a best-effort answer; confirm or override

### 2.1 tracker18 carries tracker17's SRS at version 8 by reference, under the same IDs
- **Drafted into the SRS:** § 3.1 says tracker18 meets tracker17's SRS requirements as
  `products/tracker17/docs/SRS.md` states them at version 8, reading "tracker17" as "tracker18". The
  SRS restates only what tracker18 changes: NFR-6, NFR-9, NFR-11, NFR-13, C-5 and six acceptance
  criteria. New requirements start at FR-42, NFR-15, DR-7, C-9 and AC-22. tracker17's FR-41 and AC-21
  are not carried, because they serve tracker17's own purpose (RN-2).
- **Rationale:** The PRD keeps tracker17's features and rules exactly, and points at tracker17's PRD
  instead of copying it (PRD § Core Features). tracker17's SRS already turns those rules into tested
  requirements. It also holds calls the PRD never made, which tracker17's owner rounds settled: the
  200-character limit, the sort orders, the 1-second bar and the reversed-range refusal. PRD § Goals
  says every rule "behaves as tracker17 defines it", so carrying those calls follows. Pointing keeps
  one statement of each rule. Keeping the IDs lets a reader compare the two documents line by line,
  which is the comparison PRD § Why This is about.
- **If overridden:** Either of two routes. (a) Restate every carried requirement in tracker18's SRS:
  § 3.1's table becomes about 40 written-out requirements, and nothing else moves. (b) Carry only
  what tracker17's PRD states, not tracker17's SRS-level calls: the length limit (FR-40), the sort
  orders (FR-36), the reversed-range refusal (FR-34), the performance bar (NFR-1) and the others
  tracker17's RN-20 lists become new choices for this file.
- **Confirm or override:** confirm, with one addition. § 3.1's cross-reference rule holds for
  requirement, data, constraint and acceptance IDs and for section numbers, and only for them. A
  review note or a trail path inside a carried requirement's markers, such as "why, RN-24" or
  `trail/srs/cycle-2.md` § 2.1, names tracker17's own, under `products/tracker17/docs/`. Read as
  tracker18's, "why, RN-19" would land on this SRS's note about the theme, and `trail/srs/cycle-1.md`
  on this SRS's own first trail cycle. Reasoning: `products/tracker18/docs/trail/srs/self_answer-1.md`
  § 2.1.

### 2.2 The display choices are kept in the tracker's saved data, the same in every browser
- **Drafted into the SRS:** DR-7 keeps the theme pick and the pause in the tracker's saved data. They
  belong to the tracker, not to a browser, so Chrome and Firefox on the same machine show the same
  choices. Setting the saved data aside resets them (FR-44). A saved value outside the allowed ones
  makes the saved data unreadable, like any other broken rule (DR-8).
- **Rationale:** PRD § Data & Privacy lists the display choices among what tracker18 holds. It then
  says the operator "removes all of it by deleting the tracker's saved data". Choices kept inside each
  browser would survive that deletion. The PRD also says the pause holds "after the tracker is stopped
  and started again", which saved data meets. The alternative is that each browser keeps its own
  choices. That is simpler to build, and it is what the self-answer on the PRD assumed
  (`products/tracker18/docs/trail/prd/self_answer-1.md` § 2.5, "a browser keeps saved settings per
  address").
- **If overridden:** DR-7 says the choices are kept by each browser, and DR-8, FR-44's reset line and
  NFR-6's DR-7 mention go. AC-7 drops its DR-8 tests, AC-17 drops DR-7, and AC-31's last sentence
  changes to clearing the browser's site data. PRD § Data & Privacy's deletion line would then not
  cover the display choices, so the CPO would need to say so in the PRD.
- **Confirm or override:** confirm, with one addition. A page opens with the saved choices already in
  effect, so a paused tracker plays no motion, and no other theme shows, before the saved choice
  applies. A choice changed in one browser reaches a page already open in another browser only when
  that page is loaded again, as carried NFR-3 says of all saved data, and the choice saved last is the
  one kept. Reasoning: `products/tracker18/docs/trail/srs/self_answer-1.md` § 2.2.

### 2.3 With no light or dark preference the tracker shows Night, and a pick has no way back
- **Drafted into the SRS:** FR-58 shows Night when the machine states no light or dark preference.
  FR-59 offers Night and Day and nothing else. Once the operator picks, the only way back to
  following the machine is to set the saved data aside.
- **Rationale:** The PRD names only light and dark. A browser can also report no preference, and the
  design system names Night as its first theme, "the one tracker18 was drawn in" (its `README.md`
  § Colour). On going back, the PRD says the pick "holds", and it names no third option. A "follow the
  machine" option would be a new control the PRD does not ask for.
- **If overridden:** For the first part, FR-58 names Day for no preference, and AC-31 tests it. For
  the second, FR-59 offers a third option, "follow the machine", and DR-7's theme pick may return to
  none. AC-31 then adds a test that the third option brings back the following.
- **Confirm or override:** override: the first part only. FR-58 drops its no-preference case, because
  a browser no longer reports one. The standard has two values, light and dark, and a browser
  reports light when the machine states no preference. So a machine with no setting shows Day, and
  RN-5 drops the claim that a browser can report no preference. The second part is confirmed: once
  the operator picks, the pick holds, and only setting the saved data aside goes back to following
  the machine. Reasoning: `products/tracker18/docs/trail/srs/self_answer-1.md` § 2.3.

### 2.4 "Every screen shows the three type families" means no text falls back, not all three on each screen
- **Drafted into the SRS:** FR-62 requires that on every screen, all text is drawn in one of the
  three shipped families, loaded from the shipped files, with no fallback. A screen need not use all
  three. AC-23 checks this in the network-off run.
- **Rationale:** The check exists to prove the fonts ship: "a missing font falls back to another one,
  and no Works check fails" (`products/tracker18/docs/trail/prd/cycle-2.md` § 2.7). Checking that no
  text falls back proves that. Read strictly, the PRD's words would require all three families on
  every screen. A failure-state page with no counts or dates would then need data text added only to
  pass the check, which is a design call the PRD did not mean to make.
- **If overridden:** FR-62 requires each screen to show text in all three families, and AC-23 checks
  each family's presence per screen. The UXD then has to place display, body and data text on every
  screen, failure pages included.
- **Confirm or override:** confirm, with one addition. "No text falls back" covers every character
  the three shipped families contain. A character the operator types that none of them carries, such
  as an emoji or a letter of a script they do not cover, may be drawn in one of the machine's own
  fonts. So may text the browser draws outside the page, such as its own date picker. AC-23 checks
  the tracker's own text, and test data written in characters the families carry. Reasoning:
  `products/tracker18/docs/trail/srs/self_answer-1.md` § 2.4.

### 2.5 A limit check no machine can decide is the owner's inspection, in any one browser
- **Drafted into the SRS:** AC-32 automates every limit check a machine can decide, and runs it in
  each of the four browsers. A check no machine can decide is made by the owner's inspection, in any
  one browser, in both themes and with reduced motion off and on. Parts of a WCAG 2.2 audit are of
  that kind, such as whether a label describes its control.
- **Rationale:** PRD § Success Metrics sets two cases. An automated check passes in each of the four
  browsers, and an owner's pass/fail call may be made in any one. A limit check made by hand is neither
  case. Treating it as an owner's call keeps the bar to one manual pass per screen, theme and motion
  setting. Making it in all four browsers would mean sixteen manual passes per screen.
- **If overridden:** AC-32 requires the inspected checks in each of the four browsers. § 8's second
  rule then names this exception. Nothing else moves.
- **Confirm or override:** confirm, with one addition. A check no machine can decide is made in any
  one browser only when its result cannot differ between browsers, such as whether a label describes
  its control. A check whose result depends on how the browser draws the page is made in each of the
  four. Examples are whether zoomed content is hidden or crowded, whether focus stays visible and
  unhidden beside a tilted or deep element, and whether text over glass or glow keeps its contrast.
  AC-32 and § 8's second rule name the split. Reasoning:
  `products/tracker18/docs/trail/srs/self_answer-1.md` § 2.5.

### 2.6 The end-to-end tests drive the released browsers, not engine builds
- **Drafted into the SRS:** NFR-11 has the end-to-end layer drive Chrome, Edge, Firefox and Safari
  themselves, at the release current on the day the suite runs. On a machine that is not a Mac, the
  Safari leg does not run.
- **Rationale:** The PRD says each check passes "at the release of each that is current on the day
  the bar is checked". tracker17's tests drive a Chromium build fetched for testing
  (`products/tracker17/README.md` § Running the tests). The common test tools drive their own builds
  of Firefox and of Safari's engine, and those are not the browsers' releases. A check passing there
  does not show the check passing in Safari. The cost is a harder test setup, which the SDD settles.
- **If overridden:** NFR-11 accepts an engine build for one or more of the four, named in the
  override. FR-44 and the Open Questions entry on driving the browsers change to match. NFR-13's
  support promise stays, but no automated check then proves it for that browser.
- **Confirm or override:** confirm, with one addition. The end-to-end run names the release of each
  browser it drove. Whoever reads the result can then see that the check ran at the current release,
  and not at an older one left on the machine. Reasoning:
  `products/tracker18/docs/trail/srs/self_answer-1.md` § 2.6.

### 2.7 A browser that cannot draw a motion may show that change as reduced motion would
- **Drafted into the SRS:** NFR-16 requires every function and every automated check to pass in each
  browser. Where a browser cannot draw a motion the surface uses, that browser may show the change of
  state as reduced motion would (FR-54).
- **Rationale:** The PRD splits its four-browser promise in two. Every check passes in each browser,
  and the owner's design judgement may be made in any one. So a motion one browser lacks breaks no
  bar, as long as functions and checks hold. The design system's own advice for the travel move uses
  one browser feature, cross-document view transitions (`components/LaneMove/README.md`). Whether all
  four browsers support it today is not known. The SDD's check of each browser's current release
  would find out.
- **If overridden:** NFR-16 requires every motion in every browser. The SDD then has to choose
  techniques all four browsers support, and AC-33's design judgement is made in each browser instead
  of any one, which also touches the PRD's rule for owner calls.
- **Confirm or override:** confirm. Reasoning: `products/tracker18/docs/trail/srs/self_answer-1.md`
  § 2.7.

### 2.8 No smoothness bar, such as a frame rate
- **Drafted into the SRS:** No requirement sets a frame rate or other smoothness number. Stutter
  shows up in the owner's Shows the design call (AC-33), as PRD § Risks says it would.
- **Rationale:** The PRD's risk says effects that stutter on a slower machine "would undercut the
  'Shows the design' bar". That bar is the owner's own pass/fail call. A number here would be the
  CTO's taste on the owner's judgement, and no PRD fact derives one.
- **If overridden:** Add an NFR in § 4.1 with the owner's number, for example a frame rate held
  during a task's travel with 1,000 tasks loaded, and an acceptance criterion with a timed run on the
  owner's machine.
- **Confirm or override:** confirm. Reasoning: `products/tracker18/docs/trail/srs/self_answer-1.md`
  § 2.8.

### 2.9 "Never take longer" means no more inputs than tracker17, and a result readable while motion runs
- **Drafted into the SRS:** FR-56 covers the three effortless actions: moving a task to its next
  status, seeing which tasks are overdue, and narrowing a list. Each takes no more operator inputs in
  tracker18 than in tracker17. Its result can be read within NFR-1's 1-second bar, whether or not a
  motion it started is still running. AC-30 checks it with an owner run-through.
- **Rationale:** PRD § UX Notes says the surface "must never make one of them take longer". "Longer"
  can mean more steps or more time. An extra click is the first, and waiting for a task to finish
  travelling before reading its new status is the second. tracker17 is the base the PRD keeps, so it
  is the measure.
- **If overridden:** Keep only one of the two parts, or name another measure. FR-56 and AC-30 change
  to match, and RN-15 records the owner's reading.
- **Confirm or override:** confirm, with one addition. The inputs are counted from the page open,
  once by pointer and once by keyboard alone, and tracker18 takes no more than tracker17 on either
  path. So a control tracker18 adds, such as the pause control or the theme control, adds no input
  to either path for any of the three actions. Reasoning:
  `products/tracker18/docs/trail/srs/self_answer-1.md` § 2.9.

## 3. Raised from downstream — an item from a seat that did not write the SRS

None.
