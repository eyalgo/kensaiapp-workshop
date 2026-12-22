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

> **No producing run wrote this file.** A `companion-self-answer` run opened it on 2026-12-03, while
> it answered the SRS's open-issues file (`products/ka-desk/docs/SRS_open_issues.md`). Item 2.1 here
> carries that file's item 1.1, which asks a question only the PRD can settle. Item 2.2 is a change
> the run found while it checked the SRS's item 2.1 against the PRD: the FDR took in two of the
> owner's answers after the PRD's version 5, and the PRD still says the opposite. Neither item is the CPO's
> own draft, and the PRD carries no text for either yet. The run's reasoning is
> `products/ka-desk/docs/trail/srs/self_answer-1.md`.

---

## 1. Open issues — product-defining questions with no answer yet

None.

## 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override

### 2.1 The UXD and the design language now state ka-desk's experience, written from the approved look
- **Drafted into the PRD:** nothing yet. This run wrote no PRD text. The change it proposes is in
  § UX Notes, *The look is the approved look*. Replace "Under this project's definition there is no
  separate experience document: the approved look and its three reference screens are the
  experience's statement" with: the approved look of 2026-11-19 and its three reference screens are
  the owner's approved input to the experience. The UXD states the experience, and the design
  language records the visual call, and both are written from the approved look. The bar *Shows the
  design* is unchanged: the owner signs off the running app against the approved look. If the design
  run departs from the approved look, that departure reaches this PRD's § UX Notes first, and the
  documents below it follow.
- **Rationale:** The sentence the PRD gives as its reason is no longer true. On 2026-12-03 the owner
  moved the project card's `Definition:` from `prd-and-finish-line` to `full` ("ka-desk is defined by
  the whole chain, not the PRD and finish line alone", the commit that made the change). The
  project's setup seed now carries a UXD, a design language, a verbal language and a design run
  (`system/projects/ka-desk/project.md`; the seed `ka-desk · nemawashi · 2026-12-03_define-the-product`,
  its station 4). The CDO will write the UXD from this PRD and read that sentence as it stands. Under
  core's rule on taste, the visual call belongs to the design language, and a document above it
  states the requirement, not the preference (`<CORE>/doctrine/governance/where_taste_appears.md`
  § *The rule*). The PRD naming the owner's approved look as the input, and the owner's sign-off as
  the bar, is a requirement, so it stays. The SRS's C-8 and AC-13 follow this PRD, and they wait on
  this item (`products/ka-desk/docs/SRS_open_issues.md` § 1.1). **One part is the owner's alone:**
  whether the design run may depart from the approved look at all. The owner approved that look and
  gave "The design is the material" as the reason to work from it
  (`docs/proposals/2026-11-19_kensaiapp-management-app/brief.md` § *Only the PRD and the finish line
  are written first*). The draft keeps the look as the bar, so any departure needs the owner's word.
