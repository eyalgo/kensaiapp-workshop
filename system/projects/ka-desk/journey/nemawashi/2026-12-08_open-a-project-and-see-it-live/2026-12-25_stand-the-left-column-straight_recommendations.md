# 宿場 Shukuba refine — recommendations to the Principal PM — `2026-12-25_stand-the-left-column-straight`

*From the review of unit `2026-12-25_stand-the-left-column-straight`, 2026-12-25. The report beside this file says what the run did. This file says what the run could not do and what no companion can carry. The first item is new. The other four stand from earlier reviews of this seed and are still unanswered.*

## To the Principal PM

### 1. Route the small lane's scenario gap to the shared core

- **Kind:** a route across projects
- **Why:** On a product whose card says `behave`, a small change that has to change a scenario can never close. The small lane skips QA's step, and the close refuses a developer's edit to the scenarios. Nothing before the close notices, so this unit was built and reviewed in full before it was refused.
- **Source:** `docs/findings/2026-12-25_a-small-change-that-edits-the-scenarios-can-never-close.md`; `system/logs/chain-walk-ka-desk-state.json`, `ended_reason`; 6a8fa49c, for `ka-desk · tobiishi · 2026-12-25_stand-the-left-column-straight`.
- **Why no companion carries it:** it is work on the shared core's lane rules and the open skill, which every product uses. No ka-desk document should state it.

### 2. Route the shared core's dependency-audit reading across projects

- **Kind:** a route across projects
- **Why:** Both of ka-desk's dependency audits ran and exited 0, and the shared bookkeeping tool could read neither result, as in earlier units. The tool refuses a Cargo report that lists warnings, and it cannot read pnpm's output.
- **Source:** `security-report.md` of `ka-desk · tobiishi · 2026-12-25_stand-the-left-column-straight` (line 13), on that unit's branch; recommendation 1 of this seed's `2026-12-25_header-on-plates-right-column-straight-scene-to-the-edges_recommendations.md`, still unanswered.
- **Why no companion carries it:** it is work on the shared core's tool. Every product that reads Cargo or pnpm audits shares it.

### 3. Cut a security seed for audits that read the exception record

- **Kind:** a seed to cut
- **Why:** QC-23's two audit commands do not read ka-desk's own record of excepted advisories, so nothing in the audits notices when an exception lapses. The chrono exception holds only to 2026-12-30, five days from this review.
- **Source:** `security-report.md` of `ka-desk · tobiishi · 2026-12-25_stand-the-left-column-straight` (line 15), on that unit's branch; `products/ka-desk/docs/nfdr.md:326-333`; `system/upkeep.md:7`; recommendation 2 of the same earlier file, still unanswered.
- **Why no companion carries it:** it is work on the product's checks. The NFDR already states the policy.

### 4. Cut a seed that replaces the hand-written log double in the app's tests

- **Kind:** a seed to cut
- **Why:** `RecordingLog` is a hand-written double for the log port and has no contract suite, where the shared testing doctrine asks for the checked mock. It is used across the app crate's test files, too much for one small change. This unit touched none of them.
- **Source:** `products/ka-desk/crates/ka-desk-app/tests/common/mod.rs:42`; recommendation 3 of the same earlier file, still unanswered.
- **Why no companion carries it:** it names work in the product's tests. A product document may not relax the shared doctrine's double rule.

### 5. Drop the candidate whose work has already landed

- **Kind:** a seed to drop
- **Why:** `ka-desk · nemawashi · 2026-12-08_name-the-look-and-read-check-in-the-ci-obligation` asks only that QC-45 name the first slice's browser check, and it already does. If it stays in the pool, someone may pick finished work.
- **Source:** `ka-desk · nemawashi · 2026-12-08_name-the-look-and-read-check-in-the-ci-obligation` (its 2026-12-09 refine note); recommendation 4 of the same earlier file, still unanswered.
- **Why no companion carries it:** removing a candidate is a journey move, not a change to a document's words.
