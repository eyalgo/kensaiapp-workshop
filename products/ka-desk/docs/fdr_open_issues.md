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

### 1.1 Two inputs carry no settled status: the finish line and the brief
- **Why it matters:** The finish line, `system/projects/ka-desk/finish_line.md`, has no `Status:` line, so the run cannot read from it whether it is settled. Its own text says its second round settled it (`system/projects/ka-desk/trail/finish_line/cycle-2.md`). The brief reads "Status: Proposed. The owner has not ratified this document as a whole." The FDR takes the finish line as its scope boundary, in R-31, R-73 and OOS-11. It takes the brief only where the PRD already does, plus PD-1 and RN-9 and RN-10. The `Inputs read:` line records both states as found. My reading: treat the finish line as settled, and the brief's proposals as binding only where the PRD or your answers took them. If either reading is wrong, the rules named above move.
- **Answer:**

### 1.2 The card's first `Source material:` entry names a path that does not exist from the instance root
- **Why it matters:** The project card, `system/projects/ka-desk/project.md`, names "docs/PRD_open_issues.md until the first PRD run folds it, docs/trail/prd/cycle-1.md after". A relative entry resolves from the instance root, and neither path exists there. The file it means is `products/ka-desk/docs/trail/prd/cycle-1.md`, which the run read because it sits in the product's `docs/` folder. No rule moves on this. The card is not this seat's to edit, so the fix is the card's owner's: write the entry as `products/ka-desk/docs/trail/prd/cycle-1.md`. Answer "fixed" once the card is corrected, or tell me to read the entry as it stands.
- **Answer:**

### 1.3 What does the running screen's "Follow the run" control do?
- **Why it matters:** The approved look's running screen (`docs/proposals/2026-11-19_kensaiapp-management-app/material/reference/project-view-running.html`) carries a "Follow the run" button beside "Stop the walk". No document says what it does, so the FDR has no rule for it (RN-11). Three readings are possible. It could show the step the chain is on, which R-48 already does, so the control would add nothing. It could show the run's own output as it is written, which needs something the journey server does not give, and comes close to a document reader (OOS-2). Or it could be dropped from the look. If it is a feature, a rule joins "What is running now" and the PRD may need it first, because a new feature is the CPO's.
- **Answer:**

### 1.4 What tells ka-desk that a walk reading as running may have stopped?
- **Why it matters:** R-52 says that when the journey reads a walk as running and ka-desk cannot confirm a run is alive, the screen says the run may have stopped. The PRD states the behaviour and no test for it. The journey server reads the walk's state as written and does not check that a run is alive (PRD § Risks). So ka-desk needs a signal. Either the journey server reports whether a run is alive, which would join the PRD's gate. Or ka-desk shows "may have stopped" once the step the chain is on has not changed for a stated time, and that time is yours to set. Until this is answered, R-52 cannot be tested.
- **Answer:**

### 1.5 How is a move asked again after its run died without changing the disk?
- **Why it matters:** R-41 stops the same move being offered again while it is asked for and not yet shown done. R-42 says ka-desk never shows a move as failed. Together they leave a move whose run died stuck unoffered while ka-desk runs. R-43 frees it after a restart, because the asked state is not kept across one (PRD § Data & Privacy). The question is whether a restart is enough. One option is to let the owner clear the asked state by hand once a stated time has passed. Another is to have the journey server report a run's end. Your answer changes R-41 and R-43, and the asked-for example.
- **Answer:**

## 2. Choices to confirm — the Principal PM drafted a best-effort answer; confirm or override

### 2.1 The header's state words, and waiting wins over running
- **Drafted into the FDR:** R-11 and R-12, through `fdr_decisions.md` D-1. The header reads "<n> waiting on you" whenever anything waits, even during a walk. With nothing waiting it reads "Walk running" while a walk runs, and "Resting" in every other case, including a project with a seed picked and nothing running.
- **Rationale:** The PRD gives the three phrases and no rule between them. The waiting reference screen shows a change in flight under "1 waiting on you", so waiting wins. "Resting" for a project with a seed picked is not shown anywhere, so that part is my call (D-1).
- **If overridden:** R-11 changes, and so may R-12. The first two examples change. A fourth state word, for a seed picked with nothing running, would join the header's words.
- **Confirm or override:**

### 2.2 Several things that wait are listed stopped steps first
- **Drafted into the FDR:** R-21, through `fdr_decisions.md` D-2: stopped steps, then choices only you make, then definition documents.
- **Rationale:** No input orders them. This follows the PRD's own order for the three kinds, and puts first what holds a change in flight (D-2).
- **If overridden:** R-21 changes, and R-88's first keyboard stop follows the new first entry.
- **Confirm or override:**

### 2.3 The role a move names comes from the journey server
- **Drafted into the FDR:** R-34, through `fdr_decisions.md` D-3. The role on a move's label, and the role named after it, are the ones the journey server reports.
- **Rationale:** The PRD says ka-desk holds no second copy of the journey's rules, and which role owns which move is one of them. The PRD's gate does not list this, so the server may not give it today. If it does not, it joins the gate in the PRD, which is the CPO's to add (D-3).
- **If overridden:** If ka-desk may hold the move-to-role list itself, R-34 is dropped and PD-1 gains a stated exception. R-33 and R-45 are unchanged.
- **Confirm or override:**

### 2.4 One press asks for a move, with no confirmation step
- **Drafted into the FDR:** R-37, through `fdr_decisions.md` D-4. This includes "Stop the walk".
- **Rationale:** No input asks for one, and the PRD says making the next move must feel effortless. A move is already guarded: it is offered only when the journey can take it, and never twice while asked for (D-4).
- **If overridden:** R-37 names the moves that ask first, such as stopping a walk or dropping a seed. A new example shows the confirmation, and R-86's keyboard rule covers it.
- **Confirm or override:**

