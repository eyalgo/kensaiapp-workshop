# SRS open issues — ka-desk

> Companion to `SRS.md`. The CTO authored the SRS non-interactively; this file holds
> what it could not settle from the inputs (the PRD and any context/constraints).
> **Answer inline** — fill each **Answer** / **Confirm-or-override** slot — **commit this
> file**, then re-run `product-srs`. It folds your answers into the SRS and drops the
> resolved items. When nothing is left open, `product-srs` **deletes this file**: no file =
> the SRS is done.
>
> Your answers are never thrown away. Each time the CTO folds them in, it first copies this
> file whole to `docs/trail/srs/` — so what you decided, and why, stays readable and citable
> for good.
>
> **§§ 1–2 are the CTO's own questions; § 3 is somebody else's.** A seat reading the SRS long after
> it settled can find a gap the authoring run had no way to see, and § 3 is where it says so.

> **No producing run wrote this file.** A session opened it on 2026-12-31, on the owner's order to
> update the documents below the PRD before the instance screen's seed is cut. The PRD moved from
> version 8 to version 11, and this document has not taken that in. The items follow the CPO's list
> of what lags. Every answer is the owner's ruling of 2026-12-30, already folded into `PRD.md`. The
> places named are where the session found the clash; the producing run should look for others.

---

## 1. Open issues — technical questions with no answer yet

None.

## 2. Choices to confirm — the CTO drafted a best-effort answer; confirm or override

None.

## 3. Raised from downstream — an item from a seat that did not write the SRS

### 3.1 A screen for one instance, with its projects, their seeds and their running walks
- **Raised by:** the session, from the CPO's list after PRD version 11 — 2026-12-31
- **Tracked by:** this owner-requested companion; no journey item assigned.
- **What it blocks:** A requirement behind the instance screen, so the SDD can give it a slice.
- **Where it shows:** § 1, *What it deliberately does not cover*, which still names "a whole-instance view"; FR-11, which knows the instance only as an entry in the switcher; RN-14, which calls the view a later part. The PRD's new bar, *Every project of an instance is one press away*, has no acceptance criterion. The states are in `PRD.md` § UX Notes, *On the instance screen*. The list of an instance's projects is gated, because the journey server does not give it.
- **If a document has to be written:** none; the CTO folds this with `product-srs`.
- **Answer:** The owner's words: "The instance screen circles can show the seed that the project is on." and "Seed on *instance* screen. It should include the UI and the clickable projects. The breadcrumbs should not be forgotten." (`trail/prd/cycle-9.md` § 4.1). They then chose that a stone also shows when its project's walk is running, and that waiting questions stay out until the journey server can report them (`trail/prd/cycle-10.md` § 2.2). They confirmed that the screen has a success bar of its own (`trail/prd/cycle-10.md` § 2.3), and that on-calls stay out (`trail/prd/cycle-9.md` § 4.2). `PRD.md` version 11, § Core Features, *The instance screen*, states it whole. (owner's answer)

### 3.2 A path at the top that opens the instance screen and the list
- **Raised by:** the session, from the CPO's list after PRD version 11 — 2026-12-31
- **Tracked by:** this owner-requested companion; no journey item assigned.
- **What it blocks:** A requirement for how the owner moves between a project, its instance and the list.
- **Where it shows:** FR-11, reached from the header; FR-32, whose header names the instance and the project with no level above them.
- **If a document has to be written:** none; the CTO folds this with `product-srs`.
- **Answer:** The path reads KensaiApp, then the instance, then the project. Choosing the instance opens its screen. Choosing KensaiApp opens the existing list of instances and projects, until a main screen takes its place. The owner asked for the path (`trail/prd/cycle-9.md` § 4.1) and chose the option "The existing list" (`trail/prd/cycle-10.md` § 2.1). `PRD.md` version 11, § Core Features, *The path at the top*. (owner's answer)

### 3.3 *Running now* is no longer a part of the project view
- **Raised by:** the session, from the CPO's list after PRD version 11 — 2026-12-31
- **Tracked by:** this owner-requested companion; no journey item assigned.
- **What it blocks:** The change that takes the panel away, which would otherwise contradict the SRS.
- **Where it shows:** FR-24, five parts in order; FR-25, "What is running now"; FR-37, a gone walk "not under what is running now". The chain with its done and coming steps stays gated.
- **If a document has to be written:** none; the CTO folds this with `product-srs`.
- **Answer:** The *Running now* part goes, because the step names now stand on the stones. The owner's words: "I meant only to **drop** *Running now*. Once the steps are there, I don't need it." They chose the option the session worded: "The panel goes. Screen readers still get the step words, though nothing extra is drawn. The change's name moves to the right panel, beside the open station. The header still says a walk is running." (`trail/prd/cycle-10.md` § 4.1). *What waits on you* and *Seeds not yet picked* stay. The next move shows only when no walk runs. On a resting project it stays first. When something waits and no walk runs, it stands right after what waits. While a walk runs, there is no next move panel. The owner chose the option "When no walk runs" (`trail/prd/cycle-11.md` § 2.2). (owner's answer)

### 3.4 ka-desk shows and stops only the walk that carries the change in flight
- **Raised by:** the session, from the CPO's list after PRD version 11 — 2026-12-31
- **Tracked by:** this owner-requested companion; no journey item assigned.
- **What it blocks:** A stop control and a role line that match the PRD.
- **Where it shows:** FR-42, FR-44, FR-47 and FR-49, which speak of any launcher; AC-9, which counts them; DR-6 and RN-24, which carry the attribution of any observed launcher.
- **If a document has to be written:** none; the CTO folds this with `product-srs`.
- **Answer:** Beside the change's name stand the running step's role, once the server gives it, how long the run has gone, and "Stop the walk". They belong to the change's own walk only. The owner chose the option "Only the change's own", which the session worded: "The same, but other running walks get no line, so ka-desk can't stop them." (`trail/prd/cycle-11.md` § 2.1). The owner can still start each of their launchers from ka-desk (`PRD.md` version 11, § Core Features, *Every journey move from the screen*). (owner's answer)

### 3.5 The header says both when something waits and a walk runs
- **Raised by:** the session, from the CPO's list after PRD version 11 — 2026-12-31
- **Tracked by:** this owner-requested companion; no journey item assigned.
- **What it blocks:** The header's rule and its test.
- **Where it shows:** FR-32, where "<n> waiting on you" hides "Walk running"; AC-21, which tests that order.
- **If a document has to be written:** none; the CTO folds this with `product-srs`.
- **Answer:** When something waits and a walk runs, the header says both, with what waits first: "1 waiting on you", then "Walk running". The owner chose the option "Both" (`trail/prd/cycle-11.md` § 2.3). The header says a walk is running whichever walk it is. (owner's answer)

### 3.6 A stone shows its state by colour and ball, with the word for screen readers
- **Raised by:** the session, from the CPO's list after PRD version 11 — 2026-12-31
- **Tracked by:** this owner-requested companion; no journey item assigned.
- **What it blocks:** The accessibility requirement and its test for the stones.
- **Where it shows:** Every requirement that asks for a state's word beside its colour; the PRD now names the stones on the path as the one exception.
- **If a document has to be written:** none; the CTO folds this with `product-srs`.
- **Answer:** A stone carries its step's name and tells done from running by its colour and by the ball on a running stone, which stays when motion is stopped. The words for the state go to screen readers and are not drawn. When a step changes while motion is stopped, a short word beside the change in flight says so. The owner chose the option "Colour and ball" (`trail/prd/cycle-11.md` § 2.4). (owner's answer)

**How it closes.** `product-srs` folds it on its next run like any other item in this file.
