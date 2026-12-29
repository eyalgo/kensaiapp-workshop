# 根回し Nemawashi seed — the CI obligation names the first slice's browser check

## What it is

This seed tracks the completed alignment of the NFDR's CI browser check with SDD S-2. QC-45 names `pnpm --dir web exec playwright test tests/e2e/look-and-read.spec.ts` (fold 2276ba34), so this seed imposes no prerequisite on the installer.

Serves the Way `show-it-real`: the enforcement record names the check CI really runs. This item is tracked here until it is folded, and the seed retires then.

**Raised on** `products/ka-desk/docs/architecture_open_issues.md` § 3.1, by this seat, 2026-12-08. The seed's reached-when is that the item is folded into `products/ka-desk/docs/nfdr.md` and the companion is gone.

Refine, 2026-12-09: the fold has landed. `products/ka-desk/docs/nfdr.md` QC-45 now names `tests/e2e/look-and-read.spec.ts` (line 630; NFDR v5, 2276ba34), and `architecture_open_issues.md` § 3.1 was folded and the companion closed. The QC-45 wording quoted below is the wording at the cut, no longer the NFDR's. This seed's reached-when holds, and nothing blocks `ka-desk · nemawashi · 2026-11-25_install-ka-desk-from-a-disk-image` on its account.

## Source

Cut from `products/ka-desk/docs/nfdr.md` QC-45 ("`pnpm --dir web exec playwright test tests/e2e/pick-and-see.spec.ts`", measured 2026-12-08 with `grep -n "pick-and-see.spec" products/ka-desk/docs/nfdr.md`) against `products/ka-desk/docs/SDD.md` § 6 S-2 *Reached when* ("`pnpm --dir web exec playwright test tests/e2e/look-and-read.spec.ts`") and RN-14. Two settled documents disagree, which is the upstream kind.

## Stations — dynamic checklist

- [ ] `fold-the-companion-item` — the owner answers § 3.1 of the architecture companion, `product-architecture` folds it into the NFDR, and the companion is removed

## Relation to existing work

Does not block `ka-desk · nemawashi · 2026-11-25_install-ka-desk-from-a-disk-image` or `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`.

Refine divergence, 2026-12-14: corrected the opening and relation that still described QC-45's old browser check as current and the installer as blocked; the fold is 2276ba34 and the source quotation above remains the cut's evidence. The seed's removal is recommended to the Principal PM, not performed here.

## Out (later / elsewhere)

Any change to the SDD or to the accepted release bar. This asks that the enforcement record follow the settled design, and no more.
