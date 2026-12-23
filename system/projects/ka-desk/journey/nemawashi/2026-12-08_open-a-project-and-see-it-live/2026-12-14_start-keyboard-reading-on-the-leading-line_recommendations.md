# 宿場 Shukuba refine — recommendations to the Principal PM — `ka-desk · tobiishi · 2026-12-14_start-keyboard-reading-on-the-leading-line`

*From the review of the halted unit, 2026-12-23. The report beside this file carries what the run did; this file carries what it could not do and no companion can carry. The unit's way back to a seal needs none of these three.*

## To the Principal PM

### 1. Route the shared core's dependency-audit reading across projects

- **Kind:** a route across projects
- **Why:** Both of ka-desk's dependency audits ran and passed, and the shared bookkeeping tool could read neither result, for the second unit in a row. It refuses a Cargo report that lists warnings, and it has no reader for pnpm's output.
- **Source:** the unit's `security-report.md` (lines 11, 21, 22), on its branch; `<CORE>/tools/kensai/domain/cargo_audit_reading.py:107-119`; recommendation 1 of this seed's `2026-12-10_mark-every-change-of-state-live_recommendations.md`, still unanswered.
- **Why no companion carries it:** it is work on the shared core's tool, not something ka-desk's documents should state.

### 2. Cut a security seed for audits that read the exception record

- **Kind:** a seed to cut
- **Why:** QC-23's audit commands do not read ka-desk's own record of excepted advisories, so an excepted advisory is reported each time and a lapsed one is not caught by them. The one exception, for chrono, reached its due date on 2026-12-16 and the record on `main` holds no later renewal. The scan the last refine recorded as not run did run for this unit and found only that advisory.
- **Source:** the unit's `security-report.md` (lines 13, 49, 57, 59), on its branch; `products/ka-desk/docs/nfdr.md:308-315`; `products/ka-desk/checks/deps/advisory_exceptions.toml:1-9`; `system/upkeep.md:7`. This replaces recommendation 2 of this seed's `2026-12-10_mark-every-change-of-state-live_recommendations.md`.
- **Why no companion carries it:** it is work on the product's checks. The NFDR already states the policy.

### 3. Drop the candidate whose work has already landed

- **Kind:** a seed to drop
- **Why:** `ka-desk · nemawashi · 2026-12-08_name-the-look-and-read-check-in-the-ci-obligation` asks only that QC-45 name the first slice's browser check, and it does. Left in the pool, it invites a pick of finished work.
- **Source:** `ka-desk · nemawashi · 2026-12-08_name-the-look-and-read-check-in-the-ci-obligation` (its 2026-12-09 refine note); 2276ba34; recommendation 3 of this seed's `2026-12-10_mark-every-change-of-state-live_recommendations.md`, still unanswered.
- **Why no companion carries it:** removing a candidate is a journey move, not a document's words.