### 2.5 A move that needs more than a press asks for it on the screen
- **Drafted into the FDR:** R-38, through `fdr_decisions.md` D-5. Where the journey server says a move needs something from you, such as a reason for dropping a seed, ka-desk asks for it before it asks for the move.
- **Rationale:** The PRD asks for every move, and some moves take input. Taking what a move needs from the server keeps ka-desk free of a second copy of the journey's rules (D-5).
- **If overridden:** If such moves are left out of ka-desk, R-32 narrows to the moves that need only a press. A new out-of-scope entry names the rest, and those stay terminal work under the finish line.
- **Confirm or override:**

### 2.6 A choice only you make is answered like a question
- **Drafted into the FDR:** R-23, through `fdr_decisions.md` D-6. You write the answer on the screen, and the journey server carries it to the role whose move ended in the choice.
- **Rationale:** The PRD counts such a choice as waiting on you, and its first use case is to answer what waits. Its feature *Answering in the app* describes only a question (D-6).
- **If overridden:** If a choice is only shown, with the path of the file where it is set out, R-23 is dropped. R-16 gains the path, and a new out-of-scope entry names answering a choice.
- **Confirm or override:**

### 2.7 The long lists open in one step and narrow by typed name
- **Drafted into the FDR:** R-9, through `fdr_decisions.md` D-7.
- **Rationale:** The PRD's bar says every seed and every trail entry "can be found by name" on the largest project. Scrolling 79 names meets "reachable" and is a weak reading of "found by name" (D-7).
- **If overridden:** R-9 changes to the reading you give, and the last example goes with it.
- **Confirm or override:**

### 2.8 The finish line is shown as its statement of done
- **Drafted into the FDR:** R-53, through `fdr_decisions.md` D-8: the statement of when the product is done, and not a list of its checks.
- **Rationale:** The PRD says the view shows the finish line and not which part. The reference screens add four named checks under the statement. A finish line file is free prose, and not every one names its checks in a form that can be listed (D-8).
- **If overridden:** R-53 adds the checks, and the journey server must give them, which joins the PRD's gate.
- **Confirm or override:**

### 2.9 The seeds not yet picked are never called "waiting"
- **Drafted into the FDR:** R-76, through `fdr_decisions.md` D-9. The reference screens' "5 seeds waiting" becomes, for example, "5 seeds not yet picked".
- **Rationale:** The PRD defines what waits on you, and the screen leads with it. One word for two things on one screen breaks that (RN-8, D-9).
- **If overridden:** R-76 is dropped, and RN-8 goes with it.
- **Confirm or override:**

### 2.10 A part the journey server does not give yet keeps its place and says so
- **Drafted into the FDR:** R-61, through `fdr_decisions.md` D-10.
- **Rationale:** The PRD's gate says those parts are not offered and the rest works without them. It does not say hidden or shown empty. The PRD's rule that an empty part keeps its place points to keeping it (D-10).
- **If overridden:** If such parts are hidden, R-61 says so, and R-2's five parts hold only once the server gives them all.
- **Confirm or override:**

### 2.11 A definition document's open questions are answered in the file, not in ka-desk
- **Drafted into the FDR:** R-31 and OOS-11. A waiting definition document's entry shows its name, how many items wait and its file's path, and offers no answer box.
- **Rationale:** The PRD's Core Features list exactly those three things for this kind of entry. The finish line reads the PRD the same way: you answer in a file and commit it in a terminal, because ka-desk shows only the file's path (§ Done is checked against the PRD as it stands when the four weeks start). The first PRD round's draft had suggested ka-desk would carry such answers too (`products/ka-desk/docs/trail/prd/cycle-2.md` § 2.3, its rationale). The PRD as settled does not say so.
- **If overridden:** OOS-11 is dropped. R-31 becomes a rule like R-22 to R-29 for definition documents, and the journey server must carry those answers, which joins the PRD's gate. The finish line counts one kind of terminal work fewer.
- **Confirm or override:**

### 2.12 Files are shown by their path and copied, never opened
- **Drafted into the FDR:** R-71, R-72 and R-73. Where a reference screen says "Read the halt report" or "Open the change request", ka-desk shows the path and copies it. It does not display the file, and it does not hand it to another app. "Open the trail" opens the full list of trail entries by name (R-9).
- **Rationale:** The PRD says ka-desk shows the path and lets you copy it, and does not display the document. The finish line counts opening such a file in an editor as something you do. The reference screens' words "Read" and "Open" suggest more, and a `Source material:` document never outranks the PRD (RN-7).
- **If overridden:** If ka-desk may hand a file to your editor, R-73 is dropped and a rule for that hand-off takes its place. The reference screens' labels can then stand.
- **Confirm or override:**

### 2.13 The 2-second figure belongs to the NFDR, and the pause control stays in the FDR
- **Drafted into the FDR:** R-56 states that the screen follows the disk with no reload, and names no time (RN-9). R-80 to R-83 state the pause control and the reduced-motion setting as behaviour.
- **Rationale:** A latency figure is something a behaviour-preserving change may move, so it is the NFDR's. The brief's table puts it there too. The pause control is something you press and see, so it is behaviour. The brief's table had put it in the NFDR as well, and I depart from that.
- **If overridden:** If the 2 seconds belong here, R-56 gains it and the measure the PRD's Live bar gives. If the pause control belongs to the NFDR, R-80 to R-83 move there.
- **Confirm or override:**

## 3. Raised from downstream — an item raised against the FDR after it settled

None.
