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

None. Every question your interview answers left open has a drafted answer below.

## 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override

### 2.1 The order things stand in on the project view
- **Drafted into the PRD:** Core Features, *The project view*: what waits on you, then what is
  running, then where the project stands, then the seeds not yet picked, then the trail.
- **Rationale:** You confirmed that what waits comes first (your interview, 1.6). The rest of the
  order is the brief's proposal, and no ruling of yours stands behind it yet. It matches the three
  reference screens.
- **Confirm or override:** confirm, with one addition. A part with nothing in it keeps its place and says so, as "Nothing waits on you" does on the running screen. At the largest size, the seeds not yet picked and the trail are shown in short form, with every entry still reachable by name, so they never push the first three parts off the screen. The order also has a ruling of yours behind it after all: the look you approved on 2026-11-19 shows it on all three reference screens. (Reasoning: `trail/prd/self_answer-1.md` § 2.1.)

### 2.2 What counts as "waiting on you"
- **Drafted into the PRD:** Core Features, *What waits on the owner*: a step that stopped with a
  question; a move that ended in a choice only you make, such as the answer to a finished seed; and
  a definition document of the project whose open questions wait for your answers, like this file.
- **Rationale:** You named the first two (your interview, 1.4). I added the third, because a file
  like this one waits on you exactly as a stopped step does, and today nothing shows it to you.
- **Confirm or override:** confirm, with additions. The third kind counts only while the document's open-questions file exists beside it and holds at least one item with no answer yet. ka-desk shows which document it is, how many items wait and the file's path. The entry leaves the list when the file's items are answered or the file is gone. The journey server gives none of this yet, so it joins what 3.1 asks of the server. (Reasoning: `trail/prd/self_answer-1.md` § 2.2.)

### 2.3 You answer a waiting question in the app itself
- **Drafted into the PRD:** Core Features, *Answering in the app*: you read the question and write
  the answer on the screen, and the answer reaches the step that asked.
- **Rationale:** You said "see what waits on them … and answer it" (your interview, 1.4), and the
  waiting reference screen has an "Answer" button. But ka-desk is not a document reader and never
  writes inside a journey folder (1.5). So the answer has to travel through the journey server to
  the role that asked, never be written by ka-desk into a file. The other reading is that ka-desk
  only shows the question and where to answer it; I think that falls short of what you asked for.
  For a definition document like this one, "answering in the app" means ka-desk would carry your
  answer to it the same way.
- **Confirm or override:** confirm, with additions. An answer is offered only while the question still stands on disk. Once sent, the screen shows it as sent to the role that asked, and shows it as taken only when the disk shows it taken. If the question was answered somewhere else in the meantime, or the role refuses the answer, the screen says so and keeps what the owner wrote, so nothing typed is lost. While the journey server cannot be reached, no answer is offered. (Reasoning: `trail/prd/self_answer-1.md` § 2.3.)

### 2.4 "Within a couple of seconds" means 2 seconds
- **Drafted into the PRD:** Success Metrics, *Live*: a change on disk appears within 2 seconds, with
  no reload, every time it is checked.
- **Rationale:** You said "within a couple of seconds" (1.6); a bar needs a number. 2 is the brief's
  proposal and the plainest reading of your words. The panel today takes up to 15 seconds.
- **Confirm or override:** confirm, with one addition. The 2 seconds run from the moment a journey file changes on disk to the moment the screen shows the change, and the bar holds on the largest project (28 seeds not yet picked, 79 stations in the trail) as well as on tracker18. (Reasoning: `trail/prd/self_answer-1.md` § 2.4.)

### 2.5 When the bars are read, and the two bars I added
- **Drafted into the PRD:** Success Metrics: every bar is read at the first release and again four
  weeks after it. *Used instead of the panel and terminal* is met when, for those four weeks, you
  make every journey move on your active projects from ka-desk and open neither the panel nor a
  terminal for a journey. *Never ahead of the disk*: zero cases of the screen showing a move as done
  before the journey on disk shows it.
