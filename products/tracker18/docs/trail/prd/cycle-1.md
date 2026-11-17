# PRD open issues — tracker18

> **Round 0.** Written by `project-setup` from the owner's interview, before any draft existed. Every answer below is the owner's own, except any marked as the session's suggestion, which the owner accepted or edited.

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

### 1.1 In a sentence or two, what is it?
- **Why it matters:** PRD: Blurb, Purpose
- **Reasoning / what would settle it:** Asked of the owner in the project-setup interview; answered there.
- **Answer:** tracker18 is tracker17 rebuilt with a new look: the same small task tracker you run on your own machine and use in your browser, with the same features and the same rules. What changes is the surface. It is built on a motion-first design system with depth, 3D and effects, to show what Claude design can do. *(the session's suggestion, accepted by the owner as shown)*

### 1.2 Who is it for?
- **Why it matters:** PRD: Target Users
- **Reasoning / what would settle it:** Asked of the owner in the project-setup interview; answered there.
- **Answer:** The same two people as tracker17. The reader is a developer curious about how kensaiapp builds apps, who now also wants to see what Claude design can do with a real product. The operator is the one person who runs it on their own machine and uses it in the browser. Team members appear only as names that tasks are assigned to. Until outside readers arrive, the owner stands in for the reader. *(the session's suggestion, accepted by the owner as shown)*

### 1.3 What's painful for them today that this removes?
- **Why it matters:** PRD: Problem Statement, Why This
- **Reasoning / what would settle it:** Asked of the owner in the project-setup interview; answered there.
- **Answer:** Someone who wants to see what Claude design can do has no real, working product to look at. They can see demos and component previews, but not a whole app where the design carries real features end to end. tracker17 shows how kensaiapp builds an app, but its surface is plain. tracker18 keeps everything that works and shows the same product with a showcase surface, so the two can be compared directly. *(the session's suggestion, accepted by the owner as shown)*

### 1.4 What are the 3-5 main things they'll do with it?
- **Why it matters:** PRD: Key Use Cases, Core Features
- **Reasoning / what would settle it:** Asked of the owner in the project-setup interview; answered there.
- **Answer:** The same five as tracker17: (1) A reader gets a copy, follows the setup instructions, and has it open in their browser. (2) A reader reads the code and tests, and follows one feature from the product definition to where it is built and tested. (3) The operator creates a project and adds tasks with a priority, a due date, labels and an assignee; they move a task through its statuses and see an invalid move refused with a clear reason. (4) The operator narrows a task list by status, priority, assignee, label, due-date range or overdue, sorts it, and opens a project summary. (5) The operator comments on a task, and the comment appears under their name with the time it was written. Every feature and rule stays as tracker17 defines it; only how it looks and moves changes. *(the session's suggestion, accepted by the owner as shown)*

### 1.5 What is it deliberately not?
- **Why it matters:** PRD: Out of Scope
- **Reasoning / what would settle it:** Asked of the owner in the project-setup interview; answered there.
- **Answer:** It adds no features and changes no rules: anything tracker17 leaves out, tracker18 leaves out too. That means no hosting or use over a network, no login or accounts, no real-time collaboration or notifications, no export, no command-line interface, and no installer or hosted demo. It is also not a redesign of the product itself: what tracker17's product definition says stays as it is, and only the look and feel change. *(the session's suggestion, accepted by the owner as shown)*

### 1.6 How will you know it's working?
- **Why it matters:** PRD: Goals, Success Metrics
- **Reasoning / what would settle it:** Asked of the owner in the project-setup interview; answered there.
- **Answer:** tracker17's three bars, plus one for the look. Works: all of tracker17's features behave the same, and the full test suite passes. Simple to set up: from a fresh copy, three commands or fewer and ten minutes or less to a tracker open in the browser, with no account or key. Simple to read: the owner reads the code cold, judges it simple, and traces one feature from the definition to its code and tests. Shows the design: the owner uses it and judges that it shows what Claude design can do, with depth, 3D, motion and effects as the design system describes, while it still meets the instance's limits on accessibility, reduced motion and a pause control for motion. *(the session's suggestion, accepted by the owner as shown)*

### 1.7 Does it handle people's personal data?
- **Why it matters:** PRD: Data & Privacy
- **Reasoning / what would settle it:** Asked of the owner in the project-setup interview; answered there.
- **Answer:** Yes. Same as tracker17: it holds only the names the operator types in (the assignee list, the operator's own name, comment authors). None of it leaves the machine. *(the session's suggestion, accepted by the owner as shown)*

### 1.8 Does it rely on other services - a login, payments, an API?
- **Why it matters:** PRD: Dependencies / Integrations
- **Reasoning / what would settle it:** Asked of the owner in the project-setup interview; answered there.
- **Answer:** No. Same as tracker17: no outside service and no network. The design system says to load its three fonts (Unbounded, Manrope, JetBrains Mono) from Google Fonts; under this answer the fonts ship with the product instead. *(the session's suggestion, accepted by the owner as shown)*

### 1.9 Where will people use it?
- **Why it matters:** PRD: UX Notes
- **Reasoning / what would settle it:** Asked of the owner in the project-setup interview; answered there.
- **Answer:** Web: in a desktop browser on the machine it runs on, like tracker17. *(the session's suggestion, accepted by the owner as shown)*

### 1.10 What did checking the design system against the instance's experience limits find?
- **Why it matters:** PRD: UX Notes, Risks — a conflict between the product's design source and the instance fence, raised at setup
- **Reasoning / what would settle it:** Asked of the owner in the project-setup interview; answered there.
- **Answer:** One conflict. The design system has five loops that never stop - the drifting background (Aurora), the swaying stage (Stage), the orbiting count tower (Tower), the pulse on critical tasks (TaskSlab) and the spinner on in-progress chips (StatusChip) - and no control to pause them. The instance's limit motion-can-pause (system/experience/visual_restrictions.md) requires one for motion that starts on its own, runs past five seconds and sits beside content. tracker18 adds a visible control that pauses motion; nothing in the design system rules that out. Everything else fits: depth, 3D and motion as the instance requires, reduced motion handled with fades and a still scene, every state also a word, input never blocked, 44px targets, and every colour pair the components use passes the contrast floor in both themes. Caution: flare, pulse and ion used as text on surface-3, and flare as text on void in the day theme, fall below 4.5:1; no component uses them that way. *(the session's suggestion, accepted by the owner as shown)*

## 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override

## 3. Directives — an external action the owner confirms as a gate

## 4. Raised from downstream — an item from a seat that did not write the PRD
