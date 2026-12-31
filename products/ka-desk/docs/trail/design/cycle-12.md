# DESIGN open issues — ka-desk

> Companion to `DESIGN.md`. The CDO authored the design language non-interactively; this file
> holds the calls it made and wants your sign-off on — each with the reason behind it, and what
> moves underneath it if you override — plus the few things it genuinely could not settle, and,
> when a design run has produced output for this product, the pointer to it.
> **Answer inline** — fill each **Answer** / **Confirm-or-override** slot — **commit this file**, then
> re-run `product-design`. It folds your answers into `DESIGN.md` and drops the resolved
> items. When nothing is left open, `product-design` **deletes this file**: no file = the
> design language is done.
>
> **Commit before re-running.** The run that finishes a round removes this file, and git
> refuses to remove a file with uncommitted edits in it — so an uncommitted answer stops
> that run before it can commit anything, and the round's work is left on the floor.
>
> Your answers are never thrown away. Each time the CDO folds them in, it first copies this
> file whole to `docs/trail/design/` — so what you decided, and why, stays readable and citable
> for good.
>
> **§ 3 is not the CDO asking.** The design language is read by everything built after it, and a
> seat downstream can find a rule missing that the authoring run had no occasion to write. That item
> lands in § 3 and is folded by the same run.

> **No producing run wrote this file.** A session opened it on 2026-12-31, on the owner's order to
> update the documents below the PRD before the instance screen's seed is cut. The PRD moved from
> version 8 to version 11, and this document has not taken that in. The items follow the CPO's list
> of what lags. Every answer is the owner's ruling of 2026-12-30, already folded into `PRD.md`. The
> places named are where the session found the clash; the producing run should look for others.

---

## 1. Open issues

None.

## 2. Choices to confirm

None.

## 3. Raised from downstream — an item from a seat that did not write the design language

### 3.1 How the instance screen looks
- **Raised by:** the session, from the CPO's list after PRD version 11 — 2026-12-31
- **Tracked by:** this owner-requested companion; no journey item assigned.
- **What it blocks:** The seed for the instance screen, which has no look to build against.
- **Where it shows:** RN-9, "no … later whole-instance surface is designed here". The screen follows the approved look's rules, with its projects as stones on the same water (`PRD.md` § UX Notes, *The instance screen belongs to the same place as the project view*). A project's stone needs a rule for its name, its seed, its running walk and its press and focus states.
- **If a document has to be written:** none; the CDO folds this with `product-design`.
- **Answer:** The owner's words: "The instance screen circles can show the seed that the project is on." and "Seed on *instance* screen. It should include the UI and the clickable projects. The breadcrumbs should not be forgotten." (`trail/prd/cycle-9.md` § 4.1). They then chose that a stone also shows when its project's walk is running, and that waiting questions stay out until the journey server can report them (`trail/prd/cycle-10.md` § 2.2). They confirmed that the screen has a success bar of its own (`trail/prd/cycle-10.md` § 2.3), and that on-calls stay out (`trail/prd/cycle-9.md` § 4.2). `PRD.md` version 11, § Core Features, *The instance screen*, states it whole. (owner's answer)

### 3.2 How the path at the top looks
- **Raised by:** the session, from the CPO's list after PRD version 11 — 2026-12-31
- **Tracked by:** this owner-requested companion; no journey item assigned.
- **What it blocks:** The header with three names that can be pressed.
- **Where it shows:** The header's component rules, which know the instance and the project.
- **If a document has to be written:** none; the CDO folds this with `product-design`.
- **Answer:** The path reads KensaiApp, then the instance, then the project. Choosing the instance opens its screen. Choosing KensaiApp opens the existing list of instances and projects, until a main screen takes its place. The owner asked for the path (`trail/prd/cycle-9.md` § 4.1) and chose the option "The existing list" (`trail/prd/cycle-10.md` § 2.1). `PRD.md` version 11, § Core Features, *The path at the top*. (owner's answer)

### 3.3 No running panel, and the change's own controls in the right panel
- **Raised by:** the session, from the CPO's list after PRD version 11 — 2026-12-31
- **Tracked by:** this owner-requested companion; no journey item assigned.
- **What it blocks:** The change that drops *Running now*.
- **Where it shows:** § Components, *Reading panel*, "A running panel has the same top-edge width in primary blue"; the left column's rules. The role, the running time and "Stop the walk" need a place beside the change's name.
- **If a document has to be written:** none; the CDO folds this with `product-design`.
- **Answer:** The *Running now* part goes, because the step names now stand on the stones. The owner's words: "I meant only to **drop** *Running now*. Once the steps are there, I don't need it." They chose the option the session worded: "The panel goes. Screen readers still get the step words, though nothing extra is drawn. The change's name moves to the right panel, beside the open station. The header still says a walk is running." (`trail/prd/cycle-10.md` § 4.1). *What waits on you* and *Seeds not yet picked* stay. Beside the change's name stand the running step's role, once the server gives it, how long the run has gone, and "Stop the walk". They belong to the change's own walk only. The owner chose the option "Only the change's own", which the session worded: "The same, but other running walks get no line, so ka-desk can't stop them." (`trail/prd/cycle-11.md` § 2.1). The owner can still start each of their launchers from ka-desk (`PRD.md` version 11, § Core Features, *Every journey move from the screen*). (owner's answer)

### 3.4 The header with two states at once
- **Raised by:** the session, from the CPO's list after PRD version 11 — 2026-12-31
- **Tracked by:** this owner-requested companion; no journey item assigned.
- **What it blocks:** The header's layout in wide and narrow windows.
- **Where it shows:** The header's state words, drawn one at a time.
- **If a document has to be written:** none; the CDO folds this with `product-design`.
- **Answer:** When something waits and a walk runs, the header says both, with what waits first: "1 waiting on you", then "Walk running". The owner chose the option "Both" (`trail/prd/cycle-11.md` § 2.3). The header says a walk is running whichever walk it is. (owner's answer)

### 3.5 A stone's state rests on its colour and its ball
- **Raised by:** the session, from the CPO's list after PRD version 11 — 2026-12-31
- **Tracked by:** this owner-requested companion; no journey item assigned.
- **What it blocks:** The rule for a running stone when motion is stopped.
- **Where it shows:** The stone rules of version 13, which put the step's name on the stone, and any rule that asks for a drawn state word beside a colour.
- **If a document has to be written:** none; the CDO folds this with `product-design`.
- **Answer:** A stone carries its step's name and tells done from running by its colour and by the ball on a running stone, which stays when motion is stopped. The words for the state go to screen readers and are not drawn. When a step changes while motion is stopped, a short word beside the change in flight says so. The owner chose the option "Colour and ball" (`trail/prd/cycle-11.md` § 2.4). (owner's answer)

**How it closes.** `product-design` folds it on its next run like any other item in this file.
