# Self-answer report — fdr.md

## Header

- **Companion:** `products/ka-desk/docs/fdr_open_issues.md`
- **Document:** `products/ka-desk/docs/fdr.md`, version 10
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-03
- **Sources re-read:** None outside this repository. The one claim the answer leans on that sits
  outside this instance, that the journey server starts and stops the owner's launchers with no role,
  was read at KensaiApp's shared core, in the journey server's own code. Its module description names
  the five launchers it starts and stops: walk, change, build-idea, product-docs and
  prd-and-finish-line. The function that picks which tools a start serves lists the launcher tools
  only for a start that names no role, and for a start that names a role it lists none.

## Items worked

### 1.1 — Does starting or stopping one of the owner's own launchers, such as the walk, read in the owner's voice or as asking a role?

- **Bucket:** 1. Open issues — behavioural questions with no answer yet
- **Verdict:** answered
- **Why:** In the owner's voice, and the FDR takes it from the PRD, not ahead of it.

  *The answer.* Starting or stopping one of the owner's own launchers is the owner's own move:
  "Start the walk", "Stop the walk". After a start or stop pressed in ka-desk, the screen names the
  owner as the one who made it. While a launcher runs, "What is running now" names the role of the
  step that is running, so the owner still sees which role did the work. Every other move keeps
  "Ask the <role> to <move>".

  *Why the owner's voice.* No one role runs a launcher. It runs many steps, each under its own role,
  and the journey server serves the launcher tools only to a client that names no role (the server's
  code, read this run; see the Header). "Ask the PM to stop the walk" would name a role that does not
  stop it. The approved look, which the PRD makes the owner's approved input (PRD § UX Notes, *The
  look is the approved look*; FDR PD-7), carries "Stop the walk" on its running and waiting screens.
  The UXD already words these moves so (UX-I1, UX-I2). The PRD's own open-issues item 2.1 makes the
  same change, and a stand-in confirmed it with two additions that this answer follows: the carve-out
  reaches every place the PRD says a move names its role, and naming the owner says only that the
  move was asked for.

  *Check 1.* The question is about this FDR's R-40 and R-42, so it is answered here. But the rule
  those copy is the PRD's, so the decision lands in the PRD first. That is already raised there
  (`PRD_open_issues.md` § 2.1), and raising it a second time would only duplicate it. That is why
  the verdict is *answered* and not *raised upstream*. It is not one of the owner's own calls. It
  binds no person, money or risk, and the owner's taste on it is already on record: the approved look
  words the stop in the owner's voice. I can name no ground I cannot see.

  *Check 2.* The question is sound, and it holds one more question inside it: when the FDR may take
  the change. Both have the same seat, so the item stays whole and the slot answers both. The FDR may
  not run ahead of the PRD. The FDR traces every rule to a document it reads (its header), and the
  PRD at version 6 still words every move as asking a role (PRD § Core Features, *Every journey move
  from the screen*; *Which role ran it*; the bar *Moves go through their owner*). So the slot is
  conditional on what the fold reads. If the PRD has taken its item 2.1, R-40, R-42 and R-91 take the
  change, R-16 names the running step's role, and an example row covers "Stop the walk". If not,
  R-40 and R-42 stay, and a review note records that they wait on that PRD item and that UX-I1
  already differs from them. That note keeps the dependency in the document once this item is
  dropped, which is the stale case below. The owner's launcher chain walks the PRD before the FDR
  (the product-docs launcher's spine), so the first branch is the likely one.

  *Check 3.* Against the FDR: R-91 also names "the role carrying it out" for a run found going at
  open. For a launcher, ka-desk keeps no record of who pressed it (R-90), so it cannot name the owner
  there. It names no one, and the answer says so. R-16 and R-105 already show the running step, so
  naming its role adds a field and moves no rule. Against the inputs: the SRS, which this FDR reads,
  states the old rule in FR-42, FR-44 and AC-9. Once the PRD and the FDR move, the SRS would be the
  one document still asking for a role. The SRS has no companion, so nothing else would tell it.
  This run opened one carrying that change (`SRS_open_issues.md` § 2.1, below), and the slot says so.
  Against my earlier answers: the FDR's last self-answer report declined to raise this before the PRD
  folded, because nothing in the FDR was false yet. That still holds for the FDR today, so the answer
  is conditional rather than an edit now.

  *Check 4.* **Empty:** no launcher running; the start is offered only when the server says the
  journey can take it (R-41). **Absent:** the server does not give a launcher's state; R-68 holds
  and nothing is offered. **Stale:** a launcher started from a terminal, or before ka-desk opened,
  shows as running with no one named, because ka-desk cannot know who pressed it. The fold may also
  read a PRD that has not folded its item yet, and the review note covers that. **Concurrent:** a
  press in ka-desk while the same launcher starts elsewhere; the server reports one run, and a start
  the launcher refuses shows as refused (R-47). A second press before the server first reports the
  run is barred by R-44, as for any move. **Refused:** a refused start or stop shows the server's
  reason with the journey unchanged (R-47), and the screen does not say the owner made it.

  What would have tipped me to *left for the owner*: an approved look that worded the stop as asking
  a role, or a PRD answer from the owner keeping one role for every move. Neither is on disk.

## Left for the owner

None this run.

## Skipped

None this run.

## Companions opened

- **products/ka-desk/docs/SRS_open_issues.md** — **opened** — companion to `SRS.md`, landed in commit `3aeb3c23`

## Launchers owed

- **products/ka-desk/docs/fdr.md** — `<CORE>/launchers/skill/launcher.sh product-fdr ka-desk`
- **products/ka-desk/docs/SRS.md** — `<CORE>/launchers/companion-self-answer/launcher.sh ka-desk SRS`
