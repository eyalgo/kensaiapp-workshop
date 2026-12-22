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

### 1.1 The PRD and the SRS have not yet decided whether the owner's own launchers read in the owner's voice, and the FDR waits on them
- **Why it matters:** The last round's answer, a stand-in's and not the owner's, settled what this
  FDR does now (`trail/fdr/cycle-9.md` § 1.1). The FDR takes the change from the PRD, not ahead of
  it. The PRD read at this fold is still version 6 and still words every move as asking a role, so
  R-40, R-42 and R-91 keep that wording, and RN-29 records the wait. That answer does not settle the
  wait itself. The PRD's open-issues file still carries the change as § 2.1, answered by a stand-in
  and not folded. The SRS now has an open-issues file carrying the same change (its § 2.1). The FDR
  reads an input with an open-issues file beside it as not settled, so this FDR stays Draft until both
  are folded. One thing has also changed since that answer. The PRD's open-issues file gained § 2.3,
  which is not answered yet. It puts the role of a running step on the PRD's gate list, because the
  journey server gives a running step only its name and its run. The last answer said that, once the
  PRD takes the change, R-16 names the running step's role. With § 2.3 confirmed, that naming is
  gated instead: R-16 names the step and its place in the chain, as it does now, until the server
  gives the role, and R-68 covers the gap. What each outcome moves in this FDR:
  - **The PRD folds § 2.1 and § 2.3 as answered and drafted.** R-40 keeps "Ask the <role> to <move>"
    for a move a role owns, and adds that starting or stopping one of the owner's own launchers reads
    in the owner's voice, such as "Stop the walk". R-42 names the owner after a start or stop pressed
    in ka-desk. R-91 names no one for a launcher found running, because ka-desk keeps no record of a
    press (R-90). A new rule names the running step's role only once the journey server gives it, and
    traces to the PRD's gate list. The Description's "the role that owns each move carries it out"
    takes the same carve-out. The examples gain a row for "Stop the walk". RN-29 is answered by a new
    note.
  - **The PRD folds § 2.1 but overrides § 2.3.** As above, except that R-16 names the running step's
    role with no gate, and the FDR states that as a rule the journey server cannot yet satisfy. That
    is a rule the FDR would not be able to trace to the gate list, and it is surfaced here again.
  - **The PRD keeps its wording (§ 2.1 overridden).** R-40, R-42 and R-91 stay as they are, RN-29
    is reworded to say the PRD decided so, and the UXD's UX-I1 and UX-S4 contradict the PRD, which is
    the UXD's to fix.
  - **You settle the FDR now without waiting.** Write "settle now" here. RN-29 stays as the record of
    the wait, this file is deleted, and the FDR reads Settled. When the PRD later folds its § 2.1, a
    re-run of `product-fdr` takes the change from the changed PRD, as it does for any change in an
    upstream document.

  To take one of the first three, re-run `product-prd` and then `product-srs` so each folds its open
  item, write "folded" here, and re-run `product-fdr`.
- **Answer:** Wait. Do not settle now, and write no "folded" here. The FDR stays Draft while the
  PRD's or the SRS's open-issues file still holds the launcher change unfolded. The next run of
  `product-fdr` reads the PRD and the SRS as they stand when it runs, not a word written in this slot.
  If the PRD then states the change, the FDR takes the one of the first three outcomes that the PRD's
  own text matches, and RN-29 keeps only what still waits. If the PRD states the change and the SRS's
  open-issues file still stands, the FDR takes the change from the PRD and stays Draft for the SRS
  alone. If the PRD still reads as version 6, R-16, R-40, R-42 and R-91 do not move, RN-29 stands, and
  this wait is raised again. "Settle now" is not taken, because once this file is gone nothing carries
  the PRD's later change to the FDR: the document chain walks past a document that has no open-issues
  file, and the PRD's own fold raises nothing on the documents below it. This open item is the one
  thing that carries the change. The reasoning is in
  `products/ka-desk/docs/trail/fdr/self_answer-3.md`. (stand-in answer, not the owner's)

## 2. Choices to confirm — the Principal PM drafted a best-effort answer; confirm or override

None.

## 3. Raised from downstream — an item raised against the FDR after it settled

None.
