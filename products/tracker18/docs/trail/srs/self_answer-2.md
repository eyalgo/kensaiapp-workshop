# Self-answer report — SRS.md

## Header

- **Companion:** products/tracker18/docs/SRS_open_issues.md
- **Document:** products/tracker18/docs/SRS.md
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-17
- **Sources re-read:**
  - W3C, Understanding WCAG 2.2 success criterion 2.2.2, Pause, Stop, Hide
    (`https://www.w3.org/WAI/WCAG22/Understanding/pause-stop-hide.html`): a way to pause, stop or hide
    is required for moving information that "(1) starts automatically, (2) lasts more than five
    seconds, and (3) is presented in parallel with other content", unless the movement is essential.
    § 2.1 rests on this.

## Items worked

### 2.1 — The pause and theme controls are on every page except the one shown when the saved data cannot be read

- **Bucket:** 2. Choices to confirm — the CTO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** The exception is right, and for the reasons the item gives. The display choices are kept
  in the saved data (DR-7). On this page the saved data cannot be read, and the tracker never writes
  to data it could not read (carried FR-8, AC-7). A broken display choice is itself one of the ways
  the data becomes unreadable (DR-8). So a pick made on this page has nowhere to be kept, and a saved
  pick cannot be trusted there. The pause control's absence holds at the source. Re-read today, WCAG
  2.2's criterion 2.2.2 asks for a pause only for motion that starts on its own, lasts more than five
  seconds and sits beside other content. The instance's `motion-can-pause` limit reaches only "every
  screen with motion that runs past five seconds" (`system/experience/visual_restrictions.md`). RN-7's
  reason for putting the control on every screen was that a screen without it would leave its motion
  unpaused. A page with no long motion has none to leave.

  The decision is the CTO's, not the CPO's or the owner's. The PRD never says "every screen" for
  either control. It says "A visible control pauses all of it" and "tracker18 offers both themes"
  (PRD § Core Features). "Every screen" is this SRS's own reading (RN-7), so narrowing it moves no
  PRD line. The PRD also keeps tracker17's failure states as they are (PRD § UX Notes, first item),
  and tracker17's version of this page replaces the whole tracker and offers nothing that acts on
  the data (tracker17's UXD UX-S9, UX-F11). The settled UXD already draws the page this way (UX-S9,
  UX-S11, UX-F11). The override would cost more on the SRS's own terms. Controls that save nothing
  break FR-52 and FR-59, which say a choice holds across page loads.

  **Additions.** The draft narrows the "every screen" wording. It does not reach three requirements
  that would still fail on this page, and it leaves the check's form open.

  - **FR-52, FR-59 and FR-63 take the same exception.** FR-63 says a page opens with the saved
    display choices already in effect. FR-59 says the pick holds across page loads, and FR-52 says
    the pause holds on every screen. None of these can hold on a page where the saved data cannot be
    read. Narrowing only the "every screen" phrases would leave all three promising something the
    page cannot do. So on this page the saved choices are not read or applied. The page follows the
    machine's light or dark setting and its reduced-motion setting. That holds even when a pick or a
    pause was saved before the data became unreadable, which is the stale case. Without it, a design
    that keeps a copy of the pick in the browser, to meet FR-63's no-flash rule, could show a pick
    the tracker itself cannot read. FR-49 is then met on this page because the page carries no
    motion of its kind.
  - **AC-7 is extended, and no new criterion is added.** AC-7 already sets up every kind of break,
    one automated test each, and already checks that the bytes are unchanged. Adding the display
    checks to each of those runs tests the exception on every way the page can be reached, the DR-8
    break included. A separate criterion would repeat that setup. In each run, a theme pick opposite
    to the machine's setting and a pause are saved before the break. The page then shows neither
    control, shows the theme the machine's setting gives, and has nothing still moving five seconds
    after it started. AC-7's covers line gains FR-48, FR-57, FR-59 and FR-63.
  - **RN-7 states the exception and its reason.** Its reason for "every screen" is the one this item
    narrows. A reader who meets FR-48's exception should find why in the note that explains FR-48.

  The other "every screen" requirements still reach this page. FR-45 still builds it on the design
  system, and FR-62 still draws it in the shipped fonts. NFR-15's limits still pass there, and its
  both-themes check reaches the page by changing the machine's setting. The UXD's own addition, that
  a drifting background on this page holds still, needs no separate SRS line. "No motion that runs
  past five seconds" already says it, and the extended AC-7 checks it.

  Failure paths. Empty: with no saved data at all, the tracker starts empty and this page is not
  shown (carried FR-8 and the first run), so the controls are there. Concurrent: every browser's page
  shows this page while the tracker runs on data it cannot read, so two browsers cannot disagree.
  Refused: an operator who had picked Night on a light machine sees Day here. That is the honest
  result when the pick cannot be read, and the real tracker, with its controls, comes back once the
  data is set aside and the tracker is started again (tracker17's UX-F11). Setting the data aside
  also resets the choices, as FR-44 already tells the operator. Not covered, and named: a loading
  indicator on this page that runs past five seconds. UX-I8 owns loading, NFR-1's one-second bar
  makes it unlikely, and the WCAG page treats a preloader that is the only content as needing no
  pause.

  I was not close to overriding. What would tip it is the owner wanting a picked theme kept on the
  error page, and that would need a way to read the pick without reading the data, which DR-6 rules
  out.

## Left for the owner

None this run.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

- **products/tracker18/docs/SRS.md** — `<CORE>/launchers/skill/launcher.sh product-srs tracker18`
