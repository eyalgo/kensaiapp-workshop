# 宿場 Shukuba refine — recommendations to the Principal PM — `2026-11-18_measurement-seams`

*From the review of unit `2026-11-18_measurement-seams`, 2026-11-19. The report beside this file carries what the run
did; this file carries what it could not do and no companion can carry.*

## To the Principal PM

### 1. Cut a seed to move the `.behave/` Playwright pin, or have the owner record a dated exception, by 2026-12-11

- **Kind:** a seed to cut
- **Why:** The unit's design found that the pin `playwright==1.65.1` installs Chromium 158.0.8127.18. Chrome has shipped two Stable updates with Critical fixes since that build (2026-11-11 and 2026-11-17), and the design treats the build as affected. Under QC-40's 30-day window, the pin has to move or the owner has to record a dated exception by 2026-12-11. The 2026-11-17 fixes are owed by 2026-12-17. The plan's "owed outside: none" left this with no pointer downstream of the design, and no live seed or station in this project carries it. It is a dated security obligation, so the pick rule's security-seed clause applies to it.
- **Source:** `tracker18 · tobiishi · 2026-11-18_measurement-seams`, `change_design.md` lines 285–296, and `flow_findings/development-plan.md` line 9; `products/tracker18/.behave/pyproject.toml:8`; `products/tracker18/docs/nfdr.md:304-330` (QC-40); `grep -ln "playwright\|QC-40"` over this project's live seeds and stations finds no carrier.
- **Why no companion carries it:** QC-40 already states the window and the exception path. What is owed is work, a pin move with a relock and a test run, or the owner's exception. It is not a sentence a document is missing.

### 2. Decide whether the Python packet's "no default on a collaborator" rule exempts the composition root

- **Kind:** a route across projects
- **Why:** `main` in the timed-run harness gives each of its 16 measurement inputs the real measurement as its default. The spec requires this (CP-439, CP-440): `main()` and `python3 tests/timed_run.py` must behave as before. The design, the integrity pass and the developer each read `main` as the composition root, which `arch_defaults.md` § Composition Root allows to build concrete implementations. But `conventions.md:141-142` names no such exception, so the unit recorded a packet departure with `Owner: none`. The rule belongs to shared core's Python packet. It binds every Python product, not only tracker18, so neither a product document nor this project's route can settle it. The two answers are: the packet gains the composition-root exception, and the departure goes away; or the rule stands, and the spec's CP-440 must move before any code can meet both.
- **Source:** `tracker18 · tobiishi · 2026-11-18_measurement-seams`, `deferred_decisions.md` lines 7–12, `code-integrity-report.md` § Calls made, call 2, and `flow_findings/development-plan.md` line 8; `products/tracker18/tests/timed_run.py` `def main(` (the 16 defaulted keyword-only inputs, read at `c4ca934`); `<CORE>/doctrine/engineering/languages/python/conventions.md:141-142`.
- **Why no companion carries it:** The rule is in shared core's packet, not in a product document, and the decision spans every product that reads it.
