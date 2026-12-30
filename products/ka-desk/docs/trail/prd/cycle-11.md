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

All four follow from one answer of yours: the *Running now* panel goes once the step names stand on
the stones (`trail/prd/cycle-10.md` § 4.1). That panel also held things your answer did not mention.

### 2.1 What *Running now* also held moves beside the change in flight, in the right panel
- **Drafted into the PRD:** Beside the change's name stand the role doing the running step, how long the run has gone, and "Stop the walk". Any other running walk of the project has one short line there, with the same three things. (§ Core Features, *What is running shows on the path, not in a part of its own*)
- **Rationale:** The requirements already promise all of these, and without the panel they have no place. You can only stop a walk that the screen shows, so another running walk needs at least a line. The approved picture of a waiting project already puts "Stop the walk" beside the change in flight. The role appears only once the journey server gives it. The other way is to drop the promise that ka-desk shows and stops walks other than the change's own.
- **Confirm or override:** override: other running walks get no line. The owner chose the option "Only the change's own", which the session worded: "The same, but other running walks get no line, so ka-desk can't stop them." So the role, the running time and "Stop the walk" stand beside the change's name, as drafted. The choice is the owner's. (owner's answer)

### 2.2 The next move shows only when no walk runs
- **Drafted into the PRD:** On a resting project the next move stays first, as you decided before. When something waits on you and no walk runs, the next move stands right after what waits. While a walk runs, there is no next move panel. (§ Core Features, *The project view*)
- **Rationale:** The experience document puts the next move in the same place as *Running now*, so dropping one could drop both. Without it, you would have no place to start the next work. The other way is to show it only on a resting project, and then you must answer what waits before the screen offers a start.
- **Confirm or override:** confirm. The owner chose the option "When no walk runs". The session worded the question and the option, and the choice is the owner's. (owner's answer)

### 2.3 When something waits and a walk runs, the header says both
- **Drafted into the PRD:** The header reads, for example, "1 waiting on you" and then "Walk running". (§ UX Notes, *The header always says where the owner is*)
- **Rationale:** You chose that the header still says a walk is running. Today it shows only one of the two, and a waiting question hides the running walk. Until now the panel covered that gap. The other way is to keep one at a time, so a running walk then shows only on its stone and beside the change's name.
- **Confirm or override:** confirm. The owner chose the option "Both". The session worded the question and the option, and the choice is the owner's. (owner's answer)

### 2.4 A stone tells done from running by its colour and ball, with no written word
- **Drafted into the PRD:** A stone carries its step's name. A done stone is blue. A running one is light, with a ball that stays when motion is stopped. The words "done" and "running" go to screen readers only. When a step changes while motion is stopped, a short word beside the change in flight says so. (§ UX Notes, *Readable for everyone who uses it* and *Motion is part of the product, not decoration*)
- **Rationale:** The requirements say a colour never stands without its word. The panel held those words, and you chose that nothing extra is drawn, so the stones become the one exception. The ball is a shape, so the difference does not rest on colour alone. The other way is to write the state on the stone too, which leaves less room for the step's name.
- **Confirm or override:** confirm. The owner chose the option "Colour and ball". The session worded the question and the option, and the choice is the owner's. (owner's answer)

## 3. Directives — an external action the owner confirms as a gate

None.

## 4. Raised from downstream — an item from a seat that did not write the PRD

None.
