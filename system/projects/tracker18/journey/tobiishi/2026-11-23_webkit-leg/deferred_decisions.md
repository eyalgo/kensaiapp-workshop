# Deferred Decisions — webkit-leg

What this change held back, for `shukuba-refine` to place after the unit lands.

---

## The instructions' account of the WebKit leg — record gap, handed on by development-specs (2026-11-23)
**Record:** `fdr.md` R-138, R-139, R-140, R-205, R-206 and R-207. Together they say what the instructions must give. They name the three legs. They say the WebKit leg runs on a Mac and on Linux alike, and they name the systems it runs on. They give the one-time setup step `uv run playwright install webkit` and its Linux form with `--with-deps`, which asks for administrator rights. They say to run that step and the end-to-end run from the same shell.
**Product today:** `README.md` names no browser, no Playwright and no setup step for the end-to-end tests (`grep -n -i 'webkit\|playwright\|safari\|end-to-end' README.md` prints nothing at `cf01bd3b`), and `tests/integration/test_start.py:410-419` holds `Chrome`, `Firefox`, `Safari`, `Selenium` and `Playwright` absent from it.
**Why not this change:** these requirements bind the README, which this change leaves as it is. The request rules them out: "The README, the four tracker17 end-to-end files, the page-requests test and the network-off run are not part of this change; they belong to the seed's `setup-text`, `carried-e2e-through-browsers` and `network-off-run` stations."
**Owner:** none — for shukuba-refine
**Status:** open

## The WebKit adapter's stand-ins for Playwright have no contract suite — packet departure, handed on by development-code-integrity (2026-11-23)
**Record:** `<CORE>/doctrine/engineering/testing_doctrine.md` § *A fake is verified against its port's contract*: a hand-written fake lives once in a test-support module, and one contract suite runs against the real adapter and against the fake, at layer 2. "A hand-written fake no contract suite checks proves only itself." `testing_python.md` gives the Python form of it.
**Product today:** `tests/unit/test_e2e_webkit.py` defines its own hand-written stand-ins for Playwright's sync entry point (`FakeEntryPoint`, `FakeLibrary`, `FakeWebKitType`, `FakeBrowser`, `FakePage`) in the test file. A hand-written fake is allowed here: no checked mock can be built, because `create_autospec` on Playwright's classes would import `playwright` into `tests/unit/`, which the import walk forbids, and the doubles stand for a running browser process's handle. But no contract suite runs those stand-ins against the real library. So nothing below the end-to-end layer shows that Playwright 1.65.2 offers what the stand-ins offer: `executable_path`, `launch(headless=...)`, `browser.version` read as a property, `new_page()`, `goto()`, and `evaluate()` taking the arrow-function string. The design chose this deliberately (`change_design.md` § Architect Review Notes, "The adapter's unit test uses hand-written stand-ins").
**Why not this change:** a contract suite needs a test-support module and a layer-2 suite that the design does not list. Its real run would launch the real WebKit build, which this machine does not hold. That is a design decision, not a review fix. Until the decision is made, the end-to-end run with the build installed (CP-783, the deferred Task 11) is the only place where the stand-ins meet the real library.
**Owner:** architect — for shukuba-refine
**Status:** open
