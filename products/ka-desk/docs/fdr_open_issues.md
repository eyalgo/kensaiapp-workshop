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

> **This companion was opened by a `companion-answer` session on the owner's word, not by a
> `product-fdr` run.** The FDR settled on 2026-11-24 and its companion was removed, so this document's
> loop had no other channel. The item below came from `architecture_open_issues.md` § 1.1, which asks
> what a move started before ka-desk restarts shows after it. The owner answered there on 2026-11-25
> and asked for the change to be raised here, because the answer changes an FDR rule.

---

## 1. Open issues — behavioural questions with no answer yet

None.

## 2. Choices to confirm — the Principal PM drafted a best-effort answer; confirm or override

None.

## 3. Raised from downstream — an item raised against the FDR after it settled

### 3.1 A started move can be offered again after ka-desk restarts
- **Raised by:** Principal Architect, authoring the architecture records, through the owner's answer on
  `architecture_open_issues.md` § 1.1 — 2026-11-25
- **Tracked by:** none. No seed watches this item yet.
- **What it blocks:** the NFDR's constraints QC-3 and QC-29, which cannot be finished until R-44 says
  what holds across a restart.
- **Where it shows:** `fdr.md` R-13 and R-44. R-13 lets ka-desk keep only two things between runs, so a
  started move's mark is lost when ka-desk closes. R-44 forbids offering that move again until the disk
  shows it done. After a restart, while the move's run still goes, the move is offered again, and one
  more press starts a second run. The owner's direction on the architecture companion is option C: the
  journey server says whether a run for that move is still going, so ka-desk keeps no memory of its own.
  KensaiApp already knows which skill runs are going: its walk board, `core/tools/chain_board.py`, lists
  them as running. The journey server does not give this today, so it joins the gaps in
  `docs/findings/2026-11-24_the-journey-server-does-not-give-what-ka-desk-needs.md`.
- **If a document has to be written:** none. The change is to `fdr.md`, by `product-fdr`.
- **Answer:** confirm — option C: the journey server says whether a run for that move is still going, so ka-desk keeps no memory of its own. (owner's answer)

### 3.2 What ka-desk does when its settings file is there but cannot be read
- **Raised by:** Principal Architect, authoring the architecture records, through the owner's answer on
  `architecture_open_issues.md` § 1.2 — 2026-11-25
- **Tracked by:** none. No seed watches this item yet.
- **What it blocks:** the NFDR's constraints QC-29 and QC-36, which cannot be finished until the FDR
  says what the screen does.
- **Where it shows:** `fdr.md` R-14 says a deleted settings file means first use. It says nothing of a
  file that exists but is damaged, or is in a shape ka-desk does not know. The owner's direction on the
  architecture companion is option C: start as on first use, leave the unreadable file untouched by
  setting it aside, and say on the screen that the saved list could not be read and where the old file
  is. So nothing the owner saved is overwritten, and the app still opens.
- **If a document has to be written:** none. The change is to `fdr.md`, by `product-fdr`.
- **Answer:** confirm — option C: start as on first use, set the unreadable file aside untouched, and say on the screen that the saved list could not be read and where the old file is. (owner's answer)
