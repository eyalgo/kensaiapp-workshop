# 宿場 Shukuba refine — recommendations to the Principal PM — `2026-11-24_chrome-steps-wait-for-their-page`

*From the review of unit `2026-11-24_chrome-steps-wait-for-their-page`, 2026-12-22. The report beside this file carries what the run
did; this file carries what it could not do and no companion can carry.*

## To the Principal PM

### 1. Cut a seed that brings the harness's unit tests up to NFDR QC-90

- **Kind:** a seed to cut
- **Why:** QC-90 is settled and says the harness does not meet it yet. The adapters' unit tests still define their own stand-ins for Selenium and Playwright objects, and the layer-6 walk that would fail on such a class does not exist. The unit parked this work with no owner, and no seed or station carries it.
- **Source:** `tracker18 · tobiishi · 2026-11-24_chrome-steps-wait-for-their-page`, `deferred_decisions.md` (lines 7-12, "Owner: none"); `products/tracker18/docs/nfdr.md:307-336`; measured in this run: `grep -n '^class Fake'` finds `FakeElement` (line 28) and `FakeDriver` (line 38) in `products/tracker18/tests/unit/test_e2e_drivers.py`, and `FakeLocator` (line 50), `FakePage` (line 78), `FakeBrowser` (line 117) and the rest in `products/tracker18/tests/unit/test_e2e_webkit.py`; `grep -rn QC-90` over this project's live journey files printed nothing.
- **Why no companion carries it:** the NFDR already states the rule. What is missing is work: replacing the stand-ins and building the walk. That work also falls outside this seed's own scope, which is running the suite in the browsers.

### 2. Cut a security seed for the scans the review could not finish

- **Kind:** a seed to cut
- **Why:** The security review left two coverage gaps that no record accepts and nothing on the route carries. osv-scanner did not run, because the automatic approval check refused to send lockfile dependency data to the outside advisory service. Semgrep CE only partly parsed the Chrome and Firefox image definitions, stopping at a shell array in a `RUN` line, so the rest of each file was never matched against its rules. Keep the refused scan stopped: running it needs the owner's approval for that destination, not a different command or environment.
- **Source:** `tracker18 · tobiishi · 2026-11-24_chrome-steps-wait-for-their-page`, `security-report.md` (lines 15, 17, 30, 34, 85-88); the security register at `88c6e266418e72265aafa66eef187850abed5634`, § Left for the PM: both lines "not accepted"; `products/tracker18/images/chrome/Dockerfile` (line 42) and `products/tracker18/images/firefox/Dockerfile` (line 49).
- **Why no companion carries it:** these are scans that did not run or did not finish, plus an approval the owner has to give. That is work, not something the NFDR fails to say.
