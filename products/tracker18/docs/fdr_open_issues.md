# FDR open issues — tracker18

> Companion to `fdr.md`. The Principal PM authored the FDR non-interactively; this file holds what the
> run could not settle from its inputs — the PRD, the SRS and the SDD.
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

## 2. Choices to confirm — the Principal PM drafted a best-effort answer; confirm or override

### 2.1 RN-18 and the Inputs read line describe inputs that have since moved

> A `companion-self-answer` run of 2026-11-20, answering the last round's § 3.1 in the Principal PM's
> seat, raised this item after reading the FDR whole against its inputs as they stand now. No item
> asked for it. The FDR's version 4 now carries the draft below.

- **Drafted into the FDR:** version 4 brings three records up to date, and no rule moves.
  - RN-18's bullet on Edge said the PRD narrows on its own companion, `PRD_open_issues.md` § 4.1,
    "which is unanswered", and that the finish line names Chrome, Edge, Firefox and Safari. Neither
    holds now. The PRD is at version 4 and says tracker18 does not support Edge (PRD § Out of Scope,
    "Edge"; folded from `products/tracker18/docs/trail/prd/cycle-4.md` § 4.1). The finish line says
    "Edge was one of the four until the PRD dropped it" (`system/projects/tracker18/finish_line.md`,
    *Where each bar is checked*). The bullet is now headed *Two inputs named Edge at version 3*, keeps
    what it said as the record of that version, and adds that both inputs have since dropped Edge.
  - The header's **Inputs read** line named the PRD at version 3, the SDD at version 4, and the
    architecture companion's § 1.2 as open. It now names what this run read: the PRD at 4, the SDD
    at 6, the architecture trail's cycle 14 for the answered § 1.2, and the rest.
  - PD-9 says Edge is not supported, and traced only to SRS § 4.7 NFR-13. The PRD's version 4 adds
    an Out of Scope line, "Edge", that says the same. PD-9 now traces to that line too, so the
    PRD's new exclusion visibly lands in this document.

  RN-20's bullet *The records* records all three.
- **Rationale:** A fact the document stated had become false, which is the strongest ground for
  reopening a document. A cold reader who followed RN-18 to the PRD's companion found no companion,
  and a reader who trusted the header thought this FDR was checked against an SDD two versions old.
  No rule moves. Both lines are records, and both have a precedent for being kept current: RN-16
  and RN-19 restate what an earlier note said once a later version made it point at the wrong
  thing. The PD-9 trace follows a change in an upstream document, which is a delta this document
  may take, and it is listed here so you see it.
- **If overridden:** nothing behavioural moves. RN-18's bullet goes back to its version 3 wording
  and keeps pointing at a companion that no longer exists. PD-9's trace goes back to NFR-13 alone.
  The Inputs read line still names what version 4 read, because it records this run.
- **Confirm or override:** confirm — reasoning in `products/tracker18/docs/trail/fdr/self_answer-4.md` § 2.1.
