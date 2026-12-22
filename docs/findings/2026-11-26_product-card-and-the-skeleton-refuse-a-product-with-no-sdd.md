# Finding — product-card and the skeleton refuse a product with no SDD, 2026-11-26

*Found when the owner ran the product-card launcher for ka-desk on 2026-11-26. ka-desk's card reads
`Definition: prd-and-finish-line`, so it has a PRD, a finish line, an FDR, decision records and an
NFDR, and no SDD (system design document). A finding is never the repair
(`core/doctrine/governance/found_while_walking.md`).*

## What happened

The launcher ran both halves, and both stopped before writing anything.

1. **The card half** stopped. The `product-card` skill said it "needs a system design document, and
   ka-desk doesn't have one".
2. **The skeleton half** stopped. It printed `products/ka-desk/docs/SDD.md: not found — the skeleton
   launcher reads its § 3 parts table before creating anything`.

So ka-desk's card keeps the template's placeholders: `Behave:` reads `behave | none — <reason>`,
`Languages:` is blank, no `Language roots:` line exists, and `Test command:` is the Python default
`pytest tests/`. Nothing of the product can be scaffolded.

## Where

- `skills/interactive-product/.claude/skills/product-card/SKILL.md:99-103`: "The foundation set —
  `<Product path>/docs/SDD.md`, `<Product path>/docs/adr/`, `<Product path>/docs/fdr.md`,
  `<Product path>/docs/nfdr.md`. **All four must exist: if any is missing at its resolved path, halt
  and name which.**"
- `core/launchers/product-skeleton/launcher.sh:117`: "No `Languages:` line, no `docs/SDD.md`, or an
  SDD § 3 with no parts table — each is a refusal". Line 56 says the SDD's § 3 supplies each unit's
  path.

## Why it is a defect

KensaiApp allows a product with no SDD. `core/doctrine/setup/setting_up_a_project.md:370-371` has
the FDR and the decision records written from "the SRS and the SDD where present", and
`product-fdr` and `product-architecture` both handled ka-desk's missing SDD on 2026-11-24 and
2026-11-25. `product-card` and the skeleton launcher were not brought along, so every
`prd-and-finish-line` product with code stops here.

## What a fix has to read instead

For ka-desk the answers are already settled outside an SDD:

- `products/ka-desk/docs/adr/0008-split-the-code-into-two-rust-crates-and-one-web-package.md` names
  the parts: two Rust crates and one web package.
- `products/ka-desk/docs/adr/0001-build-a-rust-core-and-a-web-surface-in-a-tauri-window.md` and
  `0007-write-the-surface-in-typescript-with-no-component-framework.md` give the languages, Rust and
  TypeScript.
- `products/ka-desk/docs/nfdr.md` names the test commands in its verification map and holds the
  Behave call, `**Behave:** behave`, at line 457.

## Not checked

Whether every product with no SDD carries its parts in a decision record the way ka-desk's ADR-0008
does. Whether `product-skeleton`'s own skill text, besides its launcher, also assumes an SDD.

## Not repaired here

The development instance's owner's call. This project cannot change KensaiApp's skills or launchers.
ka-desk's building waits on the fix: nothing can be scaffolded before the card and the skeleton run.
