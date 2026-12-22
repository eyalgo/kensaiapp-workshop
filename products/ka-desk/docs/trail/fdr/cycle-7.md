# FDR open issues — ka-desk

> Companion to `fdr.md`. The Principal PM raised the item below while cutting the product's documents
> into seeds, after the FDR settled. Nothing from the FDR's own authoring rounds is open.
> **Answer inline** — fill the **Answer** slot — **commit this file**, then re-run `product-fdr`. It
> folds your answer into the FDR and drops the resolved item. When nothing is left open, `product-fdr`
> **deletes this file**: no file = the FDR is done.

---

## 3. Raised from downstream — an item raised against the FDR after it settled

### 3.1 What makes KensaiApp itself "missing", as against one instance's core not being found
- **Raised by:** Principal PM, cutting seeds — 2026-11-25
- **Tracked by:** `ka-desk · nemawashi · 2026-11-25_fdr-says-when-kensaiapp-itself-is-missing`
- **What it blocks:** the screen of R-97, and the example row "KensaiApp itself is not on the computer". No seed can build or check it, because no rule says when it appears.
- **Where it shows:** R-84 says the screen must name KensaiApp when it "is not on the computer". R-97 says where its pointer leads. R-81 asks the owner to choose a core when one instance's core cannot be found. R-99 lists three tools and not KensaiApp. No rule says what ka-desk looks at to decide that KensaiApp itself is missing, or how that state differs from R-81's.
- **If a document has to be written:** none. The FDR names its own trigger.
- **Answer:** ka-desk has no separate "KensaiApp is missing" state, because it finds KensaiApp only through the instances added to it. The pointer to `https://github.com/eyalgo/kensaiapp` (R-97) is shown on the first-use screen (R-89) and on the screen that asks for an instance's core (R-81). (owner's answer)

**How it closes.** `product-fdr` folds it on its next run like any other item.
