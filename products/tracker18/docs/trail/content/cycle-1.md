# CONTENT open issues — tracker18

> Companion to `CONTENT.md`. The Content Manager authored the verbal language non-interactively;
> this file holds the calls it made and wants your sign-off on — each with the reason behind it,
> and what moves underneath it if you override — plus the few things it genuinely could not
> settle.
> **Answer inline** — fill each **Answer** / **Confirm-or-override** slot — **commit this file**,
> then re-run `product-content`. It folds your answers into `CONTENT.md` and drops the resolved
> items. When nothing is left open, `product-content` **deletes this file**: no file = the verbal
> language is done.
>
> **Commit before re-running.** The run that finishes a round removes this file, and git refuses
> to remove a file with uncommitted edits in it — so an uncommitted answer stops that run before
> it can commit anything, and the round's work is left on the floor.
>
> Your answers are never thrown away. Each time the Content Manager folds them in, it first copies
> this file whole to `docs/trail/content/` — so what you decided, and why, stays readable and
> citable for good.
>
> **§ 3 comes from outside this run.** The verbal language is read by everyone who writes a string,
> and a seat downstream can find a pattern it has no rule for. It is recorded there, answered here,
> and folded by the same run.

---

## 1. Open issues

### 1.1 Does the pause control carry its pressed state, or does its name carry it?
- **Why it matters:** `CONTENT.md` § Message patterns, Display controls, writes the pause control's
  name to say what is in effect, as the UXD asks. `DESIGN.md` makes the same control a toggle that
  carries its pressed state. A control that does both announces its state twice. A name that changes
  with the state is also read by some screen readers as a new control each time. Both documents are
  Settled and each is right by its own seat, so this seat cannot choose between them.
- **What was searched:** UXD UX-A5 and UX-S11 ask that each display control say in words what is in
  effect now, and that its name contain its visible label. `DESIGN.md` § Components, the display
  controls, says the pause control "is a toggle (`aria-pressed`), and its name contains its visible
  word". Nothing in the PRD or the SRS decides between them. SRS FR-48 asks only that the control
  work from the keyboard and say in words whether motion is playing or paused.
- **What the document says now:** it follows the UXD. The label is "Motion playing" or "Motion paused",
  and the name adds what pressing does. If the pressed state stays, the label can no longer change,
  and `CONTENT.md` would write one fixed label and name for the control and move the state words
  elsewhere.
- **Answer:** name carries the state, drop the pressed state. The change is to `DESIGN.md`, so it is carried on that document's companion, `products/tracker18/docs/DESIGN_open_issues.md` § 2.1, and this document needs none. Reasoning: `products/tracker18/docs/trail/content/self_answer-1.md` § 1.1.

## 2. Choices to confirm

### 2.1 tracker17's verbal language is carried by pinned reference at version 22
- **Written into CONTENT.md:** the carry section and the table that says how each section of tracker17's
  CONTENT.md is taken. tracker17's rules govern as written, and this document states only what changes
  or is added. A later change to tracker17's CONTENT.md reaches tracker18 only when this document says
  so.
- **Grounds:** the PRD keeps tracker17's features, rules and experience, and the UXD carries tracker17's
  UXD the same way, at a pinned version, which you confirmed (UXD trail, cycle 1, § 2.1).
- **What moves if you override:** the document becomes a full copy of about six hundred lines of tracker17's
  rules. The Voice, Grammar, Terminology, Message patterns, Accessibility and Localization sections each
  gain tracker17's text, and the two copies can drift. Nothing in the new rules changes.
- **Confirm or override:** confirm. Reasoning: `products/tracker18/docs/trail/content/self_answer-1.md` § 2.1.

### 2.2 Partial and Recovered message patterns are omitted, as in tracker17
- **Reason written into `omitted:`** tracker18 adds no state in which part of an action worked and part
  did not, and nothing in it comes back by itself. The reasons are in the frontmatter, with their
  UXD sources.
- **Confirm or override:** confirm. Reasoning: `products/tracker18/docs/trail/content/self_answer-1.md` § 2.2.

### 2.3 The voice stays plain, not playful, and the one celebration is the word "Done."
- **Written into CONTENT.md:** § Voice rejects the design system's "a little playful", and adds three
  behaviours: the celebration of a finished task is the one word "Done." and nothing else, a display
  control says what it is set to and nothing about how the page looks, and strings name the task, the
  status and the count and never the slab, the lane or the tower. § Grammar and mechanics makes "Done."
  the one string that is a status word and a full stop, an exception to the rule that a status word is
  written as defined. § Terminology and the banned table carry the words these rules keep out.
- **Grounds:** the PRD says the words stay plain and the showcase is the design (PRD § UX Notes). The
  UXD (UX-F4, UX-A4) and `DESIGN.md` both name the string "Done." and the design system's voice names it.
  The design system's "a little playful" is the part that conflicts with the PRD.
