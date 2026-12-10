# Self-answer report — adr/ and nfdr.md

## Header

- **Companion:** products/ka-desk/docs/architecture_open_issues.md
- **Document:** products/ka-desk/docs/adr/ and products/ka-desk/docs/nfdr.md
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-10
- **Sources re-read:** None. The answer rests on the NFDR, ADR-0004 and ADR-0008, the product's code
  and the house's TypeScript packet (`languages/typescript/errors_logging.md` § *Logging* and the
  catch rules above it, `languages/typescript/layout.md` § *The tree*), all read at their own files
  this run. No source outside them is leaned on.

## Items worked

### 3.1 — QC-8 does not say whether its list of what `web/src/view/` may import is closed, and the view imports the logger

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write these records
- **Verdict:** answered
- **Why:** QC-8's list is closed, and `web/src/logger.ts` joins it for every module of
  `web/src/view/`.

  *Whose it is.* The change lands in `nfdr.md` QC-8, the document this companion belongs to. It is a
  structural rule of the import graph, a technical choice this document owns, so it is never the
  owner's alone, and no ground the run cannot see is involved. The item cites its occurrence
  (`web/src/view/shared-controls.ts` line 2, used at line 33), so the "not until it occurs" rule for
  raised-from-downstream items does not apply.

  *The item holds two questions with one seat:* is the list closed, and may the view import the
  logger. Both are answered.

  *Closed.* § 1.2 opens "Each module's allowed and forbidden imports are stated together here and
  nowhere else" (`nfdr.md` lines 92–93). If QC-8's "may import" clause were open, it would allow
  nothing that silence did not already allow, and the sentence would be empty. The sibling entries
  read closed: QC-5 says "may import only", QC-9 says "may import nothing of the product but", and
  QC-7 pairs its allowed set with "Only `src/main.rs` imports an adapter". The open reading in the
  architecture test (`web/tests/architecture/imports.test.ts` lines 11–12) is the one that does not
  hold. Under the closed reading a view module may not import `app-error.ts`, `font-stylesheet.ts`
  or the bridge's runtime modules. Checked this run: no view module does today. The only imports
  from outside `view/` are type-only imports from `../bridge` and the one logger import.

  *The logger is allowed.* Four reasons. (1) The TypeScript packet makes `src/logger.ts` the one
  module that owns the console ("nothing else in the product calls `console` directly"), says an
  empty `catch` is never correct, and says a promise's rejection is handled, never left floating
  (`errors_logging.md` § *Logging* and the bullets above it). A view module that hands a press to
  the bridge and reads no answer, as `reportFailure` does, has to log the rejection somewhere, and
  QC-13 already gives the console to the logger only. (2) QC-9 already lets `web/src/motion/` import
  the logger, so the allowance is in the graph already. (3) Allowing it breaks nothing QC-8 exists
  for. QC-8 traces to ADR-0004 (the surface only draws) and ADR-0008 (the split). The logger holds
  no journey rule, so QC-2 is untouched. It imports nothing at all (`web/src/logger.ts` has no
  `import` line), so QC-16's promise that replacing the Tauri shell stops at the boundary still
  holds. (4) ADR-0008's Decision places `src/logger.ts` beside `src/view/` and `src/motion/` as a
  shared module of the web package, not inside the bridge, so it is not an adapter that only
  `main.ts` may wire.

  *Why for the whole view, not `shared-controls.ts` alone.* An exception for one file is a rule
  about a file, not about a module, and § 1.2 states rules per module. The next view module that
  handles a failed call would meet the same packet rules and would have nowhere lawful to log.

  *The alternative I was close to:* keep the list closed without the logger, and hand the view a log
  function from `main.ts` through the renderer's caller. That would tip it if the logger reached
  past the console, for instance if it ever wrote to the system log through the bridge. Then the
  view would reach the bridge's runtime through the logger, and injecting would be the honest
  shape. Today it reaches only the console, so injecting adds construction plumbing and buys no
  boundary.

  *Failure paths (check 4).* **Stale:** the allowance stays safe only while the logger imports
  nothing of the product. If the logger later imported the bridge, the view would reach it at one
  remove, and no direct-import check would see it. So the answer adds that `web/src/logger.ts`
  imports nothing of the product, checked by the same layer-6 test. QC-10 already forbids it to
  import `@tauri-apps/api`, but not the bridge's own modules. **Concurrent:** the layer-6 test lets only
  `shared-controls.ts` import the logger today. That is stricter than the answered rule. It still
  passes, and it binds that change only. Widening it to the whole view is a later change's work,
  not a defect the fold must chase. **Empty:** a view module that does not log imports nothing
  more, and the closed list costs it nothing. **Absent:** if the logger is ever moved or renamed,
  QC-8 and QC-9 both name a path that is gone, and the layer-6 test is where that shows.

  *Check 3.* Nothing settled moves. SDD RN-23 cites QC-8 only for the view importing the bridge's
  types, which stays. ADR-0004 and ADR-0008 stay. QC-13's layer-6 assertion that `console.` appears
  only in `motion/` and `logger.ts` is what this answer relies on, and it stays.

## Left for the owner

None this run.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

- **products/ka-desk/docs/nfdr.md and products/ka-desk/docs/adr/** — `<CORE>/launchers/skill/launcher.sh product-architecture ka-desk`
