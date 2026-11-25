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

### 2.1 Where the pointer leads for each thing KensaiApp needs
- **Drafted into the FDR:** R-98. For each missing thing KensaiApp needs, the screen points to the way
  to get it that KensaiApp states beside that thing. Where KensaiApp states none, the pointer leads to
  KensaiApp's public repository, `https://github.com/eyalgo/kensaiapp`. Recorded as
  `fdr_decisions.md` D-16.
- **Rationale:** the PRD's bar *Says what is missing* asks the screen to name how to get each missing
  thing (PRD § Success Metrics). Your answers settled two parts of that. KensaiApp's doctor check is
  the list of what KensaiApp needs (`trail/fdr/cycle-4.md` § 2.3), and the repository is where to get
  KensaiApp itself (§ 1.1 of the same file, now R-97). Neither says where the pointer leads for a tool
  such as git or uv. Today the doctor check states a way to get only one thing it reports, Chromium.
  It reports six tools besides: uv, git, podman, tart, gh and Claude Code. The repository's setup
  section names Claude Code, git and uv as needed, and gives an install command for uv only. It does
  not name podman, tart or gh (both checked 2026-11-25). So with this draft, a missing tart points to
  a page that does not say how to get tart. Taking the way from KensaiApp still keeps ka-desk from
  holding its own copy of KensaiApp's facts, as you chose for the list itself.
- **If overridden:** only R-98, D-16 and one example row change. If you want ka-desk to point each
  tool to its own maker's page, R-98 becomes that list, and the list joins this FDR, to be changed
  whenever KensaiApp's needs change. If the doctor check should state a way to get each thing, that is
  a change to KensaiApp's shared core, outside this project. If the PRD's bar should wait for it, the
  wait joins the PRD's gate, which is the CPO's change, and I would raise it on the PRD's open-issues
  file.
- **Confirm or override:** override: ka-desk holds the list of the tools it needs, in place of reading KensaiApp's doctor (this replaces the answer in `trail/fdr/cycle-4.md` § 2.3). For each missing tool, the pointer leads to the public KensaiApp, `https://github.com/eyalgo/kensaiapp`, which is the source for how to get each tool. The owner keeps its README up to date, and new KensaiApp versions will be cut before ka-desk works. (owner's answer)

## 3. Raised from downstream — an item raised against the FDR after it settled

None.
