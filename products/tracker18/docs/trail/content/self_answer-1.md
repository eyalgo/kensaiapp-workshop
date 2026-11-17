# Self-answer report — CONTENT.md

## Header

- **Companion:** products/tracker18/docs/CONTENT_open_issues.md
- **Document:** products/tracker18/docs/CONTENT.md
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-17
- **Sources re-read:**
  - W3C, WAI-ARIA Authoring Practices, button pattern
    (`https://www.w3.org/WAI/ARIA/apg/patterns/button/`): a toggle button is marked with
    `aria-pressed`, and the page calls it "critical the label on a toggle does not change when its
    state changes". Where the label changes instead, "the aria-pressed attribute would not be
    needed". The page does not say that some screen readers announce a changing name as a new
    control, which is what item 1.1 asserts. § 1.1 does not rest on that claim.

## Items worked

### 1.1 — Does the pause control carry its pressed state, or does its name carry it?

- **Bucket:** 1. Open issues
- **Verdict:** raised upstream
- **Why:** The name carries the state and the pressed state goes, and the change lands in
  `DESIGN.md`, so the answer is written on that document's companion
  (`products/tracker18/docs/DESIGN_open_issues.md` § 2.1, landed in `0e349bb`). `CONTENT.md` already
  follows the UXD and needs no change.

  Both documents are Settled, and the item says each is right by its own seat. That does not hold
  once the evidence is laid side by side. SRS FR-48 asks the control to say in words whether motion
  is playing or paused. UXD UX-F12 and UX-S11 ask the same, and UXD UX-A5 asks each display control
  to have a name that contains its visible label and says what is in effect now. `DESIGN.md` already
  draws the control with "the word for playing" and "the word for paused", so its visible word
  changes with the state. The only part of `DESIGN.md` that disagrees is "It is a toggle
  (`aria-pressed`)". The WAI-ARIA Authoring Practices say a toggle's label must not change, and that a
  control whose label changes does not need `aria-pressed`. A control that does both states the state
  twice. The alternative, a fixed label with the words moved to separate text, would change three
  upstream documents to save one line of a downstream one.

  I did not rest on the item's claim that some screen readers read a changing name as a new control.
  I found no source for it, and the Authoring Practices page alone decides this.

  This is another seat's item and not the owner's. The edit lands in `DESIGN.md`, and the answer
  commits no person, money or outside party. I could name no ground I cannot see. I was not close to
  overriding. Item 2.6 was decided with this answer, and its pause-control words stand because of it.

### 2.1 — tracker17's verbal language is carried by pinned reference at version 22

- **Bucket:** 2. Choices to confirm
- **Verdict:** confirmed
- **Why:** The draft holds, for the reason it gives. PRD § UX Notes keeps tracker17's features, rules and
  experience and changes only the look and the motion. tracker17's `CONTENT.md` is 615 lines (counted
  2026-11-17). A copy would be a second home for each of those rules, free to drift. The PRD, the SRS and
  the UXD each carry tracker17's matching document the same way, so a reader can lay each of tracker18's
  documents beside its tracker17 counterpart.

  The pin names a version that is not moving. tracker17's `CONTENT.md` is Settled at version 22, no
  companion sits beside it, and tracker17's project card records its finish line as reached and signed
  off on 2026-11-16. The document already says what a later version does: it "reaches tracker18 only when
  this document says so". So the gap the UXD run found in its own pin is not present here.

  Two things to know. First, the item says "which you confirmed (UXD trail, cycle 1, § 2.1)". That
  confirmation was a `companion-self-answer` run in the owner's seat
  (`products/tracker18/docs/trail/uxd/self_answer-1.md` § 2.1), not an in-person one, so no person has
  yet seen this carry decision. Second, a reader who finds tracker17's `CONTENT.md` above version 22 can
  recover version 22 only from git history. That is acceptable for a finished product, and it is the
  named uncovered case. I was not close to overriding.

### 2.2 — Partial and Recovered message patterns are omitted, as in tracker17

