# Deferred Decisions — chrome-steps-wait-for-their-page

This file lists what this change held back, for `shukuba-refine` to place after the unit lands. Each entry is stamped with the stage that wrote it. Downstream stages may add entries of their own.

---

## The adapters' unit tests stand in for the browser libraries only with checked mocks — record gap, handed on by development-specs (2026-11-24)
**Record:** `products/tracker18/docs/nfdr.md` QC-90 (version 29). The harness's unit tests stand in for a Selenium or Playwright object only with a checked mock built from the pinned library's own class, and define no class of their own in its place. Its *verified by* has two parts: the import walk `tests/architecture/test_selenium_imports.py` allows `selenium` in `tests/unit/test_e2e_drivers.py` and `playwright` in `tests/unit/test_e2e_webkit.py`, and a layer-6 walk fails on a class in an adapter's unit tests that the adapter is handed in place of a library object.
**Product today:** `tests/unit/test_e2e_drivers.py` defines `FakeElement` (line 22) and `FakeDriver` (line 32). `tests/unit/test_e2e_webkit.py` defines `FakeLocator`, `FakePage`, `FakeBrowser`, `FakeWebKitType`, `FakeLibrary` and `FakeEntryPoint` (lines 43 to 175). The import walk allows `selenium` in `tests/e2e/` alone, and `playwright` in `tests/e2e/` and `.behave/` (`tests/architecture/test_selenium_imports.py` lines 98 and 103). The class walk does not exist. All of this was read at base `991d23d7`.
**Why not this change:** this change fixes how `click_to_load` and `press_to_load` wait for the page their press loads. The unit tests it leaves as they are bind nothing it adds or alters, and the request does not ask to replace their stand-ins. QC-90 binds every stand-in this change adds or alters, and the import walk wherever such a stand-in needs its library (`change_spec.md` CP-860, CP-861). It does not reach the stand-ins already there, or the class walk.
**Owner:** none — for shukuba-refine
**Status:** open
