# Self-answer report — PRD.md

## Header

- **Companion:** products/tracker18/docs/PRD_open_issues.md
- **Document:** products/tracker18/docs/PRD.md
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-17
- **Sources re-read:** None. The one answer this run gave rests on the design system and on
  tracker17's PRD, both inside this repository, and both were read at the files themselves.

## Items worked

### 2.1 — The breathing border is on overdue tasks, not critical ones

- **Bucket:** 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** The draft is right, and its case is stronger than it says. It quotes one written rule,
  the task card's: "An overdue slab takes an `alarm` border that breathes on `dur-loop`"
  (`system/projects/tracker18/material/tracker18-design-system/components/TaskSlab/README.md`). The
  design system says the same thing in two more places. Its README § Motion, rule 4, reads "The
  overdue pulse is the standing one", and its colour table gives `alarm` the meaning "overdue"
  (`system/projects/tracker18/material/tracker18-design-system/README.md`, lines 104 and 31). Only
  the preview's code disagrees: it hangs the animation on the `.crit` class, and its one card is both
  critical and overdue (`components/TaskSlab/preview.html`, line 22). Three written statements outweigh
  one line of sample code. The draft's other two reasons also hold. The card already shows priority
  as thickness and as a word, and tracker18's UX Notes keep "seeing which tasks are overdue"
  effortless.

  **Whose call it is.** I decided it in the owner's seat and did not leave it for them, for this
  reason. The setup answer that said "critical" (`products/tracker18/docs/trail/prd/cycle-1.md`
  § 1.10) is marked as the session's suggestion, which the owner accepted. Its subject was the one
  conflict between the design system and the instance's limits: motion with no pause control. "The
  pulse on critical tasks (TaskSlab)" was that answer's description of what the task card does, and
  the task card's own file says otherwise. Correcting that description does not move the decision
  the answer made. A control that pauses motion stays, and it covers the loop whichever tasks carry
  it. The draft offered the owner the option to keep "critical". I found nothing on file saying the
  owner wants critical tasks to pulse as a design choice of their own. Having both loops would also
  break the design system's rule of one foreground loop per view, and changing that rule is a design
  call, not a PRD one (`<CORE>/doctrine/governance/where_taste_appears.md`). What would have tipped me to
  *left for the owner*: any statement from the owner, anywhere, that critical work should pulse.

  **The addition.** The draft does not say what "overdue" means, or what the border does when it is
  not breathing. "Overdue" is tracker17's rule, which tracker18 keeps: the due date is before today
  and the task is neither `done` nor `cancelled`. A task due today is not overdue
  (`products/tracker17/docs/PRD.md` § Core Features, "Due dates"). So:
  - The border starts on the day a task becomes overdue. The PRD already counts days in the
    machine's local time.
  - The border stops when the task is finished or cancelled, even if its due date has passed.
  - A task with no due date never carries the border.
  - While motion is paused, or when the machine asks for reduced motion, the border holds still in
    the `alarm` colour. The word "Overdue" and its dot stay on the card. The design system drops the
    breathing under reduced motion (TaskSlab README, last line). The PRD already says a state is
    never shown by motion alone (§ UX Notes, "Every state is also a word").

  **For the design run, not this document.** The preview also colours the critical priority word in
  `alarm`, the overdue colour (`preview.html`, line 22, `.crit .prio`). A critical task that is not
  overdue would then show the overdue colour. That is a visual call for the design run, and tracker18
  has no design document yet, so I raised nothing on it. I record it here so the design run can find it.

## Left for the owner

None this run.

## Skipped

None this run.

The item's slot was empty, with no angle-bracket stub. This companion writes its open slots that way
in every round (`products/tracker18/docs/trail/prd/cycle-2.md` § 2.9), so I treated the empty slot as
still open.

## Companions opened

None this run.

## Launchers owed

- **products/tracker18/docs/PRD.md** — `<CORE>/launchers/skill/launcher.sh product-prd tracker18`
