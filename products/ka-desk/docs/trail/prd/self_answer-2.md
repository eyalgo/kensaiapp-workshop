# Self-answer report — PRD.md

## Header

- **Companion:** `products/ka-desk/docs/PRD_open_issues.md`
- **Document:** `products/ka-desk/docs/PRD.md`, version 5
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-03
- **Sources re-read:**
  - The shared core's journey server, in the core this workshop reads and in the pinned copy of it.
    `tools/kensaiapp_journey/server.py` and `tools/kensaiapp_journey/change_step_reading.py` are not
    there. `mcp/kensai_mcp/entrypoints/kensaiapp/server.py` is, and its module description still says
    the server reads journeys, asks for moves, starts and stops the owner's launchers, does not wait
    for or follow a run it started, and writes no file in a journey folder.
    `mcp/kensai_mcp/domain/journey/change_step_reading.py` is, and it still says it reads the walk's
    file alone and does not check that a run is alive. Item 2.2 (c) rests on this.
  - The same server's list of what it reads: the picked seed and its stations, the trail, the open
    stations, a change walk's steps, and now the four walks' states with the latest refine report's
    next moves. None of these is a thing the PRD's gate lists as missing, so the gate stays true.
    Checked so that answering 2.2 (c) would not leave a second false fact behind it.
  - `doctrine/governance/where_taste_appears.md` § *The rule* and § *What a document upstream may
    say*, in the same core. Item 2.1 rests on this.

## Items worked

### 2.1 — The UXD and the design language now state ka-desk's experience, written from the approved look

- **Bucket:** 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** The draft holds, for the reason it gives. The PRD's § UX Notes says "Under this project's
  definition there is no separate experience document", and that is no longer true. The owner moved
  the card to `Definition: full` on 2026-12-03 (`system/projects/ka-desk/project.md`, and the commit
  that made the change: "ka-desk is defined by the whole chain, not the PRD and finish line alone").
  The setup seed now carries a UXD, a design language, a verbal language and a design run (its
  station 4). No UXD has been written yet, so the CDO will read this sentence when it writes one.
  The replacement keeps what the PRD is allowed to say. Core's rule on taste puts the visual call in
  the design language and keeps a document above it to the requirement. "The owner signs off the
  running app against the approved look" is a requirement that can be checked, so it stays.

  **The addition, on the part the draft calls the owner's alone.** The draft says that whether the
  design run may depart from the approved look is the owner's call, and then writes a route for a
  departure: it "reaches this PRD's § UX Notes first". It does not say who may make a departure.
  That gap matters, because two runs can make one. The design run is the owner's own run in the
  setup seed ("This one is the owner's: no skill, no launcher, and no posture"). The design language
  is a CDO skill run, `product-design`, which may run unattended and records the visual call.
  So the PRD should say that neither the UXD nor the design language departs from the approved look
  on its own. A departure is made only on the owner's word: at the owner's design run, or in the
  owner's answer to an item the CDO raises. Until then the approved look stays the bar.

  This does not make the owner's call. It reserves it to the owner, which is where the owner put it
  when they approved the look and gave "The design is the material" as the reason (the brief,
  § *Only the PRD and the finish line are written first*). It is the same bar *Shows the design*
  already sets, where the owner's sign-off decides. So the item does not need to split. The part
  that is the owner's is not decided here, and it can only be decided by the owner, when a departure
  is actually proposed.

  **Failure paths.** *Absent:* the UXD and the design language do not exist yet. The replacement
  names them as the documents that state the experience, and the bar still names the approved look,
  which exists. *Stale:* if the owner later accepts a look that differs, the PRD's § UX Notes changes
  first, and the SRS's C-8 and AC-13 follow it. *Refused:* if the owner does not accept a departure
  the design language proposes, the approved look stays the bar and the design language is revised
  to it. *Concurrent:* the CDO could run `product-uxd` before `product-prd` folds this item. The setup
  seed reads a document with an open companion as not settled, so the UXD should wait on the fold.

  **Close to another verdict.** I nearly split the item and left "may the design depart at all" for
  the owner. What tipped it is that the design run is the owner's own run. A departure there is
  already in the owner's hands, and one the design language proposes reaches the owner as an item.
  If the design run were a skill that could run with nobody there, the owner would need to answer
  that question now.

