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

None.

## 2. Choices to confirm — the Principal PM drafted a best-effort answer; confirm or override

### 2.1 Which tools are on ka-desk's own list
- **Drafted into the FDR:** R-99. The list ka-desk holds of what KensaiApp needs is exactly Claude
  Code, git and uv. The screen names a missing one by its name on the list. Recorded as
  `fdr_decisions.md` D-17.
- **Rationale:** your answer made the list ka-desk's own, in place of KensaiApp's doctor check, and
  made KensaiApp's public repository the place every pointer leads (`trail/fdr/cycle-5.md` § 2.1,
  now R-87 and R-98). It did not say which tools are on the list. The repository's README says "You
  need Claude Code, git and uv" (checked 2026-11-25). So I took the tools the page the pointer leads
  to names as needed. The doctor check also reports podman, tart, gh and Chromium. The README does
  not name any of them, so a pointer for one would lead to a page that does not say how to get it.
- **If overridden:** only R-99, D-17 and two example rows change. If you name other tools, R-99
  becomes your list. Each tool you add needs a way to get it in the README before the PRD's bar
  *Says what is missing* can pass for it. If you want the list to follow the README's own list of
  what is needed, R-99 says that instead of naming tools. Then ka-desk reads the README, and it would
  fetch something from the network besides its two typefaces. That would change R-66, which is the
  PRD's rule, so I would raise it on the PRD's open-issues file.
- **Confirm or override:** confirm (owner's answer)

### 2.2 Whether a tool that is too old counts as missing
- **Drafted into the FDR:** R-100. A tool on the list counts as missing only when it is not on the
  computer. A tool that is there at an older version is not named as missing. Recorded as
  `fdr_decisions.md` D-18.
- **Rationale:** the doctor check reported a tool older than the version KensaiApp needs as too old.
  Your answer took the list away from that check, so nothing now says what ka-desk does with an old
  version. The PRD's bar speaks of what is missing, not of versions (PRD § Success Metrics). Holding a
  version for each tool in ka-desk would be a second copy of numbers KensaiApp changes on its own.
  With this draft, a too-old uv is not named, and KensaiApp's runs may then fail; the screen then
  shows what the journey server reports, such as that it cannot be reached (R-50).
- **If overridden:** only R-100, D-18 and one example row change. If a too-old tool should be named,
  R-100 says the screen names it as too old, R-99 gains the oldest version that works for each tool,
  and every change to those versions becomes a change to this FDR.
- **Confirm or override:** confirm (owner's answer)

## 3. Raised from downstream — an item raised against the FDR after it settled

None.
