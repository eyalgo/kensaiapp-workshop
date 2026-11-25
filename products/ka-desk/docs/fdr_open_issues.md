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

### 1.1 The PRD changed under the settled FDR, and it is back at Draft with eight items unanswered
- **Why it matters:** the FDR settled on 2026-11-24 against the PRD's version 2. The PRD is now version
  3, at `Draft`, and `PRD_open_issues.md` holds seven choices to confirm (§§ 2.1 to 2.7) and one
  directive (§ 3.1), none answered. This run folded version 3 as it stands. That moved R-1 and PD-8, and
  added R-71 to R-75, R-79 to R-89, PD-9, PD-10 and OOS-12 to OOS-14. `fdr.md` RN-18 lists which FDR
  entry rests on which PRD item. An answer there that changes the PRD moves those entries on the next
  run of `product-fdr`. Until the PRD settles, this FDR cannot settle either. The architecture records
  cite the old R-1 for a start from a terminal (`nfdr.md`, the constraint on how ka-desk starts), so
  they follow this change too.
- **Answer:** <answer `PRD_open_issues.md`, re-run `product-prd`, then write "PRD settled" here>

### 1.2 Where does "how to get KensaiApp" point?
- **Why it matters:** R-85 and R-89 make the screen point to how to get KensaiApp, as the PRD says
  (PRD § Core Features, *Saying what is missing*; § UX Notes, *First use*). Neither the PRD nor the
  brief names where that is. This workshop reads its shared core from a host instance that is not
  public (`kensaiapp.md` § *What this is about*), so I cannot derive a public place to point to. A
  test of R-85 and R-89 can check that a pointer is shown, but not that it leads anywhere. Your answer
  goes into R-85 and R-89 and one example row. If no public place exists yet, the other way is that the
  screen names KensaiApp and says it is not yet public. That would be a change to the PRD, which I
  would raise there.
- **Answer:** <the owner fills this in>

## 2. Choices to confirm — the Principal PM drafted a best-effort answer; confirm or override

### 2.1 After a restart, what a started move shows in place of the time it was asked for
- **Drafted into the FDR:** R-93. When ka-desk opens and the journey server says a run for a move is
  still going, the screen shows how long ago that run started, where the server gives that time. Where
  it does not, the screen says the move was asked for before ka-desk opened, and shows no time.
- **Rationale:** R-45 shows how long ago a move was asked for. Your answer on § 3.1 of the last round
  keeps no record of a started move between runs (`trail/fdr/cycle-3.md` § 3.1), so after a restart
  ka-desk does not know when the move was asked for. Taking the run's start from the server keeps
  ka-desk with no memory of its own, as you asked. Recorded as `fdr_decisions.md` D-10.
- **If overridden:** only R-93, D-10 and RN-15 change. If the time is not wanted after a restart, R-93
  keeps only its second sentence. If the server must always give the time, the time joins the PRD's
  gate, which is the CPO's change, and I would raise it on `PRD_open_issues.md`.
- **Confirm or override:** <"confirm", or "override: <what to do instead>">

### 2.2 A folder you choose that holds no KensaiApp core
- **Drafted into the FDR:** R-83. When ka-desk cannot use the folder you chose as the instance's core,
  the screen says so and asks again.
- **Rationale:** the PRD says ka-desk asks you to choose the core when it cannot find it (PRD § Core
  Features, *Finding KensaiApp*), but not what happens when the folder you choose holds none. Taking
  the folder anyway would leave the instance with no journey server and no reason shown. Recorded as
  `fdr_decisions.md` D-11.
- **If overridden:** only R-83 and D-11 change. If a wrong folder should be kept and the instance
  marked as missing instead, R-83 says that, and R-11 gains a third reason an instance is marked
  missing.
- **Confirm or override:** <"confirm", or "override: <what to do instead>">

### 2.3 What counts as "something KensaiApp needs" is KensaiApp's to name
- **Drafted into the FDR:** R-87. The things KensaiApp needs to run are the ones KensaiApp itself
  names as needed. The screen names each missing one by KensaiApp's name for it. The FDR keeps no list.
- **Rationale:** the PRD's bar *Says what is missing* takes each thing KensaiApp needs away one at a
  time (PRD § Success Metrics), so the bar needs a list. The PRD gives none. A list written into this
  FDR would go stale when KensaiApp's needs change, and it would be a second copy of KensaiApp's own
  facts. Recorded as `fdr_decisions.md` D-12.
- **If overridden:** only R-87 and D-12 change. If you want the list in the FDR, R-87 becomes the list
  you give, and every change to KensaiApp's needs becomes a change to this FDR.
- **Confirm or override:** <"confirm", or "override: <what to do instead>">

### 2.4 While ka-desk stays open, a move whose run died stays marked as started
- **Drafted into the FDR:** OOS-11 and R-44, kept as you set them: while ka-desk stays open, a started
  move is not offered again until the disk shows it done, even when its run died. Only after ka-desk
  closes and opens again is the move offered, when the journey server says no run for it is going.
- **Rationale:** your answer in the first round said a started move stays marked until the disk shows
  it done, and a move whose run died is made again outside ka-desk (`trail/fdr/cycle-1.md` § 2.3).
  Your answer in this round makes the server say whether a run is going, and ka-desk keep no mark
  across a restart (`trail/fdr/cycle-3.md` § 3.1). Together, the two now differ: a dead move is
  offered again after a restart, and never in the same run of ka-desk. I kept the first answer for an
  open ka-desk, because a settled rule changes only on your word.
- **If overridden:** if a move should be offered again as soon as the server says no run for it is
  going, R-44 ends there, OOS-11 drops "while ka-desk stays open", and the example row for a dead
  move while ka-desk stays open changes. R-92 already makes the server's word available.
- **Confirm or override:** <"confirm", or "override: offer the move again once the server says no run for it is going">

## 3. Raised from downstream — an item raised against the FDR after it settled

None.