### 2.2 — Two of the owner's later answers, and the journey server's new home, are not in the PRD yet

- **Bucket:** 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** Each of the three parts was checked at its source, and each holds.
  - **(a)** `trail/fdr/cycle-4.md` § 2.4 is the owner's override: "offer the move again once the
    server says no run for it is going, whether or not ka-desk restarted". The PRD's *A move was
    asked for* says the opposite, "Until then the same move is not offered again".
  - **(b)** `trail/fdr/cycle-7.md` § 3.1 is the owner's answer: ka-desk has no separate "KensaiApp
    is missing" state, and the pointer is shown on the first-use screen and on the screen that asks
    for an instance's core. `trail/fdr/cycle-4.md` § 1.1 gives the address,
    `https://github.com/eyalgo/kensaiapp`.
  - **(c)** The two old paths are gone and the two new ones are there (see Sources). The PRD cites
    the old paths seven times, as the draft counts.

  The timing in the draft's rationale is right. The PRD's version 5 was committed on 2026-11-25 at
  10:28. The FDR took (a) in at 10:36 and (b) at 17:22. Nothing raised either on the PRD afterwards.
  Each part is the owner's answer already given, or a measurement, so confirming them asks the owner
  for nothing new.

  **Addition 1, what (a) also changes, and what it must keep.** The draft changes one sentence.
  Two more depend on it. First, *A move was asked for* says the move is not offered again "so one
  press cannot start two runs". Under (a) that still has to hold, and it is the *concurrent* case.
  Right after a press, the journey server may not yet report the new run, and if ka-desk offered the
  move again then, one press would start two runs. So the PRD keeps that bar: between the press and
  the server first reporting the run, the move stays unoffered. How ka-desk keeps it is the SRS's
  and SDD's, and the SRS already leaves this window to the SDD. Second, the same sentence gives its
  reason as "because the journey server does not follow the run and cannot report that it failed".
  Under (a) the server says whether a run is going, so the reason becomes: the server says only
  whether a run is going, not whether its move was made. Third, § Gates & External Dependencies says
  the server must give "whether a run a move started is still going, so a move is not offered twice
  after ka-desk restarts". Under (a) that reading is also what offers a dead move again, so the
  sentence says both: a move is not offered twice, and a move whose run died is offered again,
  whether or not ka-desk restarted.

  **Addition 2, a fifth place for (b).** The draft names four places. § Scope (In) is a fifth: it
  lists "saying what is missing when KensaiApp, or what it needs, is not on the computer". It keeps
  only the tools KensaiApp needs. The UX state *An instance's KensaiApp cannot be found* also gains
  the pointer to the repository, as *First use* already has one, because the owner's answer puts it
  on both screens. § Out of Scope's "It installs nothing but itself — not KensaiApp" stays true and
  does not move.

  **Addition 3, (c) checked again.** Re-read on 2026-12-03 in the core this workshop reads (see
  Sources). Each new file still says what the PRD says of the server, so only the paths change. I
  also checked that the server's new reading of walk states gives none of the things the PRD's gate
  lists as missing. It does not, so the gate stays as it is.

  **Failure paths.** (a)'s *absent* case is a server that cannot say whether a run is going. The
  PRD's *The journey server cannot be reached* state already offers no move then. (b)'s *empty*
  case is first use, and its *absent* case is the screen that asks for an instance's core. Both now
  carry the pointer.

  **Close to another verdict.** None. Every part was the owner's call, already made, or a fact that
  can be measured.

## Left for the owner

None this run.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

- **products/ka-desk/docs/PRD.md** — `<CORE>/launchers/skill/launcher.sh product-prd ka-desk`
