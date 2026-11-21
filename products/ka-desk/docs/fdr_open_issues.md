# FDR open issues — ka-desk

> Companion to `fdr.md`. The Principal PM authored the FDR non-interactively. This file holds what the
> run could not settle from its inputs: the PRD, the project's finish line and the documents the
> project card's `Source material:` line names. ka-desk has no SRS and no SDD. A choice that none of
> those inputs states stays here for you to confirm, even when the run has written it into the
> decisions document, `fdr_decisions.md`.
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

This run followed your direction of 2026-11-21, "The design should come from the material." Where the
reference screens show a behaviour the PRD leaves open, the FDR takes it from the screens. Where the
screens and the PRD disagree, the FDR follows the PRD, and items 2.12 to 2.15 below put each
disagreement to you.

---

## 1. Open issues — behavioural questions with no answer yet

### 1.1 The card's path to your interview answers does not resolve
- **Why it matters:** The card's `Source material:` line names the entry as "the owner's answers to the project-setup interview, 2026-11-21 — docs/PRD_open_issues.md until the first PRD run folds it, docs/trail/prd/cycle-1.md after". Read from the instance root, as the card's paths are, neither `docs/PRD_open_issues.md` nor `docs/trail/prd/cycle-1.md` exists. This run read the answers at `products/ka-desk/docs/trail/prd/cycle-1.md`, which the PRD itself cites, and no rule changed for it. The next run that reads the card, for the ADR and the NFDR, meets the same broken path. My reading: the card should say `products/ka-desk/docs/trail/prd/cycle-1.md`. Correcting the card is outside this run, which writes only the FDR's own files.
- **Answer:**

### 1.2 What tells ka-desk that a walk read as running may have stopped
- **Why it matters:** R-37 says the screen stops claiming a run it cannot confirm, and states that the run may have stopped. That follows the PRD (§ UX Notes, *A walk reads as running but nothing is running*). The PRD also says the journey server reads the walk's state as written and does not check that a run is alive (§ Risks). So nothing named in any document tells ka-desk when to switch to "may have stopped", and R-37 cannot be tested until something does. Two readings: the journey server is asked to say whether a walk's run is alive, which adds an item to the PRD's gate; or ka-desk switches after the walk's state has not changed for some length of time, which needs that length from you. I lean to the first, because the PRD keeps the journey's rules out of ka-desk (PD-2). Either answer is a change to the PRD as well, so the CPO folds it there.
- **Answer:**

## 2. Choices to confirm — the Principal PM drafted a best-effort answer; confirm or override

### 2.1 The header says "Resting" whenever nothing waits and no walk runs
- **Drafted into the FDR:** R-14, recorded as D-1. "Resting" also covers a project with a seed picked or a station open, when no walk runs.
- **Rationale:** The reference screens give three header words for three states. No screen and no PRD line covers a seed picked with no walk running. "Resting" is the nearest of the three, because nothing moves and nothing waits. D-1 records it.
- **If overridden:** A fourth header word is added to R-14 for that state, and the third example row's header changes only where a seed is picked.
- **Confirm or override:**

### 2.2 Asking the PM to pick names no seed, and a seed row shows its path
- **Drafted into the FDR:** R-53 and R-44, recorded as D-2. The owner asks the PM to pick, and the PM chooses which seed. Choosing a seed in the list shows its path, and does not pick it.
- **Rationale:** The PRD's use case says "The owner asks the PM to pick one", and the resting screen's button names no seed. The screens draw each seed as a button but say nothing about what it does. Showing its path is the one use that adds no new move. D-2 records it.
- **If overridden:** If you want to name the seed, R-53 becomes "the ask names the seed the owner chose", R-44 becomes a move ("Ask the PM to pick this seed"), and the journey server must accept a named seed, which joins the PRD's gate.
- **Confirm or override:**

### 2.3 A move that never lands can be asked for again after a restart
- **Drafted into the FDR:** R-57, recorded as D-3. A move asked for is withheld until the disk shows it done, until it is refused, or until ka-desk is started again.
- **Rationale:** The PRD withholds the same move "until then", so one press cannot start two runs. It says nothing about a run that dies, which would leave the move withheld for good. A restart clears the record of the ask, because ka-desk keeps nothing else between starts. D-3 records it.
- **If overridden:** You may want an "Ask again" control after some time instead. R-57 then gains that control and its condition, and a new example row shows it.
- **Confirm or override:**

### 2.4 Stopping a walk asks you to confirm once
- **Drafted into the FDR:** R-59, recorded as D-4.
- **Rationale:** No document says whether a stop is confirmed. A stop ends a run in the middle of a change, and every other move starts work instead. D-4 records it.
- **If overridden:** R-59 is removed, and "Stop the walk" acts on one press like every other move.
- **Confirm or override:**

### 2.5 A path is shown exactly as on disk, Japanese folder names included
- **Drafted into the FDR:** R-77 and the exception in R-79, recorded as D-5. A path is shown and copied in full, exactly as it stands on disk.
- **Rationale:** The finish line treats opening a file at a path ka-desk gave as part of the design, so the path must open the file. The journey's folders carry Japanese names on disk, so a path rewritten into plain words would open nothing. D-5 records it.
- **If overridden:** If paths must not show the Japanese names, R-79 loses its exception. ka-desk then needs a second way to hand the owner a file, which the PRD does not name.
- **Confirm or override:**

