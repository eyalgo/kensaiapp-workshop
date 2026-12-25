# CONTENT open issues — ka-desk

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

None.

## 2. Choices to confirm

None.

## 3. Raised from downstream — an item from a seat that did not write the verbal language

### 3.1 A step ka-desk saw running, once the walk has moved on, has no word this language allows
- **Raised by:** PM — 2026-12-25
- **Tracked by:** `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`
- **What it blocks:** The words for the finished steps of a running change. The owner, trying the app on 2026-12-25, asked "where is the path of previous steps?" and later said "older stones are missing. this is a regression ofg ka-desk". When asked to approve adding them, the owner said "i shjould not ask for things that were settled." The settled experience is `UXD.md` UX-F2: each step carries its state as a word, "done" among them (step 3), and in the scene "The done ones are blue" (step 4). UX-A12 has the parts say in words everything the scene shows, so a blue stone needs a word beside it.
- **Where it shows:** The journey server gives only the steps a walk waits on now. So ka-desk knows a step has finished only by this: an earlier answer listed the step as running, and a later answer for the same change lists another step in its place. This document stops short of calling that done. § *Item updates* (line 213) says "Never infer deletion, completion or a cause from that withdrawal". § *Terminology* gives `done` to "Work already recorded as finished" (line 116) and `no longer given` to information no longer supplied, against `completed` (line 119). Read as written, the step could only be called no longer given, which contradicts UX-F2.
- **If a document has to be written:** None. `CONTENT.md` states what a kept step may be called once the same change's walk runs another step, and what it may be called when the answer gives less to go on: the walk halted or ended, the step runs again, or one of several parallel runs of the step has left the answer. It says no more than ka-desk saw: steps from before the project was opened, and steps still to come, are not claimed. `product-content` folds it.
- **Answer:** Answered: ka-desk may call a kept step `done`, and the rule is narrow. The step must have been given as running in an answer ka-desk received since this project was opened. A later answer for the same change must then give a step that was not given beside it, and give no entry for the first step. The word claims only that the walk went on past the step, because a step that halts launches nothing after it. It never says passed, approved, succeeded, merged or when the step ended, and any age on it counts from when ka-desk first showed it as done. An old reading kept after the server is lost never turns a step done. Item updates should read "never infer deletion, completion or a cause from that withdrawal alone". The `done` row of Terminology should name this case, and the `no longer given` row should say it covers a withdrawal with no step taking its place. When the answer gives less, the step is not called done. If the walk halted or ended and no step takes its place, say only that the information is no longer given. If the step is given again, call it running. If one of several runs of the step leaves while another is still given, the step stays running. A step from before the project was opened, or still to come, gets no word. A named limit: this rule never calls the last step of a change done, because no later step is given after it. Reasoning and the cases checked are in `products/ka-desk/docs/trail/content/self_answer-3.md` (stand-in answer, not the owner's)

**How it closes.** `product-content` folds it on its next run exactly as it folds §§ 1–2.
