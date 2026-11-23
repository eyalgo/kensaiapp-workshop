# Deferred Decisions — webkit-leg

What this change held back, for `shukuba-refine` to place after the unit lands.

---

## The instructions' account of the WebKit leg — record gap, handed on by development-specs (2026-11-23)
**Record:** `fdr.md` R-138, R-139, R-140, R-205, R-206 and R-207. Together they say what the instructions must give. They name the three legs. They say the WebKit leg runs on a Mac and on Linux alike, and they name the systems it runs on. They give the one-time setup step `uv run playwright install webkit` and its Linux form with `--with-deps`, which asks for administrator rights. They say to run that step and the end-to-end run from the same shell.
**Product today:** `README.md` names no browser, no Playwright and no setup step for the end-to-end tests (`grep -n -i 'webkit\|playwright\|safari\|end-to-end' README.md` prints nothing at `cf01bd3b`), and `tests/integration/test_start.py:410-419` holds `Chrome`, `Firefox`, `Safari`, `Selenium` and `Playwright` absent from it.
**Why not this change:** these requirements bind the README, which this change leaves as it is. The request rules them out: "The README, the four tracker17 end-to-end files, the page-requests test and the network-off run are not part of this change; they belong to the seed's `setup-text`, `carried-e2e-through-browsers` and `network-off-run` stations."
**Owner:** none — for shukuba-refine
**Status:** open