- **Rationale:** Your goal "I run my projects from ka-desk" has no date, so it could never fail
  (1.6). Four weeks is long enough to cover several walks on more than one project. The second bar
  follows from the journey server: it reports that it started a run, not that the move landed.
- **Confirm or override:** confirm, with one addition. The four weeks start at the first release that meets this PRD, which comes after the journey-server work in 3.1: before it, some moves cannot be made from ka-desk at all, and the bar would fail for that reason alone. Each time the owner leaves ka-desk to make a journey move or to see a journey, the move or the view is noted, so a missed bar says what was missing. (Reasoning: `trail/prd/self_answer-1.md` § 2.5.)

### 2.6 The limits on motion
- **Drafted into the PRD:** UX Notes, *Motion is part of the product*: a change of state is shown as
  a movement, never a silent redraw; the most prominent moving thing is what waits on you; the pause
  control and the operating system's reduced-motion setting stop all of it.
- **Rationale:** The approved look carries the pause control and "motion points at what waits"
  (its rules 4 and 5). "Never a silent redraw" is only the brief's proposal.
- **Confirm or override:** confirm, with one addition. When motion is stopped, by the pause control or by the reduced-motion setting, a change of state is still marked, without movement and with its word beside it, so stopping motion never makes a change silent. (Reasoning: `trail/prd/self_answer-1.md` § 2.6.)

### 2.7 What the screen shows when things go wrong
- **Drafted into the PRD:** UX Notes, *The states the owner lands in*: after a move is asked for, the
  screen says it was started and by which role, and shows it done only when the disk shows it; a
  refused move is shown plainly with its reason; when the journey server cannot be reached, the last
  reading stays visible and marked as old, and no move is offered; a walk that reads as running but
  may have stopped is not shown as surely running; a project with no journey says so.
- **Rationale:** No input covers these states, and the screen must land somewhere in each. Each one
  follows from how the journey server answers: it starts runs without waiting for them, and reads a
  walk's state without checking that the run is alive.
- **Confirm or override:** confirm, with two additions. While a move is started and not yet shown on disk, the same move is not offered again, so one press cannot start two runs. And the screen shows how long ago the move was asked for, because the journey server does not follow the run and cannot report that it failed. (Reasoning: `trail/prd/self_answer-1.md` § 2.7.)

### 2.8 Where it runs, how it starts, and who it is offered to
- **Drafted into the PRD:** Scope (In) and Out of Scope: it runs on your own computer, in a window
  of its own, for you alone; it starts with one command; it is run from this workshop's code and is
  not published as a package or sold. Assumptions: it adds no running cost of its own and earns
  nothing.
- **Rationale:** You said "Desktop" (1.9) and chose the Rust-core-and-desktop-shell shape in the
  brief. The brief leaves open whether the first release has its own window or runs in a browser
  tab; I drafted its own window because that is the shape you chose. "One command" is the brief's
  proposal, taken from LoopForge. The rest is my reading of a workshop product made for its owner.
- **Confirm or override:** confirm. The real ground for "a window of its own" is your answer "Desktop" (1.9) together with the shape you chose, and it settles the brief's open question about the first release at the product level. How that window is built stays the architecture record's. The one command is run from a terminal, which is what "terminal" in your answer 1.9 covers. (Reasoning: `trail/prd/self_answer-1.md` § 2.8.)

### 2.9 What it remembers on your computer, and copying a path
- **Drafted into the PRD:** Core Features and Data & Privacy: ka-desk keeps the list of your
  instances and the project last open, on your computer, and opens there next time. Where it shows a
  file's path, you can copy it.
- **Rationale:** To switch between instances (1.4) it has to know where they are, and nothing names
  them for it. This is one local setting, not a database (1.5). Copying the path is the least that
  makes "it shows a file's path" useful.
- **Confirm or override:** confirm, with additions. On first use the list is empty, and the owner adds an instance by choosing its folder; adding one to the list is not creating an instance. An instance whose folder is gone, or is not an instance, stays in the list marked as missing until the owner removes it. If the project last open is gone, ka-desk opens on the list of projects instead. (Reasoning: `trail/prd/self_answer-1.md` § 2.9.)

