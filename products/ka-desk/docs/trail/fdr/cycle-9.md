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

### 1.1 Does starting or stopping one of the owner's own launchers, such as the walk, read in the owner's voice or as asking a role?
- **Why it matters:** R-40 words every move as "Ask the <role> to <move>", and R-42 has the screen
  name the role that carries a move out. Both follow the PRD as it stands at version 6 (PRD § Core
  Features, *Every journey move from the screen* and *Which role ran it*), and the SRS says the same
  (SRS FR-42, FR-44, AC-9). But a launcher, such as the walk, runs many steps, each under its own
  role, so no one role starts or stops it. "Ask the PM to stop the walk" would name a role that does
  not stop it. The PRD's open-issues file, `products/ka-desk/docs/PRD_open_issues.md` § 2.1, carries
  a change answered by a stand-in, not the owner, and not yet folded into the PRD. Starting or
  stopping one of the owner's launchers reads in the owner's voice, such as "Stop the walk", and the
  screen names the owner as the one who made that move. It reaches every place the PRD says a move
  names its role. The UXD, which is not an input of this FDR, already words them so (UX-I1). The
  approved look's running and waiting screens carry "Stop the walk". This FDR does not take the change
  before the PRD does, because the PRD is the document that decides it. Once the PRD folds it, R-40
  and R-42 owe the same carve-out, and an example row for "Stop the walk" follows. If the PRD keeps
  its current wording, R-40 and R-42 stay as they are and the UXD's UX-I1 contradicts them. The same
  PRD file's § 2.2 changes only who is cited for the PRD's second round of answers, and moves nothing
  in this FDR.
- **Answer:** In the owner's voice. Starting or stopping one of the owner's own launchers is the
  owner's own move, such as "Start the walk" and "Stop the walk". After a start or stop pressed in
  ka-desk, the screen names the owner as the one who made it, and the start shows only that it was
  asked for: the launcher shows as running only once the journey server reads it running, and a
  refusal shows as R-47 says. A launcher started or stopped anywhere else, or before ka-desk opened,
  shows as running or stopped with no one named, because ka-desk keeps no record of a press (R-90).
  While a launcher runs, "What is running now" names the role of the step that is running. Every
  other move keeps "Ask the <role> to <move>". The FDR takes this from the PRD, not ahead of it. If the
  PRD read at the fold states the change (`PRD_open_issues.md` § 2.1 folded), R-40, R-42 and R-91 take
  it, R-16 names the running step's role, and an example row is added for "Stop the walk". If the PRD
  still words every move as asking a role, R-40 and R-42 stay as they are, and a review note records
  that they wait on that PRD item and that the UXD's UX-I1 already differs from them. The SRS owes the
  same change on FR-42, FR-44 and AC-9, and that is carried in
  `products/ka-desk/docs/SRS_open_issues.md` § 2.1. The reasoning is in
  `products/ka-desk/docs/trail/fdr/self_answer-2.md`. (stand-in answer, not the owner's)

## 2. Choices to confirm — the Principal PM drafted a best-effort answer; confirm or override

None.

## 3. Raised from downstream — an item raised against the FDR after it settled

None.
