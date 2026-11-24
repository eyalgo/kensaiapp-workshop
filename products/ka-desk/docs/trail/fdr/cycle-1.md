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

---

## 1. Open issues — behavioural questions with no answer yet

None. Every gap the run found has a drafted answer below.

## 2. Choices to confirm — the Principal PM drafted a best-effort answer; confirm or override

### 2.1 A part ka-desk cannot read yet says so, instead of looking empty
- **Drafted into the FDR:** R-21. A part of the project view that the journey server does not give yet
  keeps its place and says "cannot be shown yet". It never shows the words for an empty part, such as
  "Nothing waits on you".
- **Rationale:** today the server does not give the seeds not yet picked, the finish line or what waits
  on you (PRD § Gates & External Dependencies). If those parts showed as empty, the screen would tell
  you nothing waits when it simply cannot tell. That breaks the PRD's goal that the screen tells the
  truth about the disk. Recorded as `fdr_decisions.md` D-3.
- **If overridden:** if such parts are hidden instead, R-21 changes to "is not shown", the order in R-15
  holds only for the parts shown, and the example row for R-21 changes. R-20 is unchanged.
- **Confirm or override:** confirm (owner's answer)

### 2.2 When several things wait, which comes first
- **Drafted into the FDR:** R-32. Stopped questions first, then choices only you make, then definition
  documents with open questions. Within one kind, the oldest first.
- **Rationale:** the PRD names the three kinds and puts what waits first, but does not order them. A
  stopped question holds a running walk still, a choice holds the route, and a document holds nothing
  that is running. So the draft puts what blocks running work first. Recorded as D-4.
- **If overridden:** only R-32 and the first example row change. R-31 still puts the first waiting item
  at the top.
- **Confirm or override:** confirm (owner's answer)

### 2.3 How a move whose run died is offered again
- **Drafted into the FDR:** R-46. You can clear the "started" mark on a move the disk does not yet show
  done. Clearing it offers the move again, if the server says the journey can take it.
- **Rationale:** the PRD says a started move is not offered again until the disk shows it, so one press
  cannot start two runs. It also says the server cannot report that a run failed (PRD § UX Notes, *A
  move was asked for*). Together, a move whose run died would never be offered again. Clearing by hand
  keeps the one-press guard, and the elapsed time R-45 shows is what tells you to clear it. Recorded as
  D-5.
- **If overridden:** if the mark should clear by itself after a set time, R-46 names that time instead,
  and R-44's guard ends at it. If it should never clear, R-46 goes, and a dead move needs a terminal.
- **Confirm or override:** override: no clearing. A started move stays marked until the disk shows it done. Clearing by hand is not needed now (YAGNI), so R-46 goes. A move whose run died is made again outside ka-desk. (owner's answer)

### 2.4 When a walk that reads as running "may have stopped"
- **Drafted into the FDR:** R-52. A running walk shows how long ago its state on disk last changed.
  After 30 minutes with no change, the screen says the run may have stopped.
- **Rationale:** the PRD says the screen does not keep claiming a run it cannot confirm, but names no
  signal (PRD § UX Notes). The server reads the walk's state as written and does not check that the
  run is alive (PRD § Risks). So the time since the last change is the one signal ka-desk has. The 30
  minutes is my proposal, from no source. Recorded as D-6.
- **If overridden:** only the number in R-52 and its example row change. If you want no time at all,
  R-52 keeps the elapsed time and drops the "may have stopped" line.
- **Confirm or override:** override: no timer. A walk shows as gone, and waiting on the owner, exactly when KensaiApp's own check finds none of its launches alive, the check the panel's board already makes. The journey server must give that check; until it does, this part is not offered, like the server's other gaps. (owner's answer)

### 2.5 How you act on a waiting choice, and on a waiting document
- **Drafted into the FDR:** R-33 and OOS-9. A waiting choice, such as the answer to a finished seed, is
  shown with the move that makes it, where the server offers one. A waiting definition document shows
  its path, and you answer it in its file, outside ka-desk.
- **Rationale:** the PRD lets you answer a stopped step's question on the screen (§ *Answering in the
  app*). For a waiting document it says ka-desk shows which document, how many items and the path (§
  *What waits on the owner*), and ka-desk is not a document reader. For a waiting choice it says
  nothing. Making it through its move keeps every journey move going through its owner. Recorded as
  D-7.
- **If overridden:** if documents should also be answered in the app, OOS-9 goes, R-34 to R-38 widen to
  them, and the PRD needs a change by the CPO (the seat that owns the PRD). If a choice should be typed
  as an answer, R-33 moves under the answering rules.
- **Confirm or override:** confirm. Focus on the journey; additions come later. (owner's answer)

### 2.6 Where the switcher gets each instance's projects
- **Drafted into the FDR:** R-6. The project list comes from the journey server. Until the server gives
  one, the switcher shows each instance with a note that its projects cannot be listed yet.
- **Rationale:** the PRD makes the server the one way in (PRD § Assumptions). But the server gives no
  list of an instance's projects (its description of its tools, checked 2026-11-24), and the PRD's gate
  does not name one. With this draft, switching project waits on the server like the other gaps.
  Recorded as D-8.
- **If overridden:** if ka-desk should list the project folders of an instance itself, R-6 says so and
  switching works now. That reads the instance's files outside the server, so PD-1 gains that one
  exception. Either way, if you confirm, the PRD's gate should gain the project list. That is the CPO's
  change, not this document's.
- **Confirm or override:** confirm (owner's answer)

### 2.7 Controls in the approved look that open a document
- **Drafted into the FDR:** R-53 and R-54. The reference screens show "Read the halt report", "Open the
  change request", "Open the trail" and "Follow the run". In ka-desk, a control next to a file shows and
  copies its path, and never opens the file.
- **Rationale:** the PRD says ka-desk shows a file's path and is not a document reader (PRD § Core
  Features, *Paths, not documents*; § Out of Scope). Where the PRD and the source material disagree, the
  PRD wins. "Open the trail" can still mean showing the trail's entries in the view, as R-19 does.
  Recorded as FDR Review Note RN-8.
- **If overridden:** if those controls should open the file in another program, R-53 says which, R-54
  narrows to "inside ka-desk", and OOS-2 is unchanged.
- **Confirm or override:** confirm (owner's answer)

## 3. Raised from downstream — an item raised against the FDR after it settled

None.