### 2.10 A move is offered only when the journey can take it
- **Drafted into the PRD:** Core Features, *Every journey move from the screen*: a move is offered
  only when the journey's state allows it; for example, no "pick a seed" while a seed is picked.
- **Rationale:** You asked for every move (1.4). Offering one the journey cannot take would only
  produce a refusal.
- **Confirm or override:** override: a move is offered only when the journey server says the journey can take it now. ka-desk does not work this out from the journey's files itself, because it holds no second copy of the journey's rules (the brief § *The app is a Rust core with a web surface in a Tauri shell*). The server does not say this today, so it joins what 3.1 asks of the server, and until it does, this part waits on 3.1 like the others listed there. (Reasoning: `trail/prd/self_answer-1.md` § 2.10.)

### 2.11 Two exclusions I drew: no notifications, no use away from your computer
- **Drafted into the PRD:** Out of Scope: no notifications outside ka-desk's own window; no phone and
  no remote access.
- **Rationale:** No input mentions either. ka-desk puts what waits on you first only while you are
  looking at it, so a notification is the natural next ask. I left it out to keep the first version
  to one screen.
- **Confirm or override:** confirm. A stronger reason than keeping to one screen: KensaiApp already sends the owner a message when a launched run stops, so a run that stopped with a question already reaches them outside ka-desk, and a second channel is not needed in the first version. No remote access follows from the PRD's own rule that nothing about the owner's projects leaves the computer. (Reasoning: `trail/prd/self_answer-1.md` § 2.11.)

### 2.12 Everything can be done with the keyboard
- **Drafted into the PRD:** UX Notes, *Readable for everyone*: every move and every answer can be
  made with the keyboard alone.
- **Rationale:** The approved look covers colour and contrast but says nothing on the keyboard. An
  app you run all day should not need the mouse for its main actions.
- **Confirm or override:** confirm, with one addition. Where the keyboard is in focus is always visible, and the first stop is what waits on the owner, so the keyboard follows the same order as the screen. (Reasoning: `trail/prd/self_answer-1.md` § 2.12.)

### 2.13 The journey server exists now; the brief says it does not
- **Drafted into the PRD:** Dependencies: the journey server exists, and gives part of what the
  screen needs (the picked seed and its stations, the trail, the open stations, the steps a walk is
  waiting on, and the seed, station and change moves).
- **Rationale:** The brief (§ *The app is a Rust core with a web surface in a Tauri shell*) says the
  server "does not exist yet". It now does, in the shared core's `tools/kensaiapp_journey/`. I
  checked its own description of its tools. The PRD states it as it stands today.
- **Confirm or override:** confirm. Re-checked at the server's own description on 2026-11-21: it lists the two reading tools and the seed, station and change moves the PRD names, and nothing more. (Reasoning: `trail/prd/self_answer-1.md` § 2.13.)

## 3. Directives — an external action the owner confirms as a gate

### 3.1 The journey server gives the rest of what ka-desk needs
- **Asked for:** By the brief, § *What the app needs from the shared core*, need 2, which lists what
  the server must give the app. Checked against the server as it stands: it does not yet give the
  seeds not yet picked, the finish line, what waits on you (a stopped step's question, a choice
  only you make), a way to start or stop a walk, or a way to carry an answer to the step that asked.
- **Who performs it:** You, in KensaiApp's development instance, where the shared core is built.
  This project cannot change the server.
- **What it gates:** Those parts of the project view, and the moves to start or stop a walk and to
  answer, before the first release can meet the PRD. The rest of the screen does not wait on it.
- **Confirm or override:** confirm, with two additions to what the server must give: whether each move can be taken now (2.10), and the definition documents whose open questions wait on the owner (2.2). Re-checked at the server's own description on 2026-11-21: every gap this item lists is still there. Whether and when the work is done stays the owner's, under "Performed?". (Reasoning: `trail/prd/self_answer-1.md` § 3.1.)
- **Performed?** not yet

## 4. Raised from downstream — an item from a seat that did not write the PRD
