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

## 3. Raised from downstream — an item from a seat that did not write the verbal language

### 3.1 The words of the instance screen
- **Raised by:** the session, from the CPO's list after PRD version 11 — 2026-12-31
- **Tracked by:** this owner-requested companion; no journey item assigned.
- **What it blocks:** The strings of a screen the verbal language does not name.
- **Where it shows:** § Message patterns, *Empty*, *Error* and *Partial*. The PRD fixes "No seed is picked", "Walk running" and "No walk is running". It asks in substance for words that say what waits shows on each project's own view, that the projects cannot be listed yet, that a seed or a walk cannot be read, and that an instance has no projects. The screen never calls a project resting (`PRD.md` § UX Notes, *On the instance screen*).
- **If a document has to be written:** none; the Content Manager folds this with `product-content`.
- **Answer:** The owner's words: "The instance screen circles can show the seed that the project is on." and "Seed on *instance* screen. It should include the UI and the clickable projects. The breadcrumbs should not be forgotten." (`trail/prd/cycle-9.md` § 4.1). They then chose that a stone also shows when its project's walk is running, and that waiting questions stay out until the journey server can report them (`trail/prd/cycle-10.md` § 2.2). They confirmed that the screen has a success bar of its own (`trail/prd/cycle-10.md` § 2.3), and that on-calls stay out (`trail/prd/cycle-9.md` § 4.2). `PRD.md` version 11, § Core Features, *The instance screen*, states it whole. (owner's answer)

### 3.2 The words of the path at the top
- **Raised by:** the session, from the CPO's list after PRD version 11 — 2026-12-31
- **Tracked by:** this owner-requested companion; no journey item assigned.
- **What it blocks:** What a screen reader hears for each of its names.
- **Where it shows:** § Terminology, and § Accessibility of text.
- **If a document has to be written:** none; the Content Manager folds this with `product-content`.
- **Answer:** The path reads KensaiApp, then the instance, then the project. Choosing the instance opens its screen. Choosing KensaiApp opens the existing list of instances and projects, until a main screen takes its place. The owner asked for the path (`trail/prd/cycle-9.md` § 4.1) and chose the option "The existing list" (`trail/prd/cycle-10.md` § 2.1). `PRD.md` version 11, § Core Features, *The path at the top*. (owner's answer)

### 3.3 The header with both states
- **Raised by:** the session, from the CPO's list after PRD version 11 — 2026-12-31
- **Tracked by:** this owner-requested companion; no journey item assigned.
- **What it blocks:** How two states read together.
- **Where it shows:** § Grammar and mechanics, the counting rule, and the header's words.
- **If a document has to be written:** none; the Content Manager folds this with `product-content`.
- **Answer:** When something waits and a walk runs, the header says both, with what waits first: "1 waiting on you", then "Walk running". The owner chose the option "Both" (`trail/prd/cycle-11.md` § 2.3). The header says a walk is running whichever walk it is. (owner's answer)

### 3.4 "Walk running" for any walk, beside "Do not call every launcher a walk"
- **Raised by:** the session, from the CPO's list after PRD version 11 — 2026-12-31
- **Tracked by:** this owner-requested companion; no journey item assigned.
- **What it blocks:** A header that says "Walk running" while, for example, the product documents are being written.
- **Where it shows:** § Terminology, the row for *walk*. The PRD rules that the header says a walk is running whichever walk it is. The row needs to allow that one use.
- **If a document has to be written:** none; the Content Manager folds this with `product-content`.
- **Answer:** When something waits and a walk runs, the header says both, with what waits first: "1 waiting on you", then "Walk running". The owner chose the option "Both" (`trail/prd/cycle-11.md` § 2.3). The header says a walk is running whichever walk it is. (owner's answer)

### 3.5 The stop wording, and the words only a screen reader gets
- **Raised by:** the session, from the CPO's list after PRD version 11 — 2026-12-31
- **Tracked by:** this owner-requested companion; no journey item assigned.
- **What it blocks:** Words for controls ka-desk no longer has, and for states no longer drawn.
- **Where it shows:** § Terminology, the names of the five launchers. They stay for starting a launcher. Only the change's own walk is stopped.
- **If a document has to be written:** none; the Content Manager folds this with `product-content`.
- **Answer:** Beside the change's name stand the running step's role, once the server gives it, how long the run has gone, and "Stop the walk". They belong to the change's own walk only. The owner chose the option "Only the change's own", which the session worded: "The same, but other running walks get no line, so ka-desk can't stop them." (`trail/prd/cycle-11.md` § 2.1). The owner can still start each of their launchers from ka-desk (`PRD.md` version 11, § Core Features, *Every journey move from the screen*). A stone carries its step's name and tells done from running by its colour and by the ball on a running stone, which stays when motion is stopped. The words for the state go to screen readers and are not drawn. When a step changes while motion is stopped, a short word beside the change in flight says so. The owner chose the option "Colour and ball" (`trail/prd/cycle-11.md` § 2.4). (owner's answer)

**How it closes.** `product-content` folds it on its next run like any other item in this file.
