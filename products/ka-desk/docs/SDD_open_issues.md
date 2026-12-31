# SDD open issues — ka-desk

> Companion to `SDD.md`. The CTO wrote the SDD; this file holds what that run could not settle from
> its inputs (the PRD, the SRS, the UXD, and any context or constraints), and the calls that are the
> CPO's or the CDO's to make. An item whose call is the CPO's or the CDO's carries that seat's
> `Seat:`; an item whose call is the CTO's carries `cto` or no `Seat:` field.
>
> **Answer inline** — fill each **Answer** / **Confirm or override** / **Keep or re-cut** /
> **Your call** slot — **commit this file**, then re-run `product-sdd`. It folds your answers into
> the SDD and drops the resolved items. When nothing is left open, `product-sdd` **deletes this
> file**: no file = the SDD is done.
>
> Your answers are never thrown away. Each time `product-sdd` folds them in, it first copies this
> file whole to `docs/trail/sdd/` — so what you decided, and why, stays readable and citable for good.
>
> **An item may name the seat that answers it.** Any item in any section carries an optional
> `- **Seat:** <seat>` field beside its other fields. Its value is the name of the agent whose posture
> answers the item — `cto`, `cpo` or `cdo`. An item with no usable value, whether the field is absent,
> empty or still the `<seat>` placeholder, is answered in the seat of the skill that produced this file.
> The field names the *answering* seat. It is not the seat that raised the item (`Raised by:` /
> `Held by:`), and it is not the document an answer belongs to.
>
> **An item in §§ 1–3 names the seat that raised it.** An item the CPO raised is a product call and
> an item the CTO raised is a technical one, and the answer that settles one does not settle the
> other. **§ 4 names two seats and no raiser** — a
> disagreement is not something one seat asked, it is two positions held by different seats, and the
> answer that settles it picks between them.
>
> **§ 5 names a raiser from outside the SDD's lanes entirely.** §§ 1–4 are all the SDD's own three
> lane seats; § 5 is a seat that never held a lane in it, reading it long after it settled and
> finding something only the SDD can fix. Its `Raised by:` therefore takes a wider set than §§ 1–3's,
> which stay fixed to the three lane seats on purpose.

> **No producing run wrote this file.** A session opened it on 2026-12-31, on the owner's order to
> update the documents below the PRD before the instance screen's seed is cut. The PRD moved from
> version 8 to version 11, and this document has not taken that in. The items follow the CPO's list
> of what lags. Every answer is the owner's ruling of 2026-12-30, already folded into `PRD.md`. The
> places named are where the session found the clash; the producing run should look for others.

---

## 1. Open issues — questions with no answer yet

None.

## 2. Choices to confirm — a best-effort answer was drafted; confirm or override

None.

## 3. Cut calls to confirm — where the slicing could reasonably have gone another way

None.

## 4. Disagreements — two seats hold different positions and neither yields

None.

## 5. Raised from downstream — an item from a seat that did not write the SDD

