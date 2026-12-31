# UXD open issues — ka-desk

> Companion to `UXD.md`. The CDO authored the UXD non-interactively; this file holds
> what it could not settle from the inputs (the PRD, the project's finish line and its doctrine, the
> SRS when present, and any context the owner handed over) — and, when a design run has produced
> output for this product, the pointer to it. **Answer inline** — fill each **Answer** / **Confirm-or-override**
> slot — **commit this file**, then re-run `product-uxd`. It folds your answers into the UXD
> and drops the resolved items. When nothing is left open, `product-uxd` **deletes this file**:
> no file = the UXD is done.
>
> **Commit before re-running.** The run that finishes a round removes this file, and git
> refuses to remove a file with uncommitted edits in it — so an uncommitted answer stops
> that run before it can commit anything, and the round's work is left on the floor.
>
> Your answers are never thrown away. Each time the CDO folds them in, it first copies this
> file whole to `docs/trail/uxd/` — so what you decided, and why, stays readable and citable
> for good.
>
> **A third source of items, and it is not the CDO.** § 3 holds what a seat downstream of the UXD
> found missing while working from documents the UXD fed. It is answered here and folded by the same
> run, but it was never this run's question.

> **No producing run wrote this file.** A session opened it on 2026-12-31, on the owner's order to
> update the documents below the PRD before the instance screen's seed is cut. The PRD moved from
> version 8 to version 11, and this document has not taken that in. The items follow the CPO's list
> of what lags. Every answer is the owner's ruling of 2026-12-30, already folded into `PRD.md`. The
> places named are where the session found the clash; the producing run should look for others.

---

## 1. Open issues — experience questions with no answer yet

None.

## 2. Choices to confirm — the CDO drafted a best-effort answer; confirm or override

None.

## 3. Raised from downstream — an item from a seat that did not write the UXD