- **Confirm or override:** confirm, with one addition. The false sentence goes and the draft's
  replacement stands. Add that neither the UXD nor the design language departs from the approved
  look on its own. A departure is made only on the owner's word: at the design run, which is the
  owner's own run in the setup seed, or in the owner's answer to an item the CDO raises. A departure
  the owner accepts reaches this PRD's § UX Notes before the documents below it follow, and until
  then the approved look stays the bar of *Shows the design*. This keeps the one part that is the
  owner's with the owner, and the rest of the item does not wait on it. The reasoning is in
  `products/ka-desk/docs/trail/prd/self_answer-2.md`. (stand-in answer, not the owner's)

### 2.2 Two of the owner's later answers, and the journey server's new home, are not in the PRD yet
- **Drafted into the PRD:** nothing yet. This run wrote no PRD text. It proposes three changes:
  - **(a) A move whose run died is offered again.** § UX Notes, *A move was asked for*, says "Until
    then the same move is not offered again". It should say the move is not offered again while the
    journey server says its run is going, and is offered again once the server says no run for it is
    going, whether or not ka-desk restarted. That is the owner's answer on the FDR
    (`trail/fdr/cycle-4.md` § 2.4). It is already the FDR's rule, and the SRS's FR-45 and RN-19.
  - **(b) There is no separate "KensaiApp is missing" screen.** § Core Features, *Saying what is
    missing*, the success bar *Says what is missing*, Key Use Case 6 and the UX state *KensaiApp, or
    what it needs, is missing* each say that the screen says when KensaiApp is not on the computer.
    The owner answered that ka-desk has no such state, because it finds KensaiApp only through the
    instances added to it (`trail/fdr/cycle-7.md` § 3.1). A computer without KensaiApp shows as first
    use, or as an instance whose core cannot be found. Both screens point to
    `https://github.com/eyalgo/kensaiapp` (`trail/fdr/cycle-4.md` § 1.1). Those four places should
    say that, and keep "says what is missing" for the tools KensaiApp needs. It is already the SRS's
    FR-19 and RN-18.
  - **(c) The journey server's code moved.** The PRD cites the shared core's
    `tools/kensaiapp_journey/server.py` and `tools/kensaiapp_journey/change_step_reading.py` seven
    times, in § Purpose, § Assumptions, § Dependencies / Integrations, § Risks and § Gates & External
    Dependencies. Neither file is at that path now. The server's description is
    `mcp/kensai_mcp/entrypoints/kensaiapp/server.py`, and the reading of a change's steps is
    `mcp/kensai_mcp/domain/journey/change_step_reading.py`, which still says it reads the walk's file
    alone and does not check that a run is alive. Checked on 2026-12-03. Only the paths change; what
    the PRD says the server does stays true.
- **Rationale:** The owner gave (a) and (b) on the FDR's open-issues file, and the FDR took them in on
  2026-11-25 after the PRD's version 5 was committed that morning: (a) in its fold at 10:36, and (b)
  at 17:22. Nothing raised them on the PRD, so the PRD says the opposite of two of the owner's own
  answers. The SRS records each as a *changed* note and
  reads the PRD through the owner's answers (`products/ka-desk/docs/SRS_open_issues.md` § 2.1). The
  UXD has no such note to rely on. It is about to be written from this PRD, now that the definition is
  `full`, and as the PRD stands it would draw a "KensaiApp is missing" screen and a move that is never
  offered again after its run dies. (c) is a fact in the PRD that is no longer true, and the citations
  are how a reader checks the PRD's claims about the server. Each of the three is the owner's answer
  already given, or a measurement, so none asks the owner for a new decision.
- **Confirm or override:** confirm, with three additions. Each of (a), (b) and (c) matches the
  owner's answer or the measurement it cites. First, (a) reaches two more sentences of the PRD, and
  it keeps one. *A move was asked for* keeps "so one press cannot start two runs": between the press
  and the journey server first reporting the run, the move stays unoffered. Its reason, "because the
  journey server does not follow the run and cannot report that it failed", becomes: the server says
  only whether a run is going, not whether its move was made. In § Gates & External Dependencies,
  "so a move is not offered twice after ka-desk restarts" becomes: so a move is not offered twice,
  and a move whose run died is offered again, whether or not ka-desk restarted. Second, (b) has a
  fifth place, § Scope (In)'s "saying what is missing when KensaiApp, or what it needs, is not on the
  computer", which keeps only the tools KensaiApp needs. The UX state *An instance's KensaiApp
  cannot be found* also gains the pointer to `https://github.com/eyalgo/kensaiapp`, as *First use*
  does. Third, (c) was checked again on 2026-12-03 in the core this workshop reads: the two old paths
  are gone, the two new ones are there, and each still says what the PRD says of it. The reasoning is
  in `products/ka-desk/docs/trail/prd/self_answer-2.md`. (stand-in answer, not the owner's)

## 3. Directives — an external action the owner confirms as a gate

None.

## 4. Raised from downstream — an item from a seat that did not write the PRD

None.