### 5.1 No slice delivers the instance screen and the path at the top
- **Raised by:** the session, from the CPO's list after PRD version 11 — 2026-12-31
- **Seat:** cto
- **Tracked by:** this owner-requested companion; no journey item assigned.
- **What it blocks:** The seed for the instance screen, which has no slice to trace to.
- **Where it shows:** § 6, where `switch-and-continue` holds several instances and no slice holds a screen for one; § 7, which needs its edges. Its entry needs the server to list an instance's projects, which it does not do today. The path at the top and the rest of the screen's states do not need that list.
- **If a document has to be written:** none; the CTO folds this with `product-sdd`.
- **Answer:** The owner's words: "The instance screen circles can show the seed that the project is on." and "Seed on *instance* screen. It should include the UI and the clickable projects. The breadcrumbs should not be forgotten." (`trail/prd/cycle-9.md` § 4.1). They then chose that a stone also shows when its project's walk is running, and that waiting questions stay out until the journey server can report them (`trail/prd/cycle-10.md` § 2.2). They confirmed that the screen has a success bar of its own (`trail/prd/cycle-10.md` § 2.3), and that on-calls stay out (`trail/prd/cycle-9.md` § 4.2). `PRD.md` version 11, § Core Features, *The instance screen*, states it whole. The path reads KensaiApp, then the instance, then the project. Choosing the instance opens its screen. Choosing KensaiApp opens the existing list of instances and projects, until a main screen takes its place. The owner asked for the path (`trail/prd/cycle-9.md` § 4.1) and chose the option "The existing list" (`trail/prd/cycle-10.md` § 2.1). `PRD.md` version 11, § Core Features, *The path at the top*. (owner's answer)

### 5.2 *Running now* goes now, so RN-27's wait ends
- **Raised by:** the session, from the CPO's list after PRD version 11 — 2026-12-31
- **Seat:** cto
- **Tracked by:** this owner-requested companion; no journey item assigned.
- **What it blocks:** The change that drops the panel, which S-1 and RN-27 put off to a later stage.
- **Where it shows:** § 6 `look-and-read`, *Reached when* and *Not in this slice*; § 7, "Adds launcher control to the running-now part"; RN-27, which records the owner's earlier answer "leave as is for now". The owner has since moved past it. No server contract is needed to take the panel away; the whole chain still waits on the server.
- **If a document has to be written:** none; the CTO folds this with `product-sdd`.
- **Answer:** The *Running now* part goes, because the step names now stand on the stones. The owner's words: "I meant only to **drop** *Running now*. Once the steps are there, I don't need it." They chose the option the session worded: "The panel goes. Screen readers still get the step words, though nothing extra is drawn. The change's name moves to the right panel, beside the open station. The header still says a walk is running." (`trail/prd/cycle-10.md` § 4.1). *What waits on you* and *Seeds not yet picked* stay. The next move shows only when no walk runs. On a resting project it stays first. When something waits and no walk runs, it stands right after what waits. While a walk runs, there is no next move panel. The owner chose the option "When no walk runs" (`trail/prd/cycle-11.md` § 2.2). (owner's answer)

### 5.3 `run-and-stop` stops only the change's own walk
- **Raised by:** the session, from the CPO's list after PRD version 11 — 2026-12-31
- **Seat:** cto
- **Tracked by:** this owner-requested companion; no journey item assigned.
- **What it blocks:** That slice's bar, which covers every launcher kind.
- **Where it shows:** § 6 `run-and-stop`, "start, observation, stop and duplicate exclusion for each supported launcher kind". Starting each launcher stays. Following and stopping narrow to the walk that carries the change in flight.
- **If a document has to be written:** none; the CTO folds this with `product-sdd`.
- **Answer:** Beside the change's name stand the running step's role, once the server gives it, how long the run has gone, and "Stop the walk". They belong to the change's own walk only. The owner chose the option "Only the change's own", which the session worded: "The same, but other running walks get no line, so ka-desk can't stop them." (`trail/prd/cycle-11.md` § 2.1). The owner can still start each of their launchers from ka-desk (`PRD.md` version 11, § Core Features, *Every journey move from the screen*). (owner's answer)

### 5.4 The header's rule and the stones' state
- **Raised by:** the session, from the CPO's list after PRD version 11 — 2026-12-31
- **Seat:** cto
- **Tracked by:** this owner-requested companion; no journey item assigned.
- **What it blocks:** The core's header record and the view record of a step.
- **Where it shows:** § 3, `project-view`, which owns "header priority"; § 4, the CDO conditions.
- **If a document has to be written:** none; the CTO folds this with `product-sdd`.
- **Answer:** When something waits and a walk runs, the header says both, with what waits first: "1 waiting on you", then "Walk running". The owner chose the option "Both" (`trail/prd/cycle-11.md` § 2.3). The header says a walk is running whichever walk it is. A stone carries its step's name and tells done from running by its colour and by the ball on a running stone, which stays when motion is stopped. The words for the state go to screen readers and are not drawn. When a step changes while motion is stopped, a short word beside the change in flight says so. The owner chose the option "Colour and ball" (`trail/prd/cycle-11.md` § 2.4). (owner's answer)

**How it closes.** `product-sdd` folds it on its next run like any other item in this file.
