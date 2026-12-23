# 宿場 Shukuba refine — recommendations to the Principal PM — `2026-12-14_start-keyboard-reading-on-the-leading-line`

*From the review of unit `2026-12-14_start-keyboard-reading-on-the-leading-line`, 2026-12-23, after its seal. The report beside this file carries what the run did; this file carries what it could not do and no companion can carry. It replaces the file the review of the unit's halt wrote.*

## To the Principal PM

### 1. Route the shared core's dependency-audit reading across projects

- **Kind:** a route across projects
- **Why:** Both of ka-desk's dependency audits ran and exited 0, and the shared bookkeeping tool could read neither result, as on the earlier ka-desk units. It refuses a Cargo report that lists warnings, and it reads no pnpm output.
- **Source:** `system/projects/ka-desk/journey/tobiishi/trail/2026-12-14_start-keyboard-reading-on-the-leading-line/security-report.md` (lines 13, 23–24), for `ka-desk · tobiishi · 2026-12-14_start-keyboard-reading-on-the-leading-line`; recommendation 1 of this seed's `2026-12-10_mark-every-change-of-state-live_recommendations.md`, still unanswered.
- **Why no companion carries it:** it is work on the shared core's tool, which every product reading Cargo or pnpm audits shares, not something ka-desk's documents should state.

### 2. Cut a security seed for audits that read the exception record

- **Kind:** a seed to cut
- **Why:** QC-23's two audit commands do not read ka-desk's own record of excepted advisories. An excepted advisory is reported on every run, and nothing in the audits notices when an exception lapses. The chrono exception lapsed on 2026-12-16 and was renewed only when this unit's security review found it lapsed, a week later. It now holds to 2026-12-30.
- **Source:** `system/projects/ka-desk/journey/tobiishi/trail/2026-12-14_start-keyboard-reading-on-the-leading-line/security-report.md` (lines 15, 51, 57–60), for `ka-desk · tobiishi · 2026-12-14_start-keyboard-reading-on-the-leading-line`; `products/ka-desk/docs/nfdr.md:326-333`; `products/ka-desk/checks/deps/advisory_exceptions.toml:12`; 1619593c; `system/upkeep.md:7`.
- **Why no companion carries it:** it is work on the product's checks. The NFDR already states the policy.

### 3. Drop the candidate whose work has already landed

- **Kind:** a seed to drop
- **Why:** `ka-desk · nemawashi · 2026-12-08_name-the-look-and-read-check-in-the-ci-obligation` asks only that QC-45 name the first slice's browser check, and it does. Left in the pool, it invites a pick of finished work.
- **Source:** `ka-desk · nemawashi · 2026-12-08_name-the-look-and-read-check-in-the-ci-obligation` (its 2026-12-09 refine note); 2276ba34; recommendation 3 of this seed's `2026-12-10_mark-every-change-of-state-live_recommendations.md`, still unanswered.
- **Why no companion carries it:** removing a candidate is a journey move, not a document's words.
