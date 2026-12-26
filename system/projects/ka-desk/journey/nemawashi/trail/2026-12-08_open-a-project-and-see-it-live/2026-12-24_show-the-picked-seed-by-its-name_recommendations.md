# 宿場 Shukuba refine — recommendations to the Principal PM — `2026-12-24_show-the-picked-seed-by-its-name`

*From the third review of unit `2026-12-24_show-the-picked-seed-by-its-name`, 2026-12-25, after the owner's trial of the app. The report beside this file says what the run did. This file says what the run could not do and what no companion can carry. The trial's remarks are carried by the station and by companion items on the product's documents, so none is here. All four items stand from the first review and are still unanswered.*

## To the Principal PM

### 1. Route the shared core's dependency-audit reading across projects

- **Kind:** a route across projects
- **Why:** Both of ka-desk's dependency audits ran and exited 0, and the shared bookkeeping tool could read neither result. This is the eleventh ka-desk unit in a row where this happened. The tool refuses a Cargo report that lists warnings, and it cannot read pnpm's output.
- **Source:** `system/projects/ka-desk/journey/tobiishi/trail/2026-12-24_show-the-picked-seed-by-its-name/security-report.md` (lines 13, 23–24), for `ka-desk · tobiishi · 2026-12-24_show-the-picked-seed-by-its-name`; recommendation 1 of this seed's `2026-12-24_warn-where-two-adapters-continue-silently_recommendations.md`, still unanswered.
- **Why no companion carries it:** it is work on the shared core's tool. Every product that reads Cargo or pnpm audits shares that tool, so ka-desk's documents should not state it.

### 2. Cut a security seed for audits that read the exception record

- **Kind:** a seed to cut
- **Why:** QC-23's two audit commands do not read ka-desk's own record of excepted advisories. So an excepted advisory is reported on every run, and nothing in the audits notices when an exception lapses. The chrono exception holds only to 2026-12-30, five days from this review.
- **Source:** `system/projects/ka-desk/journey/tobiishi/trail/2026-12-24_show-the-picked-seed-by-its-name/security-report.md` (lines 15, 57–59), for `ka-desk · tobiishi · 2026-12-24_show-the-picked-seed-by-its-name`; `products/ka-desk/docs/nfdr.md:326-333`; `system/upkeep.md:7`; recommendation 2 of this seed's `2026-12-24_warn-where-two-adapters-continue-silently_recommendations.md`, still unanswered.
- **Why no companion carries it:** it is work on the product's checks. The NFDR already states the policy.

### 3. Cut a seed that replaces the hand-written log double in the app's tests

- **Kind:** a seed to cut
- **Why:** `RecordingLog` is a hand-written double for the log port, which keeps no state, and it has no contract suite. The shared testing doctrine asks for the checked mock there, and the core crate already generates `MockLog`. It is used across seven of the app crate's test files, too big for one change. This unit touched none of them, so the finding stands as the earlier review measured it.
- **Source:** `system/projects/ka-desk/journey/tobiishi/trail/2026-12-24_warn-where-two-adapters-continue-silently/code-integrity-report.md` (line 59), for `ka-desk · tobiishi · 2026-12-24_warn-where-two-adapters-continue-silently`; `products/ka-desk/crates/ka-desk-app/tests/common/mod.rs:42`; recommendation 3 of this seed's `2026-12-24_warn-where-two-adapters-continue-silently_recommendations.md`, still unanswered.
- **Why no companion carries it:** it names work in the product's tests. A product document may not relax the shared doctrine's double rule.

### 4. Drop the candidate whose work has already landed

- **Kind:** a seed to drop
- **Why:** `ka-desk · nemawashi · 2026-12-08_name-the-look-and-read-check-in-the-ci-obligation` asks only that QC-45 name the first slice's browser check, and it already does. If it stays in the pool, someone may pick work that is already finished.
- **Source:** `ka-desk · nemawashi · 2026-12-08_name-the-look-and-read-check-in-the-ci-obligation` (its 2026-12-09 refine note); `products/ka-desk/docs/nfdr.md:750`; recommendation 4 of this seed's `2026-12-24_warn-where-two-adapters-continue-silently_recommendations.md`, still unanswered.
- **Why no companion carries it:** removing a candidate is a journey move, not a change to a document's words.
