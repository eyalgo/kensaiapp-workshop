# PRD open issues — tracker18

> Companion to `PRD.md`. The CPO authored the PRD non-interactively; this file holds
> what it could not settle from the inputs. **Answer inline** — fill each **Answer** /
> **Confirm-or-override** slot — **commit this file**, then re-run `product-prd`. It folds
> your answers into the PRD and drops the resolved items. When nothing is left unresolved,
> `product-prd` clears this file: no file = the PRD is done.
>
> **Commit before re-running.** The run that finishes a round removes this file, and git
> refuses to remove a file with uncommitted edits in it — so an uncommitted answer stops
> that run before it can commit anything, and the round's work is left on the floor.
>
> Your answers are never thrown away. Each time the CPO folds them in, it first copies
> this file whole to `docs/trail/prd/` — so what you decided, and why, stays readable
> and citable for good.
>
> **§§ 1–3 are the CPO's own questions. § 4 is not.** It holds what a seat downstream of the PRD —
> one that never wrote a line of it — found missing while working from the documents the PRD
> grounds. Same file, same fold, different asker.

---

## 1. Open issues — product-defining questions with no answer yet

None.

## 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override

### 2.1 The breathing border is on overdue tasks, not critical ones
- **Drafted into the PRD:** § Core Features, "A control that pauses motion", lists "the breathing
  border on overdue tasks" among the motion the control pauses. Your setup answer
  (`products/tracker18/docs/trail/prd/cycle-1.md` § 1.10) called it "the pulse on critical tasks".
- **Rationale:** This change was raised in the last round
  (`products/tracker18/docs/trail/prd/cycle-2.md` § 2.9, point 1). The design system's written rule
  for the task card says "An overdue slab takes an `alarm` border that breathes on `dur-loop`"
  (`system/projects/tracker18/material/tracker18-design-system/components/TaskSlab/README.md`).
  Its preview disagrees: there the breathing is tied to the critical card's style, and the one
  example card is both critical and overdue, so the preview cannot tell the two apart
  (`components/TaskSlab/preview.html`, the `.crit` rule). Because the two readings exist, it is
  yours to confirm. I drafted "overdue" for three reasons. The written rule says it outright. The
  card already shows priority as thickness and as a word, so it needs no second signal for it. And
  seeing which tasks are overdue is one of the things the PRD says must stay effortless. The
  alternative is to keep "critical", as your setup answer said. Either way the pause control
  covers the loop.
  The other two points in that item are folded without a question. The beam round a focused text
  field joins the paused motion, because your answer in § 2.4 named it. The rule that tracker18
  leaves out what the design system shows and tracker17 does not have, such as "Reopen" on a
  finished task, follows from your setup answers that every rule stays as tracker17 defines it
  (`cycle-1.md` § 1.4 and § 1.5).
- **Confirm or override:** confirm, with an addition. The breathing border is on overdue tasks.
  The design system says so in writing in three places: the task card's rule, its own Motion rule 4
  ("The overdue pulse is the standing one"), and its colour table, where `alarm` means overdue. Only
  the preview's code ties the loop to the critical card. The setup answer's "critical" described the
  design system and got it wrong; the decision that answer made, a control that pauses motion, does
  not change. The addition is that "overdue" means tracker17's rule: the due date is before today
  and the task is neither `done` nor `cancelled`. So the border starts on the day a task becomes
  overdue and stops when the task is finished or cancelled. While motion is paused, or under reduced
  motion, the border stays still in the `alarm` colour and the word "Overdue" stays on the card. The
  reasoning is in `products/tracker18/docs/trail/prd/self_answer-2.md`.

## 3. Directives — an external action the owner confirms as a gate

None.

## 4. Raised from downstream — an item from a seat that did not write the PRD

None.
