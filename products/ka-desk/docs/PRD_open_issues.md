# PRD open issues — ka-desk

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
- **Answer:** ka-desk is the app an owner runs KensaiApp from. It opens on one project and shows, as the journey stands on disk and without a reload, what waits on the owner, what is running, where the project stands and what comes next. It lets the owner make every journey move from that screen. It is the first part of a bigger app for KensaiApp; the journey is where it starts. *(the session's suggestion, edited by the owner)*

### 1.2 Who is it for?
- **Why it matters:** PRD: Target Users
- **Reasoning / what would settle it:** Asked of the owner in the project-setup interview; answered there.
- **Answer:** The owner of one or more KensaiApp instances. Someone who spends most of their time inside one project, makes new projects less often and new instances even less, and moves between several projects (tracker18, ka-reader, kasanari, the projects in the development instance). *(the session's suggestion, accepted by the owner as shown)*

### 1.3 What's painful for them today that this removes?
- **Why it matters:** PRD: Problem Statement, Why This
- **Reasoning / what would settle it:** Asked of the owner in the project-setup interview; answered there.
- **Answer:** Today I use `kensaiapp-panel` and terminal for actions. 
ka-desk will help me manage the journeys more easly.

### 1.4 What are the 3–5 main things they'll do with it?
- **Why it matters:** PRD: Key Use Cases, Core Features
- **Reasoning / what would settle it:** Asked of the owner in the project-setup interview; answered there.
- **Answer:** 1. See what waits on them (a step that stopped with a question, or a choice only they make) and answer it. 2. Watch the change in flight and the step it is on, as it runs. 3. See where the project stands: the finish line, the open station and the seed being worked, with its stations. 4. Make any journey move from the screen: pick a seed, open a station, start or stop a walk, and see which role ran it. 5. Switch between projects across their instances. *(the session's suggestion, accepted by the owner as shown)*

### 1.5 What is it deliberately *not*?
- **Why it matters:** PRD: Out of Scope
- **Reasoning / what would settle it:** Asked of the owner in the project-setup interview; answered there.
- **Answer:** Not a visual editor for the steps, because programs decide which step runs next. Not a document reader: it shows a file's path. It has no database and no user accounts, and it never writes inside a journey folder itself. The first cut does not create instances or projects, has no whole-instance view, has no door for bringing in an existing app, and serves one user. *(the session's suggestion, accepted by the owner as shown)*

### 1.6 How will you know it's working?
- **Why it matters:** PRD: Goals, Success Metrics
- **Reasoning / what would settle it:** Asked of the owner in the project-setup interview; answered there.
- **Answer:** I run my projects from ka-desk instead of the panel and the terminal. A change on disk shows up on the screen within a couple of seconds without a reload, and what waits on me is the first thing I see. Every journey move I make there is done by the role that owns it, and the screen says which role that was. It stays readable for a small project like tracker18 and for the largest one in the development instance (28 seeds waiting, 79 stations in the trail). *(the session's suggestion, accepted by the owner as shown)*

### 1.7 Does it handle people's personal data?
- **Why it matters:** PRD: Data & Privacy
- **Reasoning / what would settle it:** Asked of the owner in the project-setup interview; answered there.
- **Answer:** No *(the session's suggestion, accepted by the owner as shown)*

### 1.8 Does it rely on other services — a login, payments, an API?
- **Why it matters:** PRD: Dependencies / Integrations
- **Reasoning / what would settle it:** Asked of the owner in the project-setup interview; answered there.
- **Answer:** Yes. The kensaiapp-journey server, and only that, for reading the journey, following a running change and asking for every journey move. Google Fonts for the two typefaces, with fallback fonts when there's no network. *(the session's suggestion, edited by the owner)*

### 1.9 Where will people use it?
- **Why it matters:** PRD: UX Notes
- **Reasoning / what would settle it:** Asked of the owner in the project-setup interview; answered there.
- **Answer:** Desktop / terminal *(the session's suggestion, accepted by the owner as shown)*

## 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override

## 3. Directives — an external action the owner confirms as a gate

## 4. Raised from downstream — an item from a seat that did not write the PRD
