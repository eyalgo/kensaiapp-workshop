# Self-answer report — PRD.md

This report records how a `companion-self-answer` run answered the PRD's open-issues file in the
owner's place, with nobody present. The PRD is ka-desk's product document, which the CPO writes. Both
items on the file were raised by an earlier run that answered the UXD's open-issues file, not by the
CPO. This run decided both, and left none for the owner.

## Header

- **Companion:** `products/ka-desk/docs/PRD_open_issues.md`
- **Document:** `products/ka-desk/docs/PRD.md`, version 6
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-03
- **Sources re-read:**
  - The journey server's own description, the shared core's
    `mcp/kensai_mcp/entrypoints/kensaiapp/server.py`, its module description, read 2026-12-03. It
    "starts, stops and previews the owner's five launchers under launchers/: walk, change,
    build-idea, product-docs and prd-and-finish-line", each "as the owner runs it by hand", and each
    start "returns as soon as the launcher exits, and it does not wait for or follow anything the
    launcher started". Item 2.1 rests on this.

## Items worked

### 2.1 — Starting and stopping the owner's own launchers read in the owner's voice, not as asking a role

- **Bucket:** 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** The carve-out is right, and it is the PRD's to make, so it is confirmed. Two places it
  must reach and one bound it must state are added.

  Check 1: the edit lands in the PRD, and it binds the PRD's agreement with the approved look and
  with the journey server. It moves the PRD towards the approved look, not away from it. The approved
  look's resting screen says "Ask the PM to pick", and its running and waiting screens say "Stop the
  walk" (`docs/proposals/2026-11-19_kensaiapp-management-app/material/reference/`, all three screens
  read 2026-12-03). The PRD took its rule from the first button only. So no departure needs the
  owner's word here. The one owner's word it has to keep is from the setup interview: "make any
  journey move from the screen: … start or stop a walk, and see which role ran it", and "every journey
  move I make there is done by the role that owns it, and the screen says which role that was"
  (`trail/prd/cycle-1.md` §§ 1.4 and 1.6). The carve-out keeps it, because each step's role is named
  as the step runs. I was close to leaving this for the owner on that sentence. What tipped me is
  that no single role starts a walk: the server runs the launcher "as the owner runs it by hand"
  (source above). A rule that names one role would name one falsely. If the owner wants the walk
  worded as asking someone, such as "Ask KensaiApp to start the walk", that would be an override.

  Check 2: the draft's facts hold. The server starts and stops five launchers (source above), the PRD
  calls them "the owner's launchers" (PRD § Dependencies / Integrations), and the FDR's R-40 and the
  SRS's FR-42 copy the rule as "Ask the <role> to <move>" (`fdr.md` line 150, `SRS.md` line 149).
  But the draft changes one sentence, and the PRD states the role-naming rule in four more places.
  Key Use Case 4 says "the same holds for … starting or stopping a walk" after "the owner asks the PM
  to pick". *Which role ran it* says the screen names "the role that carried it out" after every move.
  *A move was asked for* says the screen says "by which role" the move was started. The bar *Moves go
  through their owner* says "the screen names that role, for every move made". The draft leaves the
  bar to be read differently without saying so. The FDR's R-42 traces to *A move was asked for* and
  *Which role ran it*, and the SRS's AC-9 checks the bar. Left as they are, they would still ask for
  one role after "You started the walk". So the first addition is that the carve-out reaches those
  four places.

  Check 3: the answer contradicts nothing settled once those four places carry it. *Never ahead of the
  disk* (PRD § Success Metrics) is what the second addition protects. Item 2.2, decided after this
  one, does not bear on this answer.

  Check 4 found two cases the draft does not reach. The refused case: "You started the walk" must not
  read as a walk that runs. A launcher start returns when the launcher exits and follows nothing it
  started (source above), so the walk shows as running only once the server reads it running, and a
  refused start shows as refused (PRD § UX Notes, *A move was refused*). The concurrent case: a walk
  can be started or stopped from a terminal while ka-desk is open. ka-desk cannot know who did that,
  so it names the owner only for a press made in ka-desk, and otherwise shows the walk running or
  stopped with no one named.

  Downstream: once the PRD takes this, the FDR's R-40 and R-42 and the SRS's FR-42 and AC-9 owe the
  same carve-out. No item is raised on their companions now. Those seats derive from the PRD, and the
  PRD does not carry the carve-out until `product-prd` folds this answer. An item raised before that
  would ask them to change on a rule their upstream does not yet state.

