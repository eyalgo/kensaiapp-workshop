# 根回し Nemawashi seed — the FDR must say what makes KensaiApp itself missing

## What it is

The FDR states a screen for "KensaiApp itself is missing" and no test for when that is so. Until it does, rule R-97 cannot be built or checked. After this seed, the owner has answered the item raised on the FDR's open-issues companion, `product-fdr` has folded the answer into `fdr.md`, and the rule names its trigger. This seed retires when the item is folded, not when the companion slot is filled.

Serves the Way `show-it-real`: the screen's claim that KensaiApp is missing must be one a test can make true or false.

## Source

Cut from `products/ka-desk/docs/fdr.md` R-84 ("When KensaiApp, or anything KensaiApp needs to run, is not on the computer"), R-97, R-81 and the example row "KensaiApp itself is not on the computer". Checked 2026-11-25 with `grep -n -i "KensaiApp itself" products/ka-desk/docs/*.md products/ka-desk/docs/adr/*.md`: no rule, decision or NFDR entry says what makes KensaiApp itself missing. R-81 covers one instance whose core is not found, and QC-44 covers three tools only. The item is `products/ka-desk/docs/fdr_open_issues.md` § 3.1.

## Stations — dynamic checklist

- [ ] folded — the owner's answer to § 3.1 of the FDR's open-issues companion is folded into `products/ka-desk/docs/fdr.md` by `product-fdr`, and the companion no longer holds the item

## Relation to existing work

Blocks R-97 in `ka-desk · nemawashi · 2026-11-25_say-what-is-missing-before-anything-else`, which leaves it out until then.

## Out (later / elsewhere)

A seed to build the screen. That is cut when `fdr.md` states the trigger.
