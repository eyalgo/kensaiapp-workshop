# Self-answer report — fdr.md

## Header

- **Companion:** `products/ka-desk/docs/fdr_open_issues.md`
- **Document:** `products/ka-desk/docs/fdr.md`, version 11
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-03
- **Sources re-read:** None outside this repository. The answer rests on two facts about KensaiApp's
  own machinery, read at the shared core this run is pinned to. The first is the product-docs
  launcher's header, § *The spine*: "A document on disk with no companion is walked past without
  launching anything". `<CORE>/tools/chain.py`'s header, § *The cycle*, says the same. The second is
  that `product-prd`, in its `SKILL.md` and its prompt, has no step that opens or appends to a
  companion on a document below the PRD when its fold changes the PRD.

## Items worked

### 1.1 — The PRD and the SRS have not yet decided whether the owner's own launchers read in the owner's voice, and the FDR waits on them

- **Bucket:** 1. Open issues — behavioural questions with no answer yet
- **Verdict:** answered
- **Why:** Wait. The FDR does not settle now, and nobody writes "folded" in the slot. The next run of
  `product-fdr` reads the PRD and the SRS as they stand when it runs.

  *What the answer does at each state of the inputs.* If the PRD states the launcher change by then,
  the FDR takes the one of the item's first three outcomes that the PRD's own text matches. Those are
  § 2.1 folded with § 2.3 confirmed, § 2.1 folded with § 2.3 overridden, and § 2.1 overridden. RN-29
  then keeps only what still waits. If the PRD states the change and the SRS's open-issues file still
  stands, the FDR takes the change from the PRD, because the PRD is the document that decides it, and
  stays Draft for the SRS alone. If the PRD still reads as version 6, R-16, R-40, R-42 and R-91 do
  not move, RN-29 stands, and the wait is raised again.

  *Check 1, the seat.* This is the run's to answer, in the owner's seat. The product question, whether
  a launcher's start and stop read in the owner's voice, was answered last round
  (`trail/fdr/cycle-9.md` § 1.1). The PRD's open-issues file carries that change as its § 2.1, and the
  SRS's carries it as its § 2.1. What this item asks is only when the FDR settles while its inputs
  are unsettled. That is KensaiApp's own rule: `<CORE>/doctrine/governance/unsettled_inputs.md`, and
  the FDR producer's prompt, § *Read each input's status line*. It is not a call that binds a person,
  money or a risk the owner carries, so it is not left for the owner. I can name no ground I cannot
  see.

  *Check 2, the question.* The item sits in bucket 1, but it offers four outcomes, and two of them are
  wrong in their framing. First, the first three are not choices for the FDR. They are what the PRD
  decides, and the FDR follows the PRD whichever way it goes. The item asks the owner to re-run
  `product-prd` and `product-srs` and then write "folded" here. That asks the owner to settle the
  upstream documents first, and `unsettled_inputs.md` § *The rule* says a run never asks that. The
  fold does not need the owner's word either: the producer reads the PRD's text and its open-issues
  file directly. So the real question is: wait, or settle now. Second, the "settle now" outcome says
  that "when the PRD later folds its § 2.1, a re-run of `product-fdr` takes the change from the
  changed PRD". I found nothing that would start that re-run. The product-docs chain walks past a
  document with no open-issues file, and `product-prd` opens nothing on the documents below it (see
  the Header). Once this file is deleted, the change would reach the FDR only if someone happened to
  raise it by hand. The item's text is wrong on this point. That is reported here and not corrected,
  because the companion's wording belongs to the producer.

  *Check 3, the settled record.* The producer's own prompt says that where an input still has an
  open-issues file beside it, the run records that as an open issue. Its `SKILL.md` says the FDR reads
  Settled only when no open-issues file is on disk. Settling now while the PRD's and the SRS's files
  stand would be a stand-in overriding the producer's rule, and the producer would raise the item
  again at the very next run. This answer agrees with my last one (`trail/fdr/self_answer-2.md`): the
  FDR takes the change from the PRD and not ahead of it, and a review note records the wait. RN-29 is
  that note, and it was folded as asked. `unsettled_inputs.md` says a run never halts for an unsettled
  input, and nothing here halts. The FDR at version 11 is derived in full from what the PRD at
  version 6 says, and its `Inputs read:` line records both open-issues files. Waiting here means
  only that the FDR's status says Draft. Its content and the chain keep going.

  *Check 4, the failure paths.* **Stale:** the answer names no state of the PRD. It tells the fold to
  read the PRD when it runs, so whatever state the PRD has then is the one used. A "folded" written
  by hand could have gone stale between the writing and the fold. **Concurrent:** the PRD may fold
  between this answer and the FDR's run. The fold reads whatever is on disk then. **Absent:** the
  PRD's open-issues file may be deleted with § 2.1 overridden. Then the third outcome holds, read off
  the PRD's text, and the UXD's UX-I1 and UX-S4 contradict the PRD, which is the UXD's to fix.
  **Refused:** the PRD may override § 2.3 alone. Then the second outcome holds, and the item says that
  case is raised again. **Empty, or the cost of the loop:** while the PRD stays unfolded, each FDR run
  raises the wait again. In this walk the chain already ended the PRD unsettled, with its § 2.3 not
  answered, and ended the SRS at its round cap. So the FDR run this answer owes will fold nothing new
  and raise the item again. That is the honest state. What ends the wait is the PRD's own round, not
  anything the FDR can do.

  What would have tipped me to "settle now": anything that re-runs `product-fdr` on a settled FDR
  when the PRD changes, or a fold of the PRD that opens an item on the FDR. I found neither.

  *Found while walking.* The point under check 2 is a gap in KensaiApp's machinery, not in this
  product. A settled definition document hears about a later change to the document above it only
  through an open item on its own open-issues file. The producer's "settle now" option promises
  otherwise. This run writes only the companion, another document's companion and this report, so it
  files no finding. The instance's findings folder is where it belongs.

## Left for the owner

None this run.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

- **products/ka-desk/docs/fdr.md** — `<CORE>/launchers/skill/launcher.sh product-fdr ka-desk`