### 2.2 — The PRD cites its second round of answers as the owner's, but a stand-in gave every one of them

- **Bucket:** 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** The PRD states a false fact about its own record, and correcting it is the PRD's to do, so
  the change is confirmed. It needs to reach more of the PRD than the draft names.

  Check 1: this is record-keeping, under KensaiApp's rule that a citation states truly what its
  source is. It is not a question about what the product does, so it is not the owner's to decide.
  The one ground I cannot see is the one the item names: whether the owner later read round 2 and
  adopted it. Nothing on disk records that. The answer handles it the way the item does: if the
  owner says so, a line saying so replaces the relabelling.

  Check 2: the facts hold. All 14 answer slots in `trail/prd/cycle-2.md` end with a pointer to
  `trail/prd/self_answer-1.md` (counted 2026-12-03). The commit that answered them, `13b721d2`, says
  "An unattended run answered every open item … in the owner's seat" and carries
  `Skill-Version: companion-self-answer@2.16.0`. The rounds the PRD cites as the owner's besides
  round 1 (`trail/prd/cycle-3.md`, `cycle-4.md` and `cycle-5.md`) carry no pointer to a self-answer
  report, and their commits carry a session link, so they are not affected. One count in the item's
  supporting text is off. It says the PRD cites round 2 as "owner-confirmed" 23 times. That is the
  number of lines where "owner-confirmed" and `cycle-2.md` meet. The PRD cites `trail/prd/cycle-2.md`
  30 times: once in the paragraph under the Version line, and 29 times as a source. The fold should
  work from the 29.

  The draft is also narrower than the item. It rewrites citations that read "owner-confirmed:
  `trail/prd/cycle-2.md` § …". Four citations name an owner's round and round 2 together. § Success
  Metrics *Live* cites `cycle-1.md` § 1.6 and then `cycle-2.md` § 2.4. § Core Features *Paths, not
  documents* cites `cycle-1.md` § 1.5 and then `cycle-2.md` § 2.9. The dead-walk state under § UX
  Notes cites `cycle-2.md` § 2.7 and then `cycle-4.md` § 2.7. "A window of its own" under § Scope (In)
  cites `cycle-1.md` § 1.9 and then `cycle-2.md` § 2.8. Each has to be split, so that the owner's
  part stays owner-confirmed and round 2's part reads as the stand-in's. The gate under § Gates &
  External Dependencies cites `cycle-2.md` § 3.1, which was a directive the owner confirms as a gate,
  and the stand-in confirmed that too. It is relabelled with the rest.

  Check 3: relabelling changes no decision. It changes what a reader may rest on. The UXD's item on
  the resting screen rests on the rule that an empty part keeps its place, which came from round 2
  (`products/ka-desk/docs/UXD_open_issues.md` § 2.1). That item is already left for the owner, so
  nothing settled moves.

  Check 4, the stale case: the round that folds this item was also answered by a stand-in, this run,
  so it is owed the same mark as soon as it lands. The second addition is that the paragraph under
  the Version line names every round a stand-in answered: round 2, round 6, and this round. Then a
  later reader has one place to see whose word each round is.

## Left for the owner

None this run.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

- **products/ka-desk/docs/PRD.md** — `<CORE>/launchers/skill/launcher.sh product-prd ka-desk`