- **Bucket:** 2. Choices to confirm
- **Verdict:** confirmed
- **Why:** The reasons in the frontmatter hold when read against the UXD. A refused or failed action changes
  nothing (carried UX-I3 and UX-I5, and UX-F12 says a result is shown only once it is saved). A task's
  travel "is drawn between two saved states, so no extra state is kept for it" (UX-F4). Pages do not update
  themselves, except that the theme and the reduced-motion setting follow the machine (UX-I9).

  The failure paths hold. A second tab with an older setting says what that page shows, so no half state
  exists, and the SRS has another browser's open page see a change on its next load (FR-63, FR-64, as the
  SRS version line states them). A second press during a move acts on the saved status (UX-F4). One case
  looks like a recovery and is not: when the machine's reduced-motion setting is turned off, the pause
  control's label changes from "Motion reduced by your machine" to "Motion playing" by itself. That is a
  change the machine made, and the frontmatter already says the page follows it. I was not close to
  overriding.

### 2.3 — The voice stays plain, not playful, and the one celebration is the word "Done."

- **Bucket:** 2. Choices to confirm
- **Verdict:** confirmed with addition
- **Why:** The draft holds. PRD § UX Notes says "The words stay plain", and the design system's own voice line
  is "Short, active, a little playful" (design system `README.md`, § Voice). The UXD records the same
  conflict as an open question and says the PRD governs. The string "Done." is named in three places:
  UXD UX-F4, `DESIGN.md` (the slab's done word) and that same Voice line, which says to celebrate
  "with one word, not a sentence". It is a statement of what happened, so it keeps the plain-words limit.
  The reason the draft gives for one voice across `done` and `cancelled` is also sound, because one
  register words a final move and a confirmed one. I checked whether the register is a taste the owner
  reserved. The owner's settled call is the PRD's, so it is not reserved.

  **The addition is where "Done." is shown, and the draft leaves it open.** The draft says it "appears only
  on a task that moved to `done`". A writer could read that to include a task already `done` when the page
  loads. UXD UX-F4 and `DESIGN.md` tie the word to the move: the slab pops and "Done." appears on it, and the
  burst plays only for a move to `done`. So the string is shown when the page has saved the move, and a task
  loaded as `done` shows only its status word. A refused or failed move saves nothing and shows none.
  Under reduced motion "Done." still appears, as UX-F4 says, and the status word and the confirmation line
  stay. I was not close to overriding. The bare word `done` would keep one spelling and change the UXD and
  `DESIGN.md`.

### 2.4 — "Board" replaces "task list" for the page's tasks

- **Bucket:** 2. Choices to confirm
- **Verdict:** confirmed
- **Why:** The draft holds. The UXD calls the page's tasks "the board" (UX-S4), and the page shows four
  status lanes, so "list" would describe a page the reader does not see. tracker17's rejection of "board"
  for a project stands, and the new Terminology row says so, so the word never means two things on one page.
  The PRD says "a task list" once, in a use case (Key Use Cases, item 4). That describes what the operator
  does and sets no string, so it does not conflict.

  The failure paths hold. A project with no tasks and a board no task matches replace the board and say
  "no tasks" and "no tasks match this filter", which carry no "board". The All tasks page shows tasks of every
  project, and "board" is still true of it. The cost is that tracker18's strings differ from tracker17's
  where they name the page's tasks, and no tracker18 string exists yet to change. I was not close to
  overriding.

### 2.5 — The move buttons read the status they move to, and "Start" is rejected

- **Bucket:** 2. Choices to confirm
- **Verdict:** confirmed
- **Why:** The draft holds. UXD UX-I1 has each move button name the status it moves to, and the UXD hands the
  words to this document "with the PRD governing". The design system's lane-move component says the label
  changes to "Start, Done, Reopen". "Reopen" is already out (PRD § UX Notes). "Start" would be a second name
  for `in-progress` on a page that shows `in-progress`, and the PRD fixes the four status words as values.

  The failure paths hold. A button's accessible name contains its label as one unbroken string, as the
  carried rule asks. The move to `cancelled` reads `cancelled`, and its first press opens the carried in-place
  confirmation, so the label needs no warning word. A press on a stale slab meets the carried refusal. A second
  press during a move acts on the saved status, so the label always names the move from the current one. The
  button reads `done` and the result reads "Done.". They are a control and a result, and § 2.3 states the
  difference. I was not close to overriding.

### 2.6 — The words of the two display controls

- **Bucket:** 2. Choices to confirm
- **Verdict:** confirmed with addition
- **Why:** The draft holds for the reason it gives. UXD UX-F12, UX-F13 and UX-S11 ask each control to say in words
  what is in effect, and UX-A5 asks each name to contain its visible label. "Motion playing, press to pause"
  and "Show Night" both meet that. "Motion reduced by your machine" is true where "playing" would not be.
  This answer and § 1.1 were decided together: the pause control's name carries its state, which is what
  § 1.1 settled.

  **Three additions, each a case the draft leaves open.**

  1. *Reduced motion with the saved setting paused.* The doc says the label reads "Motion paused", true
     either way, but not what pressing does. Pressing sets the control's own setting back to playing, and
     the label then reads "Motion reduced by your machine". "Press to turn motion back on" is true of the
     setting and does not promise motion the machine will not allow, because the next label says why nothing
     plays.
  2. *The theme control's state.* UXD UX-A5 asks each display control's name to say what is in effect now.
     "Show Night" names an action, and the state is in the caption. A reader who lands on a button by
     keyboard hears only the action. So the caption is also the group's accessible description, and the
     reader hears the state first. How that is built is `DESIGN.md`'s and the SDD's.
  3. *A word the page cannot keep.* "Motion paused" is true of motion that runs past five seconds. A move
     that ends within five seconds still plays while paused (PRD § Core Features, SRS FR-50). So no display
     string says "all motion", "every effect" or "everything".

  I was close to overriding the label itself, because a slab still flies after a press while the control says
  "Motion paused". What tipped it: the PRD, the SRS and the UXD all name the control as the one that pauses
  motion, the owner confirmed the PRD's wording, the move is one the reader's own press started, and the
  confirmation line sits beside it in words. If readers take it for a fault, the fix is a wording change here
  and in the Terminology row for "motion".

### 2.7 — The three words an empty lane says

- **Bucket:** 2. Choices to confirm
- **Verdict:** confirmed with addition
- **Why:** The draft holds. UXD UX-F5 asks an empty lane to say in words that it has no tasks, or that the status
  filter hides it, and gives "no task is in `done`" as its example. "No task is in done." is said only where
  no filter is set, because with a filter the tracker holds only the tasks that match, which is the
  distinction tracker17 already draws between no tasks and no match. The third form names Clear, which UX-F5
  and UX-S4 keep in view.

  **The addition is a case with no string.** Form 2 as worded is "where a filter that doesn't name the status
  is set". Form 1 needs no filter, and form 3 needs the status filter to hide the lane. Take a status filter
  set to `done` and nothing else, with no task in `done`. The filter names the status and does not hide it,
  so no form fits. The fix is to say form 2 wherever any filter is set and the status filter does not hide the
  lane, including a status filter that names the lane's own status. "No task in done matches this filter." is
  true there.

  One more path holds as written. "Press Clear to show its tasks" does not promise tasks. If the project has
  none in `cancelled`, Clear shows the lane saying "No task is in cancelled.", so no sentence is false. I was
  not close to overriding.

## Left for the owner

None this run.

## Skipped

None this run.

## Companions opened

- **products/tracker18/docs/DESIGN_open_issues.md** — **opened** — companion to `DESIGN.md`, landed in
  commit `0e349bb`

## Launchers owed

- **products/tracker18/docs/CONTENT.md** — `<CORE>/launchers/skill/launcher.sh product-content tracker18`
- **products/tracker18/docs/DESIGN.md** — `<CORE>/launchers/companion-self-answer/launcher.sh tracker18 DESIGN`
