# Architecture open issues — ka-desk

> Companion to `adr/` and `nfdr.md`. The Principal Architect authored both records
> non-interactively; this file holds what the run could not settle from its inputs — the FDR, the
> PRD, the project's finish line and the documents the project card's `Source material:` line names,
> and the SRS and the SDD where the product has them. Where the product has no SDD, the Principal
> Architect decided how the product is built inside and recorded those choices without asking you. A
> choice reaches you here only when it sets the product's shape or carries a cost, a risk or a limit
> you would feel. A decision none of those inputs states is written into the decisions document,
> `architecture_decisions.md`. Where the product has an SDD, every such decision is a choice to
> confirm here.
> **Answer inline** — fill each **Answer** / **Confirm-or-override** slot — **commit this file**, then
> re-run `product-architecture`. It folds your answers into the records and drops the resolved items.
> When nothing is left open, `product-architecture` **deletes this file**: no file = the records are
> done.
>
> Your answers are never thrown away. Each time the Principal Architect folds them in, it first copies
> this file whole to `docs/trail/architecture/` — so what you decided, and why, stays readable and
> citable for good.
>
> **§ 3 is raised, not asked.** These records bind every later change, so the seats that live under
> them find gaps the authoring run could not. § 3 is where such a seat says so, against both records
> — an ADR's binding and an NFDR obligation reach the same file.

> **No `product-architecture` run wrote this file.** Item 3.1 was raised by the `development-specs` run
> of 2026-12-08 for the change `add-an-instance-on-first-use`, which halted `records-owed`. The run
> wrote the item into the change's worktree. The walk did not carry it onto `main`, because it had
> already run `product-docs` once in that walk. The owner had it copied here, word for word, on
> 2026-12-09, beside a matching item on `SRS_open_issues.md` § 3.1.

---

## 1. Open issues — questions with no answer yet

None.

## 2. Choices to confirm — the Principal Architect drafted a best-effort answer; confirm or override

None.

## 3. Raised from downstream — an item from a seat that did not write these records

### 3.1 QC-35's no-network check can pass only by making a move, so it cannot pass on the read-only `look-and-read` slice, which offers no move
- **Raised by:** Product Owner — 2026-12-08
- **Which record:** NFDR § 6, QC-35, and its § 10 row
- **Tracked by:** ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live
- **What it blocks:** QC-35's verification, for every change that adds a part of the screen before a
  move workflow is delivered. QC-35 binds "every part of the screen", so it binds each screen the
  `look-and-read` slice adds: the missing-tools screen, the first-use screen, the core-choosing screen,
  the project list and the project view. Its § 10 row gates it at `development-implementation` and at
  "CI before installer" (QC-45), so it also stands in the way of the `install-and-use` slice's
  installer gate.
- **Where it shows:** four statements that cannot all hold for a slice with no move.
  - `nfdr.md` QC-35 (lines 373–377): "With no network, every part of the screen works, drawn in
    fallback typefaces … — *verified by:* test layer 5, `pnpm --dir web exec playwright test`, a run
    with both font hosts blocked that makes a move and asserts it is offered and asked". The § 10 row
    (line 614) gates it at `development-implementation` and CI before installer.
  - `SDD.md` § 6 S-1, *Reached when* (line 326): "No move control and no answer field is shown", and,
    in the same bar, "offline, fallback typefaces draw every part". Its *Rests on* (line 327): "No
    action, eligibility, admission, liveness or project-listing contract is required."
  - `SDD.md` § 3 (line 180) and RC-2: the journey server describes "three read tools and launcher/move
    acknowledgments, not the complete gated contracts", and `pick-and-see`, the first slice with a
    move, could not start because the server offers none of its contracts. `fdr.md` R-92 (line 176)
    offers a move only while the server can say whether a run for it is going, which the server does
    not say yet.
  - `SRS.md` AC-25 (line 301), the source QC-35 realizes: "every part of the screen works in fallback
    typefaces, and a move can be made". That is the whole product's acceptance. QC-35 turns it into a
    gate every change meets, and keeps the move.

  So the first slices must work with no network (FDR R-67, SDD S-1), and the only test QC-35 names
  for that needs a move that no slice before `pick-and-see` offers, and that the server cannot yet
  make offerable. The same reasoning removed `pick-and-see`'s browser check from QC-45 in version 5:
  "a required check for it would fail every run and block every installer" (`nfdr.md` RN-21, lines
  776–790). QC-35 keeps a move inside a check that the read-only slices are gated on.
- **If a document has to be written:** none. QC-35's verification changes. Either it proves "every
  part of the screen works" with no network through what the delivered workflows offer (for the first
  slices: adding and removing an instance, choosing a core, "Check again", copying a path, and the
  project view's reading), with the move joining the check once a move workflow is delivered, as QC-45
  already says applicability follows the delivered SDD workflows; or QC-35 states some other way the
  obligation is checked on a slice with no move.
- **Answer:** Take the first way, and word it as SRS version 7 now words AC-25, which QC-35 realizes. QC-35's obligation stays as it is; its *verified by:* becomes: test layer 5, `pnpm --dir web exec playwright test`, a run with both font hosts blocked that draws every screen the delivered workflows have, asserts each is drawn in a typeface on the computer and that each control it offers works, and makes each move the screen offers and asserts it is offered and asked. On a build that offers no move, the run makes none, and it does not fail for that. The run blocks the font hosts twice, once refusing the requests and once leaving them unanswered, because "its failure blocks nothing" covers a font host that never answers as well as one that refuses. QC-35's trace gains SRS NFR-17 and AC-25 (version 7, RN-28) beside FDR R-67, and its § 10 row's label says the same. A review note records the change and that it names no slice, so a move joins the check when a delivered workflow first offers one, with no further NFDR change. QC-45, AC-2's network check and every ADR stay as they are. Version 6's `Version:` line names ADR-0010 where it means ADR-0003 (RN-22 has it right); the fold's new `Version:` line replaces it. Reasoning: `docs/trail/architecture/self_answer-5.md` (stand-in answer, not the owner's)

**How it closes.** `product-architecture` folds it on its next run like any other item here.
