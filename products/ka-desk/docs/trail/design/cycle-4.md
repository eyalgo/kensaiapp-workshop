# DESIGN open issues — ka-desk

> Companion to `DESIGN.md`. Answer inline in each **Answer** or **Confirm or override** slot,
> commit this file, then re-run `product-design`. The run preserves an answered companion
> whole in `docs/trail/design/` before folding it. When nothing remains unresolved, it removes
> this companion; its absence means the design language is done.

## 1. Open issues

### 1.2 The required format check needs an authorized execution
- **Why it matters:** DESIGN version 4 folds both owner answers, preserved whole in
  `products/ka-desk/docs/trail/design/cycle-3.md:L10-L34`. Its format check has not produced
  error, warning or info counts, so the design language remains Draft.
- **What was searched:** The prescribed command,
  `npx @google/design.md@0.4.0 lint products/ka-desk/docs/DESIGN.md`, exited 1 with
  `ENOTFOUND registry.npmjs.org`. An offline invocation of the same pinned linter exited
  1 with `ENOTCACHED`. The installed package manifest names version 0.4.0, but that did
  not supply npm's missing registry response. Automatic approval review rejected an
  elevated invocation before it executed, stating that it retried a failed command and
  would execute a package fetched from public npm. No lint summary was produced.
- **What resolves it:** Explicit authorization to run the pinned command with registry
  access, or its actual JSON lint result supplied from an authorized run. A re-run must
  meet the product-design machine gate before removing this item; approval alone is not
  evidence that validation passed. The two visual answers need no further decision.
- **Answer:** Yes, I authorize running `npx @google/design.md@0.4.0 lint products/ka-desk/docs/DESIGN.md` with registry access. (owner's answer)

## 2. Choices to confirm

None.

## 3. Raised from downstream — an item from a seat that did not write the design language

None.
