# FDR open issues — ka-desk

> Companion to `fdr.md`. The Principal PM authored the FDR non-interactively. This file holds what the
> run could not settle from its inputs: the PRD, the project's finish line and the documents the
> project card's `Source material:` line names, with the SRS and the SDD where the product has them.
> A choice that none of those inputs states stays here for you to confirm, even when the run has
> written it into the decisions document, `fdr_decisions.md`.
> **Answer inline** — fill each **Answer** / **Confirm-or-override** slot — **commit this file**, then
> re-run `product-fdr`. It folds your answers into the FDR and drops the resolved items. When nothing is
> left open, `product-fdr` **deletes this file**: no file = the FDR is done.
>
> Your answers are never thrown away. Each time the Principal PM folds them in, it first copies this
> file whole to `docs/trail/fdr/` — so what you decided, and why, stays readable and citable for good.
>
> **§ 3 is the odd one, and worth reading twice.** The Principal PM writes the FDR *and* is the seat
> most likely to raise an item against it later, cutting the same product's documents into seeds. The
> two are different acts at different times, and § 3 keeps the later one visible instead of letting
> it be quietly folded back into § 1 as though the authoring run had asked it.

> **No producing run wrote this file.** A session opened it on 2026-12-31, on the owner's order to
> update the documents below the PRD before the instance screen's seed is cut. The PRD moved from
> version 8 to version 11, and this document has not taken that in. The items follow the CPO's list
> of what lags. Every answer is the owner's ruling of 2026-12-30, already folded into `PRD.md`. The
> places named are where the session found the clash; the producing run should look for others.

---

## 1. Open issues — behavioural questions with no answer yet

None.

## 2. Choices to confirm — the Principal PM drafted a best-effort answer; confirm or override

None.

## 3. Raised from downstream — an item raised against the FDR after it settled

### 3.1 A view of one instance is now in scope
- **Raised by:** the session, from the CPO's list after PRD version 11 — 2026-12-31
- **Tracked by:** this owner-requested companion; no journey item assigned.
- **What it blocks:** The rules the instance screen's changes are checked against.
- **Where it shows:** OOS-4, "an instance is only a list to switch project from"; R-8, the switcher reached from the header. Rules are owed for the screen, its states and the path at the top.
- **If a document has to be written:** none; the Principal PM folds this with `product-fdr`.
- **Answer:** The owner's words: "The instance screen circles can show the seed that the project is on." and "Seed on *instance* screen. It should include the UI and the clickable projects. The breadcrumbs should not be forgotten." (`trail/prd/cycle-9.md` § 4.1). They then chose that a stone also shows when its project's walk is running, and that waiting questions stay out until the journey server can report them (`trail/prd/cycle-10.md` § 2.2). They confirmed that the screen has a success bar of its own (`trail/prd/cycle-10.md` § 2.3), and that on-calls stay out (`trail/prd/cycle-9.md` § 4.2). `PRD.md` version 11, § Core Features, *The instance screen*, states it whole. The path reads KensaiApp, then the instance, then the project. Choosing the instance opens its screen. Choosing KensaiApp opens the existing list of instances and projects, until a main screen takes its place. The owner asked for the path (`trail/prd/cycle-9.md` § 4.1) and chose the option "The existing list" (`trail/prd/cycle-10.md` § 2.1). `PRD.md` version 11, § Core Features, *The path at the top*. (owner's answer)

### 3.2 *Running now* is no longer a part
- **Raised by:** the session, from the CPO's list after PRD version 11 — 2026-12-31
- **Tracked by:** this owner-requested companion; no journey item assigned.
- **What it blocks:** The change that drops the panel.
- **Where it shows:** R-15, five parts in order; R-16 and R-105, what the part shows; R-69, a gone walk "not shown under what is running now"; the examples that quote the part.
- **If a document has to be written:** none; the Principal PM folds this with `product-fdr`.
- **Answer:** The *Running now* part goes, because the step names now stand on the stones. The owner's words: "I meant only to **drop** *Running now*. Once the steps are there, I don't need it." They chose the option the session worded: "The panel goes. Screen readers still get the step words, though nothing extra is drawn. The change's name moves to the right panel, beside the open station. The header still says a walk is running." (`trail/prd/cycle-10.md` § 4.1). *What waits on you* and *Seeds not yet picked* stay. The next move shows only when no walk runs. On a resting project it stays first. When something waits and no walk runs, it stands right after what waits. While a walk runs, there is no next move panel. The owner chose the option "When no walk runs" (`trail/prd/cycle-11.md` § 2.2). (owner's answer)

### 3.3 Only the change's own walk is followed and stopped
- **Raised by:** the session, from the CPO's list after PRD version 11 — 2026-12-31
- **Tracked by:** this owner-requested companion; no journey item assigned.
- **What it blocks:** Rules that ask for every launcher's state on the screen.
- **Where it shows:** R-93, R-116, R-117, R-119 and R-120, with their examples.
- **If a document has to be written:** none; the Principal PM folds this with `product-fdr`.
- **Answer:** Beside the change's name stand the running step's role, once the server gives it, how long the run has gone, and "Stop the walk". They belong to the change's own walk only. The owner chose the option "Only the change's own", which the session worded: "The same, but other running walks get no line, so ka-desk can't stop them." (`trail/prd/cycle-11.md` § 2.1). The owner can still start each of their launchers from ka-desk (`PRD.md` version 11, § Core Features, *Every journey move from the screen*). (owner's answer)

### 3.4 The header says both states
- **Raised by:** the session, from the CPO's list after PRD version 11 — 2026-12-31
- **Tracked by:** this owner-requested companion; no journey item assigned.
- **What it blocks:** The header's rule and its examples.
- **Where it shows:** R-25 and R-26, "the first of these that holds"; the example of a question that waits while a walk runs.
- **If a document has to be written:** none; the Principal PM folds this with `product-fdr`.
- **Answer:** When something waits and a walk runs, the header says both, with what waits first: "1 waiting on you", then "Walk running". The owner chose the option "Both" (`trail/prd/cycle-11.md` § 2.3). The header says a walk is running whichever walk it is. (owner's answer)

### 3.5 A stone's state is drawn by colour and ball only
- **Raised by:** the session, from the CPO's list after PRD version 11 — 2026-12-31
- **Tracked by:** this owner-requested companion; no journey item assigned.
- **What it blocks:** A rule for the stones on the path.
- **Where it shows:** Any rule that asks for a drawn word beside each state.
- **If a document has to be written:** none; the Principal PM folds this with `product-fdr`.
- **Answer:** A stone carries its step's name and tells done from running by its colour and by the ball on a running stone, which stays when motion is stopped. The words for the state go to screen readers and are not drawn. When a step changes while motion is stopped, a short word beside the change in flight says so. The owner chose the option "Colour and ball" (`trail/prd/cycle-11.md` § 2.4). (owner's answer)

**How it closes.** `product-fdr` folds it on its next run like any other item in this file.