### 3.1 A screen for one instance
- **Raised by:** the session, from the CPO's list after PRD version 11 — 2026-12-31
- **Tracked by:** this owner-requested companion; no journey item assigned.
- **What it blocks:** The seed for the instance screen, which has no flow, screen or states here.
- **Where it shows:** § 4, "The body is one of five screens"; § 6, no row for it; § 10, which leaves out "a view of a whole instance"; RN-17, which only leaves room for it. It needs a flow, a row with its empty, loading, error and full states, its keyboard order, and the same facts in words outside the drawing (`PRD.md` § UX Notes, *On the instance screen*). `docs/proposals/2026-12-30_ka-desk-instance-screen/material/instance-screen.html` shows the kind of screen meant; it is proposed, not approved.
- **If a document has to be written:** none; the CDO folds this with `product-uxd`.
- **Answer:** The owner's words: "The instance screen circles can show the seed that the project is on." and "Seed on *instance* screen. It should include the UI and the clickable projects. The breadcrumbs should not be forgotten." (`trail/prd/cycle-9.md` § 4.1). They then chose that a stone also shows when its project's walk is running, and that waiting questions stay out until the journey server can report them (`trail/prd/cycle-10.md` § 2.2). They confirmed that the screen has a success bar of its own (`trail/prd/cycle-10.md` § 2.3), and that on-calls stay out (`trail/prd/cycle-9.md` § 4.2). `PRD.md` version 11, § Core Features, *The instance screen*, states it whole. (owner's answer)

### 3.2 The path at the top
- **Raised by:** the session, from the CPO's list after PRD version 11 — 2026-12-31
- **Tracked by:** this owner-requested companion; no journey item assigned.
- **What it blocks:** What each part of the header opens.
- **Where it shows:** § 4, *The header*, where the instance and the project both open the project list; UX-F5; UX-S2; RN-17.
- **If a document has to be written:** none; the CDO folds this with `product-uxd`.
- **Answer:** The path reads KensaiApp, then the instance, then the project. Choosing the instance opens its screen. Choosing KensaiApp opens the existing list of instances and projects, until a main screen takes its place. The owner asked for the path (`trail/prd/cycle-9.md` § 4.1) and chose the option "The existing list" (`trail/prd/cycle-10.md` § 2.1). `PRD.md` version 11, § Core Features, *The path at the top*. (owner's answer)

### 3.3 *Running now* goes, and the step names stand on the stones
- **Raised by:** the session, from the CPO's list after PRD version 11 — 2026-12-31
- **Tracked by:** this owner-requested companion; no journey item assigned.
- **What it blocks:** The change that drops the panel.
- **Where it shows:** § 4, the five parts and the left column; UX-F2 steps 2 to 5; UX-S1; UX-S4; UX-S5, which lists every step with its state word. UX-S5 and UX-F2 step 3 need a ruling that fits this answer: nothing extra is drawn for the steps, and screen readers get their words. The names on the stones are built and merged (`ka-desk · tobiishi · 2026-12-30_write-the-step-name-on-each-stone`).
- **If a document has to be written:** none; the CDO folds this with `product-uxd`.
- **Answer:** The *Running now* part goes, because the step names now stand on the stones. The owner's words: "I meant only to **drop** *Running now*. Once the steps are there, I don't need it." They chose the option the session worded: "The panel goes. Screen readers still get the step words, though nothing extra is drawn. The change's name moves to the right panel, beside the open station. The header still says a walk is running." (`trail/prd/cycle-10.md` § 4.1). *What waits on you* and *Seeds not yet picked* stay. (owner's answer)

### 3.4 The next move shows only when no walk runs
- **Raised by:** the session, from the CPO's list after PRD version 11 — 2026-12-31
- **Tracked by:** this owner-requested companion; no journey item assigned.
- **What it blocks:** Where the next work is started once UX-S4 is gone.
- **Where it shows:** § 4, *Where a move lives*; UX-S4, which holds the next move; UX-F4; UX-I14, where focus starts.
- **If a document has to be written:** none; the CDO folds this with `product-uxd`.
- **Answer:** The next move shows only when no walk runs. On a resting project it stays first. When something waits and no walk runs, it stands right after what waits. While a walk runs, there is no next move panel. The owner chose the option "When no walk runs" (`trail/prd/cycle-11.md` § 2.2). (owner's answer)

### 3.5 Only the change's own walk is shown and can be stopped
- **Raised by:** the session, from the CPO's list after PRD version 11 — 2026-12-31
- **Tracked by:** this owner-requested companion; no journey item assigned.
- **What it blocks:** The stop control's place and its words.
- **Where it shows:** UX-I1, "the second part offers each running launcher's own stop"; UX-I2; UX-I4, *Stopping a launcher*; UX-S4; the Review Note that gives each running launcher its own stop.
- **If a document has to be written:** none; the CDO folds this with `product-uxd`.
- **Answer:** Beside the change's name stand the running step's role, once the server gives it, how long the run has gone, and "Stop the walk". They belong to the change's own walk only. The owner chose the option "Only the change's own", which the session worded: "The same, but other running walks get no line, so ka-desk can't stop them." (`trail/prd/cycle-11.md` § 2.1). The owner can still start each of their launchers from ka-desk (`PRD.md` version 11, § Core Features, *Every journey move from the screen*). (owner's answer)

### 3.6 The header says both states
- **Raised by:** the session, from the CPO's list after PRD version 11 — 2026-12-31
- **Tracked by:** this owner-requested companion; no journey item assigned.
- **What it blocks:** The header's row and its narrow layout.
- **Where it shows:** UX-S2, "<n> waiting on you", else "Walk running"; UX-F2 step 1, "unless something waits".
- **If a document has to be written:** none; the CDO folds this with `product-uxd`.
- **Answer:** When something waits and a walk runs, the header says both, with what waits first: "1 waiting on you", then "Walk running". The owner chose the option "Both" (`trail/prd/cycle-11.md` § 2.3). The header says a walk is running whichever walk it is. (owner's answer)

### 3.7 The stones are the one exception to a word beside every colour
- **Raised by:** the session, from the CPO's list after PRD version 11 — 2026-12-31
- **Tracked by:** this owner-requested companion; no journey item assigned.
- **What it blocks:** The stones as built, which UX-A3 forbids.
- **Where it shows:** UX-A3; § 6, "Every state named below also carries its meaning in words"; UX-I8, for the word that marks a changed step.
- **If a document has to be written:** none; the CDO folds this with `product-uxd`.
- **Answer:** A stone carries its step's name and tells done from running by its colour and by the ball on a running stone, which stays when motion is stopped. The words for the state go to screen readers and are not drawn. When a step changes while motion is stopped, a short word beside the change in flight says so. The owner chose the option "Colour and ball" (`trail/prd/cycle-11.md` § 2.4). (owner's answer)

**How it closes.** `product-uxd` folds it on its next run like any other item in this file.
