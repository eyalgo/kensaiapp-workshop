# PRD open issues — ka-desk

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

### 2.1 In the path at the top, "KensaiApp" opens the list of instances and projects, until there is a main screen
- **Drafted into the PRD:** The path reads KensaiApp, then the instance, then the project, on every project view and every instance screen. Choosing the instance opens its screen. Choosing KensaiApp opens the list of your instances and their projects that ka-desk already has. The main screen over all instances stays out of this version, and ka-desk still opens on the project you had open last. (§ Core Features, *The path at the top*; § Out of Scope, *No main screen over all the instances, for now*)
- **Rationale:** You asked for the breadcrumbs and did not say what each part opens. The first part would lead to the main screen, which these requirements do not hold yet. The list is the nearest thing that exists, so the first part leads somewhere useful from the start. When the main screen is added, it takes the list's place there. The other way is to show "KensaiApp" as plain text that opens nothing until then.
- **Confirm or override:** confirm. The owner chose the option "The existing list". The session worded the question and the option, and the choice is the owner's. Home takes the list's place once Home is added. (owner's answer)

### 2.2 The instance screen shows each project's name and seed, and nothing about walks, waiting questions or on-calls
- **Drafted into the PRD:** Each project is a stone that carries its name and its seed. The same names and seeds also stand in words outside the drawing, and each name there opens its project too. The screen does not show that a walk is running, that something waits on you, or who is on call. (§ Core Features, *The instance screen*; § Out of Scope, *No on-call in ka-desk, for now*)
- **Rationale:** The seed and the clickable projects are what you asked for. The proposal's picture also shows "Walk running" and "Resting" beside each project, and a red ball for a waiting question, but nobody has decided those. The journey server cannot yet say what waits on you, so a screen that looked quiet could be wrong. The names in words are there because in a narrow window the picture's panels cover the stones, and because everything must work from the keyboard. The cost is that you must open a project to see that it needs you.
- **Confirm or override:** override: a stone also shows when its project's walk is running. The owner chose the option "Also running walks", which the session worded: "A stone also shows when its project's walk is running. Waiting questions stay out until the server can report them." The choice is the owner's. Who is on call stays out, as drafted. (owner's answer)

### 2.3 The instance screen gets a success bar of its own, so it becomes part of "done"
- **Drafted into the PRD:** The instance screen shows every project of the instance by name, with its seed or with words saying it has none. One press opens a project, and one press on the instance in the path leads back. This holds for every instance you run. (§ Success Metrics, *Every project of an instance is one press away*)
- **Rationale:** The finish line says ka-desk is done when every success bar passes. Without a bar, ka-desk could be called done with no instance screen. With it, done also waits for the journey server to list an instance's projects, which it does not do today. Done already waits on that server for other parts, so this adds no new kind of wait.
- **Confirm or override:** confirm. The owner chose the option "Yes, part of done". The session worded the question and the option, and the choice is the owner's. (owner's answer)

## 3. Directives — an external action the owner confirms as a gate

None.

## 4. Raised from downstream — an item from a seat that did not write the PRD

### 4.1 The project view's *Running now* panel goes, once the step names stand on the stones
- **Raised by:** Owner, in a session — 2026-12-30
- **Tracked by:** this companion; no journey item assigned.
- **What it blocks:** Updating the documents below the PRD once instead of twice.
- **Where it shows:** `PRD.md` § Core Features, *The project view*, which makes "what is running now" the second part of the screen.
- **If a document has to be written:** The CPO folds this into `PRD.md` with `product-prd`.
- **Answer:** The owner's words on the stones: "I think that the step name should be on the stones." Their words on the panel: "I meant only to **drop** *Running now*. Once the steps are there, I don't need it." They then chose the option "Yes, include it", which the session worded, and the choice is the owner's: "The panel goes. Screen readers still get the step words, though nothing extra is drawn. The change's name moves to the right panel, beside the open station. The header still says a walk is running." (owner's answer)

**How it closes.** `product-prd` folds the answer on its next run exactly as it folds §§ 1–3, and
this file's own lifecycle is unchanged.