### 2.6 A waiting definition document is answered in its file, not in ka-desk
- **Drafted into the FDR:** R-20 and OOS-7, recorded as D-7. ka-desk shows the document, the count and the path, and offers no answer for it.
- **Rationale:** The PRD states only what is shown for a waiting document. The finish line reads it the same way, and names answering a document's open questions as terminal work left by this version. The CPO's draft in the PRD's second round had said ka-desk would carry those answers too (`products/ka-desk/docs/trail/prd/cycle-2.md` § 2.3), so the two readings both have ground. D-7 records it.
- **If overridden:** R-20 and OOS-7 are removed. R-24 to R-31 then also cover a document's items, and the journey server must carry an answer into a definition document, which joins the PRD's gate. The finish line's list of terminal work shrinks by one.
- **Confirm or override:**

### 2.7 Dropped seeds are counted apart from the trail
- **Drafted into the FDR:** R-47, recorded as D-8. They are labelled "dropped" and reachable by name.
- **Rationale:** The reference screens' trail summary ends "· 1 dropped". The PRD's trail is what was finished, and a dropped seed was not. Counting them apart keeps what the screens show. D-8 records it.
- **If overridden:** Either R-47 is removed and dropped seeds are not shown, or they join the trail's count, and the PRD's word "trail" is widened by the CPO.
- **Confirm or override:**

### 2.8 Adding a folder that is not an instance is refused
- **Drafted into the FDR:** R-71, recorded as D-9.
- **Rationale:** The PRD says how a listed instance that "is not an instance" is shown, but not what happens when such a folder is first chosen. ka-desk holds no rules about what an instance is, so the journey server decides. D-9 records it.
- **If overridden:** The folder is added and shown as missing at once, under R-72, and R-71 is removed.
- **Confirm or override:**

### 2.9 The pause control starts off on each start
- **Drafted into the FDR:** R-67, recorded as D-10. ka-desk keeps only the instances and the last project between starts.
- **Rationale:** The PRD lists those two as what ka-desk keeps, as one local setting. The operating system's reduced-motion setting covers an owner who wants motion off every time. D-10 records it.
- **If overridden:** R-67 adds the pause control's state to what is kept, and the PRD's *Data & Privacy* list gains it, which the CPO folds.
- **Confirm or override:**

### 2.10 No "Follow the run" view
- **Drafted into the FDR:** OOS-8, recorded as D-11. The running screen's "Follow the run" button is not built.
- **Rationale:** This is a disagreement between the running screen and the PRD. The PRD says the journey server does not follow the run, and that ka-desk is not a document reader. A view of a run's output needs both, so the FDR follows the PRD. D-11 records it.
- **If overridden:** A rule is added for what "Follow the run" shows, and OOS-8 is removed. If it shows a run's output, the PRD's *Out of Scope* changes and the journey server must give that output, which joins the gate.
- **Confirm or override:**

### 2.11 The finish line part shows the conditions it is reached by
- **Drafted into the FDR:** R-42, recorded as D-12. Where the journey server gives the names of the finish line's conditions, they are shown beside its statement.
- **Rationale:** The reference screens show four short names under the finish line's statement. The PRD names only "the finish line". The server's gate today lists the finish line but not its conditions. D-12 records it.
- **If overridden:** R-42 is removed, and the finish line part shows its statement only.
- **Confirm or override:**

### 2.12 Every part keeps its place, though two screens leave parts out
- **Drafted into the FDR:** R-3 and R-4, with review note RN-2. Every one of the five parts is on the screen in every state.
- **Rationale:** This is a disagreement between the material and the PRD. The waiting and resting screens have no running part, and the resting screen has no "Nothing waits on you". The PRD says "A part with nothing in it keeps its place and says so", so the PRD's reading is drafted.
- **If overridden:** R-3 is narrowed to the parts that hold something, R-4 keeps only the waiting part's "Nothing waits on you", and the third example row changes.
- **Confirm or override:**

### 2.13 The screens' "Read" and "Open" buttons become paths
- **Drafted into the FDR:** R-75 and R-76, with review note RN-3. "Read the halt report" and "Open the change request" become a path the owner copies. "Open the trail" opens the full list of the trail by name, inside ka-desk.
- **Rationale:** This is a disagreement between the material and the PRD. The PRD says ka-desk shows a file's path and is not a document reader, so the PRD's reading is drafted. A button may still be worded "Copy the halt report's path"; that wording is the look's.
- **If overridden:** If ka-desk should open a file in the computer's own editor, R-75 gains that, and the PRD's *Paths, not documents* changes, which the CPO folds.
- **Confirm or override:**

### 2.14 Seeds not yet picked are never called "waiting"
- **Drafted into the FDR:** R-80, with review note RN-4. The scene's label "5 seeds waiting" becomes a count of seeds not yet picked.
- **Rationale:** This is a disagreement between the material and the PRD. The PRD gives "waits on the owner" one meaning, and the screen's most important word would otherwise mean two things.
- **If overridden:** R-80 is removed, and the seeds part may be labelled "waiting".
- **Confirm or override:**

### 2.15 The pick and the opening of a station are two moves
- **Drafted into the FDR:** R-60, with review note RN-5.
- **Rationale:** This is a disagreement between the material and the PRD. The resting screen says "The PM runs the pick and opens its first station." The PRD lists picking a seed and opening a station as separate moves, so the PRD's reading is drafted.
- **If overridden:** R-60 becomes "the pick also opens the picked seed's first station", and the journey server must carry both as one move, which joins the gate.
- **Confirm or override:**

## 3. Raised from downstream — an item raised against the FDR after it settled

None.
