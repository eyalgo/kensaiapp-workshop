# Architecture open issues — ka-desk

> Companion to `adr/` and `nfdr.md`. The Principal Architect authored both records
> non-interactively; this file holds what the run could not settle from its inputs — the FDR, the
> PRD, the project's finish line and the documents the project card's `Source material:` line names,
> and the SRS and the SDD where the product has them. Where the product has an SDD, every decision
> none of those inputs states is a choice to confirm here.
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

---

## 1. Open issues — questions with no answer yet

None.

## 2. Choices to confirm — the Principal Architect drafted a best-effort answer; confirm or override

None.

## 3. Raised from downstream — an item from a seat that did not write these records

### 3.1 QC-8 does not say whether its list of what `web/src/view/` may import is closed, and the view imports the logger
- **Raised by:** PM — 2026-12-10
- **Which record:** NFDR § 1.2, QC-8
- **Tracked by:** `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`
- **What it blocks:** Nothing is blocked. QC-8 is read two ways in force at once. The architecture
  check reads it as open: it lets `web/src/view/shared-controls.ts` import the logger, because QC-8
  "does not name the logger either way" (`web/tests/architecture/imports.test.ts` lines 11–12 and
  35). Other readings take the list as closed and refuse every import it does not name. A later
  view module that logs is decided by whichever reading its author takes.
- **Where it shows:** `nfdr.md` QC-8 (lines 113–117): "`web/src/view/` may import `web/src/motion/`
  and the `type` declarations of `web/src/bridge/`. It must not import from …", which names neither
  the logger nor whether anything else is allowed. The import: `web/src/view/shared-controls.ts`
  line 2, `import { logger } from "../logger";`, used at line 33 to log a failure.
- **If a document has to be written:** None. The NFDR's owner decides whether QC-8's list is closed,
  and if it is, whether `web/src/view/` may import `web/src/logger.ts`.
- **Answer:** QC-8's list is closed, and it gains `web/src/logger.ts` for every module of
  `web/src/view/`. Closed, because § 1.2 states each module's allowed and forbidden imports together
  "here and nowhere else", and QC-5, QC-7 and QC-9 read the same way: the "may import" clause is the
  whole allowed set. A view module then imports only `web/src/view/`, `web/src/motion/`, the `type`
  declarations of `web/src/bridge/` and `web/src/logger.ts`, and nothing else of the product
  (`app-error.ts`, `font-stylesheet.ts` or the bridge's runtime modules). The logger is allowed to the
  whole view, not to `shared-controls.ts` alone: the TypeScript packet makes `src/logger.ts` the one
  console sink and forbids a silent catch or a floating rejection, so a view that handles a failed call
  has to reach it; QC-9 already gives `web/src/motion/` the same; and the logger holds no journey rule
  (QC-2) and imports nothing, so QC-16's swap still stops at the shell. To keep that last fact true,
  the fold also states that `web/src/logger.ts` imports nothing of the product, checked by the same
  layer-6 test, because the view's allowance would otherwise reach whatever the logger imports later.
  Today's test, which lets only `shared-controls.ts` import the logger, is stricter than the rule and
  still passes; widening it is a later change's work. No ADR moves. Reasoning in
  `products/ka-desk/docs/trail/architecture/self_answer-9.md` (stand-in answer, not the owner's)

**How it closes.** `product-architecture` folds it on its next run like any other item here.
