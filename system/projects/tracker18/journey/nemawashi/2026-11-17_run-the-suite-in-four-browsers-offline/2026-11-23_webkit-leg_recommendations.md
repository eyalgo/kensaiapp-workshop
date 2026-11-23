# 宿場 Shukuba refine — recommendations to the Principal PM — `2026-11-23_webkit-leg`

*From the review of unit `2026-11-23_webkit-leg`, 2026-11-23. The report beside this file carries what the run
did; this file carries what it could not do and no companion can carry.*

## To the Principal PM

### 1. A seed for a contract suite that checks the Playwright stand-ins against the real library

- **Kind:** a seed to cut
- **Why:** the WebKit adapter's unit tests use hand-written stand-ins for Playwright's sync API, and no contract suite runs them against Playwright 1.65.2, so nothing below the end-to-end run shows the library offers what the stand-ins offer. The testing doctrine requires such a suite for a hand-written fake. Whether it is owed here, and in what shape, is the Architect's decision; the work, once decided, has no seed or station.
- **Source:** `tracker18 · tobiishi · 2026-11-23_webkit-leg`, `deferred_decisions.md` entry 2 ("Owner: architect"); `code-integrity-report.md` § Calls made, 2; site: `products/tracker18/tests/unit/test_e2e_webkit.py` (`FakeEntryPoint` … `FakePage`); `<CORE>/doctrine/engineering/testing_doctrine.md` § *A fake is verified against its port's contract*
- **Why no companion carries it:** it names work — a test-support module and a layer-2 suite — that no product document leaves unstated; the rule is house doctrine, not a product requirement.