- **What moves if you override:** if you want the bare status word `done` instead of "Done.", the
  exception in § Grammar and mechanics goes, and the UXD (UX-F4, UX-S6, UX-A4) and `DESIGN.md` need
  their "Done." lines changed by their own seats. If you want a playful register, the conversational-
  or-casual ruling, the first Voice row and the banned praise words all move, and so does every
  string already written to them.
- **Confirm or override:** confirm, with one addition. "Done." is shown when the page has saved the move to `done`, and never on a task that was already `done` when the page opened. That task shows its status word and nothing else. Reasoning: `products/tracker18/docs/trail/content/self_answer-1.md` § 2.3.

### 2.4 "Board" replaces "task list" for the page's tasks
- **Today the product says:** tracker17 says "the task list", "this list" and "on the task list" for the
  page's tasks, in its refusals, its completion lines and the position added to a control's name.
  tracker18's UXD says "board".
- **This document says:** "board", as in "number 2 on the board" and "has left this board". "List" is
  rejected because the page shows four lanes and not one list. tracker17's rejection of "board" as a
  name for a project stands.
- **What it costs:** tracker18's strings differ from tracker17's wherever they name the page's tasks, so a
  reader comparing the two sees different words. No string of tracker18 exists yet to change.
- **Confirm or override:** confirm. Reasoning: `products/tracker18/docs/trail/content/self_answer-1.md` § 2.4.

### 2.5 The move buttons read the status they move to, and "Start" is rejected
- **Written into CONTENT.md:** § Terminology, the move row: a move button's label is the status word, as
  tracker17's rule allows, and "Start", "Finish", "Complete", "Close" and "Reopen" are not labels. This
  settles the UXD's open question on the move buttons.
- **Grounds:** the PRD fixes the four status words as values. "Start" is the design system's sample word
  for the same move, so the page would carry two names for `in-progress`. The design system's voice also
  asks for plain words.
- **What moves if you override:** the move row, the banned row for control labels, the position ending's
  example, and the carried Completed examples that name a status.
- **Confirm or override:** confirm. Reasoning: `products/tracker18/docs/trail/content/self_answer-1.md` § 2.5.

### 2.6 The words of the two display controls
- **Written into CONTENT.md:** § Message patterns, Display controls. The pause control reads "Motion
  playing" or "Motion paused", and its name adds "press to pause" or "press to turn motion back on".
  While the machine asks for reduced motion and the saved setting is playing, it reads "Motion reduced by
  your machine", because nothing is playing then and "playing" would be false. The theme buttons read
  "Night" and "Day" and are named "Show Night" and "Show Day". The caption is one of four whole
  sentences: "The page shows Night, following your machine's setting." and its three siblings. A display
  choice produces no completion line, and one that fails to save says "The tracker couldn't pause
  motion, and nothing was changed. Try again." in four forms.
- **Grounds:** the UXD (UX-F12, UX-F13, UX-S11) asks each control to say in words what is in effect. It
  names the reduced-motion state of the pause control and leaves its words open. The rule on control
  names asks that a name say what a control does and contain its visible label.
- **What moves if you override:** the display controls' strings, their traceability rows, and the
  localization rule that each is a whole string. Changing "Motion reduced by your machine" to "Motion
  playing" would make the pause control say something untrue on a machine that asks for reduced motion.
- **Confirm or override:** confirm, with three additions. (1) Where the machine asks for reduced motion and the saved setting is paused, the label stays "Motion paused" and the name reads "Motion paused, press to turn motion back on". After that press the label reads "Motion reduced by your machine". (2) The theme caption is also the theme group's accessible description, so a reader who lands on "Show Night" or "Show Day" hears what is in effect before pressing. How that is built is `DESIGN.md`'s and the SDD's. (3) No display string says "all motion", "every effect" or "everything", because a move that ends within five seconds still plays while motion is paused. Reasoning: `products/tracker18/docs/trail/content/self_answer-1.md` § 2.6.

### 2.7 The three words an empty lane says
- **Written into CONTENT.md:** § Message patterns, Empty. "No task is in done." where no filter is set,
  "No task in done matches this filter." where a filter that doesn't name the status is set, and "The
  status filter hides cancelled. Press Clear to show its tasks." where the status filter hides it.
- **Grounds:** UXD UX-F5 asks an empty lane to say in words that it has none, or that the status filter
  hides it, and gives "no task is in done" as the example. With a filter set, the tracker holds only the
  tasks that match, so it can't say the project has none.
- **What moves if you override:** the Empty examples, the traceability row for UX-F5, and RN-9.
- **Confirm or override:** confirm, with one addition. The second form is said wherever a filter is set and the status filter does not hide the lane. That includes a status filter that names the lane's own status. Reasoning: `products/tracker18/docs/trail/content/self_answer-1.md` § 2.7.

## 3. Raised from downstream — an item from a seat that did not write the verbal language

None.
