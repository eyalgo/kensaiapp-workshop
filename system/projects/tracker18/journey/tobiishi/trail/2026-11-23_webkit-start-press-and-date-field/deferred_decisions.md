# Deferred Decisions — webkit-start-press-and-date-field

What this change held back, for `shukuba-refine` to place after the unit lands. Four kinds of entry, each stamped with the stage that wrote it and shaped below:

- a **direction** decision the spec could not responsibly make — destructive / irreversible, or no safe default existed (development-specs, Step 5 *Direction ambiguity*);
- a **record gap** — a behaviour a product document states, binding nothing this change adds or alters, that the product does not have today and the request does not ask for — or one the request explicitly rules out (development-specs, Step 5 *A record's unbuilt behaviour is handed on*);
- a **reading set aside** — spec lines the design did not carry, because another reading kept every existing contract and delivered the request (development-design, Step 7);
- a **packet departure** — code a language packet line forbids, which this change could not fix without leaving its scope or its `Behaviour` (development-design Pre-flight, development-plan Step 2, development-implementation Step 1b, development-code-integrity § *When to STOP*). Code that builds its own collaborator, and a unit test that touches a real resource, are never one: the stage that meets them fixes them (`<CORE>/doctrine/engineering/languages/README.md` § *A fix that hands a collaborator in is not a topology decision*).

**Collection, read after the unit lands.** Downstream stages (development-design, development-plan, development-implementation, development-code-integrity) append their own entries, creating the file from this template when it is absent; `shukuba-refine` reads the collection and acts on the route for each entry that has lost its owner. Fill only the fields of the entry's own kind.

---

## The browser libraries' stand-ins in the harness's unit tests — packet departure, handed on by development-code-integrity (2026-11-24)
**Packet line:** `<CORE>/doctrine/engineering/testing_doctrine.md` § *A fake is verified against its port's contract*, lines 102 to 111: "A port that has one has exactly one, written once in a test-support module owned with the port and changed with it … never redefined in a test", and "A port with a hand-written fake has one contract suite, run against the real adapter and against the fake."
**Code:** `products/tracker18/tests/unit/test_e2e_drivers.py`, `FakeDriver` and `FakeElement`, the stand-ins for a WebDriver session and its element, written in this review in place of a bare `Mock()`; and `products/tracker18/tests/unit/test_e2e_webkit.py`, `FakePage`, `FakeBrowser` and the rest of its stand-ins for Playwright, which were there at the base, with `FakeLocator` added by this change. Each is defined in its test module, and no contract suite checks any of them against the real library.
**Why not this change:** a hand-written fake is allowed here, because each stands in for the handle of a running browser, which keeps state (`testing_doctrine.md` line 74). A checked mock cannot be built from the real classes, because only `tests/e2e/` may import Selenium or Playwright (NFDR QC-74 and QC-19, held by `tests/architecture/test_selenium_imports.py`). The contract suite the doctrine asks for would run the real adapters at layer 2, and a layer-2 run may start only a program the test wrote or the suite's own interpreter, which rules out a real browser. Meeting the rule needs a decision about where the libraries' stand-ins live and what verifies them, which is the records' decision (NFDR § 9, the harness's tests), not this change's.
**Owner:** none — for shukuba-refine
**Status:** open
